//! Database module using CozoDB for high-performance track metadata storage
//!
//! This module provides:
//! - Relational storage for tracks, playlists, cue points, loops
//! - Graph edges for track relationships (similarity, harmonic compatibility)
//! - ML embeddings (EffNet 1280-dim + PCA) for similarity search
//! - Intensity components for composite scoring
//!
//! # Architecture
//!
//! CozoDB is used as a unified database supporting:
//! - **Relational queries** via Datalog
//! - **Graph traversal** with built-in algorithms
//! - **Vector similarity** with HNSW indexes (EffNet embeddings)
//!
//! All queries are performed through typed Rust APIs that generate
//! CozoScript (Datalog) queries internally.

mod batch;
mod queries;
mod schema;
mod service;

// Internal schema types (pub(crate) - only used within mesh-core)
pub(crate) use schema::TrackRow;

// Public schema types (used across crates)
pub use schema::{Playlist, CuePoint, SavedLoop, StemLink, SimilarTo, HarmonicMatch, HarmonicMatchType, MlAnalysisData, SessionRecord, TrackPlayRecord, TrackPlayUpdate};

// Internal query module (pub(crate) - implementation detail)
pub(crate) use queries::{TrackQuery, PlaylistQuery, SimilarityQuery, CuePointQuery, SavedLoopQuery, StemLinkQuery};

// Internal batch module (used directly by service.rs for efficient bulk inserts)

// Public service API - the only interface for domain code
pub use service::{DatabaseService, Track, MlScores};

use cozo::{DbInstance, DataValue, NamedRows};
use fs4::FileExt;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// Database connection wrapper
///
/// CozoDB has a lock of its own for one writer or many readers, but a finished
/// read releases it before its SQLite statement is closed. A write that starts
/// in this gap fails with "database is locked". `access` is held until a query
/// is completely over, which closes the gap.
///
/// mesh-player and mesh-cue may have the same collection open. The library does
/// not wait for another program either, and even panics in places. Every query
/// therefore also holds a lock on `mesh.db.lock`, which all of them respect.
pub struct MeshDb {
    db: DbInstance,
    access: RwLock<()>,
    lock_file: Option<PathBuf>,
}

impl MeshDb {
    /// Open or create a database at the given path
    ///
    /// Uses SQLite backend for persistence with good performance.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let mut lock_file = path.as_os_str().to_owned();
        lock_file.push(".lock");
        Self::create("sqlite", path, Some(lock_file.into()))
    }

    /// Create an in-memory database (for testing)
    pub fn in_memory() -> Result<Self, DbError> {
        Self::create("mem", Path::new(""), None)
    }

    fn create(engine: &str, path: &Path, lock_file: Option<PathBuf>) -> Result<Self, DbError> {
        let _file = lock_other_programs(&lock_file, FileExt::lock);
        let db = DbInstance::new(engine, path, "").map_err(|e| DbError::Open(e.to_string()))?;
        schema::create_all_relations(&db)?;
        Ok(Self { db, access: RwLock::new(()), lock_file })
    }

    /// Run a mutable CozoScript query, one at a time
    pub fn run_script(&self, script: &str, params: BTreeMap<String, DataValue>) -> Result<NamedRows, DbError> {
        let _alone = self.access.write().unwrap_or_else(|e| e.into_inner());
        let _file = lock_other_programs(&self.lock_file, FileExt::lock);
        self.db.run_script(script, params, cozo::ScriptMutability::Mutable)
            .map_err(|e| DbError::Query(e.to_string()))
    }

    /// Run a read-only query. Any number of them run at the same time.
    pub fn run_query(&self, script: &str, params: BTreeMap<String, DataValue>) -> Result<NamedRows, DbError> {
        let _shared = self.access.read().unwrap_or_else(|e| e.into_inner());
        let _file = lock_other_programs(&self.lock_file, FileExt::lock_shared);
        self.db.run_script(script, params, cozo::ScriptMutability::Immutable)
            .map_err(|e| DbError::Query(e.to_string()))
    }

    /// Get the underlying DbInstance for advanced usage. Not protected by the
    /// locks, only for tools that run alone.
    pub fn inner(&self) -> &DbInstance {
        &self.db
    }
}

/// Wait for other programs and keep them out until the returned file is
/// dropped. Where that is not possible (such as a read-only medium), go on
/// without.
fn lock_other_programs(path: &Option<PathBuf>, lock: fn(&File) -> std::io::Result<()>) -> Option<File> {
    let file = File::options().create(true).append(true).open(path.as_ref()?).ok()?;
    lock(&file).ok()?;
    Some(file)
}

/// Database errors
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("Failed to open database: {0}")]
    Open(String),

    #[error("Query error: {0}")]
    Query(String),

    #[error("Schema error: {0}")]
    Schema(String),

    #[error("Migration error: {0}")]
    Migration(String),

    #[error("Serialization error: {0}")]
    Serialization(String),
}

/// Helper macro for creating parameter maps
#[macro_export]
macro_rules! params {
    () => {
        std::collections::BTreeMap::new()
    };
    ($($key:expr => $value:expr),+ $(,)?) => {{
        let mut map = std::collections::BTreeMap::new();
        $(
            map.insert($key.to_string(), cozo::DataValue::from($value));
        )+
        map
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_memory() {
        let db = MeshDb::in_memory().unwrap();
        // Should be able to run a simple query
        let result = db.run_query("?[x] := x = 1", params!()).unwrap();
        assert_eq!(result.rows.len(), 1);
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    /// Readers and writers at the same time, like the UI during a reanalysis.
    /// Returns (writes, failed writes, failed reads).
    fn stress(reader: &MeshDb, writer: &MeshDb, read_pause: Duration) -> (usize, usize, usize) {
        let (stop, writes) = (AtomicBool::new(false), AtomicUsize::new(0));
        let (bad_writes, bad_reads) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for t in 0..3_i64 {
                let (stop, writes, bad_writes) = (&stop, &writes, &bad_writes);
                scope.spawn(move || {
                    let mut n = 0_i64;
                    while !stop.load(Ordering::Relaxed) {
                        n += 1;
                        let result = writer.run_script(
                            "?[k, v] <- [[$k, $v]] :put lock_test {k => v}",
                            params!("k" => t * 1_000 + n % 50, "v" => n),
                        );
                        writes.fetch_add(1, Ordering::Relaxed);
                        if let Err(e) = result {
                            if bad_writes.fetch_add(1, Ordering::Relaxed) == 0 {
                                println!("first failed write: {e}");
                            }
                        }
                    }
                });
            }
            for _ in 0..4 {
                let (stop, bad_reads) = (&stop, &bad_reads);
                scope.spawn(move || {
                    let mut k = 0_i64;
                    while !stop.load(Ordering::Relaxed) {
                        k = (k + 1) % 50;
                        std::thread::sleep(read_pause);
                        if let Err(e) = reader.run_query("?[v] := *lock_test{k: $k, v}", params!("k" => k)) {
                            if bad_reads.fetch_add(1, Ordering::Relaxed) == 0 {
                                println!("first failed read: {e}");
                            }
                        }
                    }
                });
            }
            std::thread::sleep(Duration::from_secs(3));
            stop.store(true, Ordering::Relaxed);
        });
        (writes.into_inner(), bad_writes.into_inner(), bad_reads.into_inner())
    }

    #[test]
    fn reads_never_make_writes_fail() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mesh.db");
        let db = MeshDb::open(&path).unwrap();
        db.run_script(":create lock_test {k: Int => v: Int}", params!()).unwrap();
        let (writes, bad_writes, bad_reads) = stress(&db, &db, Duration::ZERO);
        println!("one program: {writes} writes, {bad_writes} failed, {bad_reads} reads failed");
        // mesh-player and mesh-cue on the same collection
        let other = MeshDb::open(&path).unwrap();
        let (writes, w2, r2) = stress(&other, &db, Duration::from_micros(200));
        println!("two programs: {writes} writes, {w2} failed, {r2} reads failed");
        assert!(writes > 0);
        assert_eq!((bad_writes, bad_reads, w2, r2), (0, 0, 0, 0));
    }
}
