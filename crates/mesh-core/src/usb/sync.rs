//! Compares the local collection with the one on a stick
//!
//! - [`scan_local_collection`]: the selected playlists and their tracks
//! - [`scan_usb_collection`]: what is on the stick, files and `mesh.db`
//! - [`build_sync_plan`]: what an export has to copy, update and delete
//!
//! A track file is taken as unchanged if name and size match. Everything else
//! (grid, key, cue points, analysis results) lives in the database and is
//! compared by content, so that a new analysis always reaches the stick.

use super::durable::with_suffix;
use super::UsbError;
use crate::db::{
    CuePoint, CuePointQuery, DatabaseService, DbError, MlAnalysisData, Playlist, PlaylistQuery, SavedLoop,
    SavedLoopQuery, SimilarityQuery, StemLinkQuery, TrackQuery, TrackRow,
};
// NOTE: No rayon here, a stick is read one file after the other.
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Files SQLite keeps next to a database after a crash. They belong to exactly
/// this database: it is broken without them, and a new one is broken with them.
pub const JOURNAL_SUFFIXES: [&str; 3] = ["-journal", "-wal", "-shm"];

/// Everything the database knows about a track
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrackMetadata {
    pub row: Option<TrackRow>,
    pub cue_points: Vec<CuePoint>,
    pub saved_loops: Vec<SavedLoop>,
    /// (stem slot, file name of the linked track, its stem). By name, because
    /// ids differ between databases.
    pub stem_links: Vec<(u8, String, u8)>,
    pub ml_analysis: Option<MlAnalysisData>,
    pub tags: Vec<(String, Option<String>)>,
    /// Hashes of the analysis results
    pub ml_embedding: Option<u64>,
    pub pca_embedding: Option<u64>,
    pub stem_energy: Option<u64>,
    pub intensity: Option<u64>,
}

/// A track file and what the database knows about it
#[derive(Debug, Clone)]
pub struct TrackInfo {
    /// Absolute path to the file
    pub path: PathBuf,
    /// Filename only (e.g., "track.flac")
    pub filename: String,
    /// File size in bytes
    pub size: u64,
    pub metadata: TrackMetadata,
}

/// A playlist and the file names of its tracks, in order
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistContent {
    /// Without a parent if that is not part of the export
    pub playlist: Playlist,
    pub tracks: Vec<String>,
}

/// State of a collection (local or USB)
#[derive(Debug, Clone, Default)]
pub struct CollectionState {
    /// Map of filename -> TrackInfo for tracks in tracks/
    pub tracks: HashMap<String, TrackInfo>,
    pub playlists: Vec<PlaylistContent>,
    /// Tracks of the playlists that cannot be exported, with the reason
    pub unavailable: Vec<(String, String)>,
    /// Stick only: its database is missing or unreadable
    pub database_unusable: bool,
}

/// A track to copy during sync
#[derive(Debug, Clone)]
pub struct TrackCopy {
    /// Source path (local)
    pub source: PathBuf,
    /// Destination path (relative to USB collection root, e.g., "tracks/file.flac")
    pub destination: PathBuf,
    /// File size in bytes
    pub size: u64,
}

/// Result of comparing local vs USB collections
#[derive(Debug, Clone, Default)]
pub struct SyncPlan {
    /// Tracks to copy (new or changed content)
    pub tracks_to_copy: Vec<TrackCopy>,
    /// Local paths of tracks that only need new metadata on the stick
    pub tracks_to_update: Vec<PathBuf>,
    /// Track filenames to delete from USB
    pub tracks_to_delete: Vec<String>,
    /// All playlists the stick has after the export
    pub playlists: Vec<PlaylistContent>,
    /// Whether they differ from those on the stick, in any way
    pub playlists_changed: bool,
    /// Entries that are new in / gone from a playlist, for display
    pub playlist_entries_added: usize,
    pub playlist_entries_removed: usize,
    /// The stick has no usable database, the export makes a new one
    pub rebuild_database: bool,
    /// Tracks that cannot be exported, with the reason
    pub unavailable: Vec<(String, String)>,
    /// Total bytes to transfer
    pub total_bytes: u64,
    /// Tracks missing LUFS analysis (need to analyze before export)
    pub tracks_missing_lufs: Vec<PathBuf>,
}

impl SyncPlan {
    /// Check if there's anything to sync
    pub fn is_empty(&self) -> bool {
        self.tracks_to_copy.is_empty()
            && self.tracks_to_update.is_empty()
            && self.tracks_to_delete.is_empty()
            && !self.playlists_changed
            && !self.rebuild_database
    }

    /// Get summary for display
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if !self.tracks_to_copy.is_empty() {
            parts.push(format!("{} tracks to copy ({})", self.tracks_to_copy.len(), super::format_bytes(self.total_bytes)));
        }
        if !self.tracks_to_update.is_empty() {
            parts.push(format!("{} metadata to sync", self.tracks_to_update.len()));
        }
        if !self.tracks_to_delete.is_empty() {
            parts.push(format!("{} to delete", self.tracks_to_delete.len()));
        }
        let entries = self.playlist_entries_added + self.playlist_entries_removed;
        if entries > 0 {
            parts.push(format!("{} playlist links", entries));
        } else if self.playlists_changed {
            parts.push("playlists to update".to_string());
        }
        if self.rebuild_database {
            parts.push("new database (the stick has none that works)".to_string());
        }
        if !self.unavailable.is_empty() {
            parts.push(format!("{} tracks cannot be exported", self.unavailable.len()));
        }
        parts.join(", ")
    }
}

/// Progress callback for scanning
pub type ProgressCallback = Box<dyn Fn(usize, usize) + Send + Sync>;

/// File name part of a database path
pub(crate) fn file_name(path: &str) -> String {
    Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_string()
}

/// Name with all parents, such as "Live Sets/Opening". Unique even when
/// several playlists have the same name.
fn build_qualified_name(playlist: &Playlist, by_id: &HashMap<i64, &Playlist>) -> String {
    let mut parts = vec![playlist.name.as_str()];
    let mut current = playlist;
    // The length limit ends the walk if parents form a circle
    while let Some(parent) = current.parent_id.and_then(|id| by_id.get(&id)).filter(|_| parts.len() <= by_id.len()) {
        parts.push(&parent.name);
        current = parent;
    }
    parts.reverse();
    parts.join("/")
}

/// Recursively collect all descendant playlist IDs
fn collect_descendants(parent_id: i64, all_playlists: &[Playlist], result: &mut HashSet<i64>) {
    for p in all_playlists {
        if p.parent_id == Some(parent_id) && result.insert(p.id) {
            collect_descendants(p.id, all_playlists, result);
        }
    }
}

/// Ids of the selected playlists and everything below them
fn select_playlists(all: &[Playlist], selected: &[String]) -> HashSet<i64> {
    let by_id: HashMap<i64, &Playlist> = all.iter().map(|p| (p.id, p)).collect();
    let mut ids = HashSet::new();
    for name in selected {
        let mut matches: Vec<i64> =
            all.iter().filter(|p| build_qualified_name(p, &by_id) == *name).map(|p| p.id).collect();
        if matches.is_empty() {
            // Also try matching just the leaf name for backwards compatibility
            matches = all.iter().filter(|p| p.name == *name).map(|p| p.id).collect();
        }
        for id in matches {
            ids.insert(id);
            collect_descendants(id, all, &mut ids);
        }
    }
    ids
}

/// Read everything a database knows about its tracks, by track id
fn load_metadata(service: &DatabaseService) -> Result<HashMap<i64, TrackMetadata>, DbError> {
    let db = service.db();
    let hash = |values: &[f32]| {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        values.iter().for_each(|v| v.to_bits().hash(&mut hasher));
        hasher.finish()
    };

    let rows = TrackQuery::get_all(db)?;
    let names: HashMap<i64, String> = rows.iter().map(|t| (t.id, file_name(&t.path))).collect();
    let mut cues = CuePointQuery::get_all(db)?;
    let mut loops = SavedLoopQuery::get_all(db)?;
    let mut links = StemLinkQuery::get_all(db)?;
    let mut ml_analysis = service.get_all_ml_analysis()?;
    let mut tags = service.get_all_track_tags()?;
    let embeddings: HashMap<i64, u64> =
        SimilarityQuery::get_all_ml_embeddings(db)?.iter().map(|(id, v)| (*id, hash(v))).collect();
    let pca: HashMap<i64, u64> =
        SimilarityQuery::get_all_pca_with_tracks(db)?.iter().map(|(t, v)| (t.id, hash(v))).collect();
    let ids: Vec<i64> = rows.iter().map(|t| t.id).collect();
    let stem_energy: HashMap<i64, u64> = service
        .batch_get_stem_energy(&ids)?
        .into_iter()
        .map(|(id, (v, d, b, o))| (id, hash(&[v, d, b, o])))
        .collect();
    let intensity: HashMap<i64, u64> = SimilarityQuery::get_all_intensity_scores(db)?
        .into_iter()
        .map(|(id, value, version)| {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            (value.to_bits(), version).hash(&mut hasher);
            (id, hasher.finish())
        })
        .collect();

    Ok(rows
        .into_iter()
        .map(|row| {
            let id = row.id;
            let mut cue_points = cues.remove(&id).unwrap_or_default();
            cue_points.sort_by_key(|c| c.index);
            let mut saved_loops = loops.remove(&id).unwrap_or_default();
            saved_loops.sort_by_key(|l| l.index);
            let mut stem_links: Vec<(u8, String, u8)> = links
                .remove(&id)
                .unwrap_or_default()
                .into_iter()
                .filter_map(|l| Some((l.stem_index, names.get(&l.source_track_id)?.clone(), l.source_stem)))
                .collect();
            stem_links.sort();
            let mut tags = tags.remove(&id).unwrap_or_default();
            tags.sort();
            let metadata = TrackMetadata {
                row: Some(row),
                cue_points,
                saved_loops,
                stem_links,
                ml_analysis: ml_analysis.remove(&id),
                tags,
                ml_embedding: embeddings.get(&id).copied(),
                pca_embedding: pca.get(&id).copied(),
                stem_energy: stem_energy.get(&id).copied(),
                intensity: intensity.get(&id).copied(),
            };
            (id, metadata)
        })
        .collect())
}

/// Read the selected playlists, everything below them, and their tracks.
///
/// Tracks that cannot be exported (such as a missing file) do not stop the
/// others. They are listed in `unavailable`.
pub fn scan_local_collection(
    db: &DatabaseService,
    selected_playlists: &[String],
    progress: Option<ProgressCallback>,
) -> Result<CollectionState, DbError> {
    let all_playlists = PlaylistQuery::get_all(db.db())?;
    let selected = select_playlists(&all_playlists, selected_playlists);
    let mut metadata = load_metadata(db)?;

    let mut state = CollectionState::default();
    let mut files: Vec<(String, TrackRow)> = Vec::new();
    // Sticks do not tell "a.flac" and "A.flac" apart
    let mut path_by_name: HashMap<String, String> = HashMap::new();
    for playlist in all_playlists.iter().filter(|p| selected.contains(&p.id)) {
        let mut tracks = Vec::new();
        for track in PlaylistQuery::get_tracks(db.db(), playlist.id)? {
            let filename = file_name(&track.path);
            match path_by_name.get(&filename.to_lowercase()) {
                Some(path) if *path == track.path => {}
                Some(path) => {
                    let reason = format!("{} has the same file name", path);
                    if !state.unavailable.iter().any(|(name, r)| *name == track.path && *r == reason) {
                        state.unavailable.push((track.path.clone(), reason));
                    }
                    continue;
                }
                None => {
                    path_by_name.insert(filename.to_lowercase(), track.path.clone());
                    files.push((filename.clone(), track));
                }
            }
            tracks.push(filename);
        }
        let mut playlist = playlist.clone();
        playlist.parent_id = playlist.parent_id.filter(|id| selected.contains(id));
        state.playlists.push(PlaylistContent { playlist, tracks });
    }

    let total = files.len();
    for (i, (filename, row)) in files.into_iter().enumerate() {
        if let Some(cb) = &progress {
            cb(i + 1, total);
        }
        let path = PathBuf::from(&row.path);
        match std::fs::metadata(&path) {
            Ok(file) if file.is_file() => {
                let metadata = metadata.remove(&row.id).unwrap_or_default();
                state.tracks.insert(filename.clone(), TrackInfo { path, filename, size: file.len(), metadata });
            }
            Ok(_) => state.unavailable.push((filename, "not a file".to_string())),
            Err(e) => state.unavailable.push((filename, format!("{}: {}", path.display(), e))),
        }
    }

    // A link to a track that is not exported cannot work on the stick
    let exported: HashSet<String> = state.tracks.keys().cloned().collect();
    for track in state.tracks.values_mut() {
        track.metadata.stem_links.retain(|(_, source, _)| exported.contains(source));
    }
    Ok(state)
}

/// Why the database of a stick could not be opened
pub enum StageError {
    /// Reading the file failed, so the stick is the problem
    Unreadable(UsbError),
    /// The file is there, but not a working database
    Broken(String),
}

/// Copy the database of a collection to an empty local folder and open it.
///
/// Local, because working on the stick is slow and wears it, and because
/// opening a database can already change it. If the stick has none, the result
/// is a new, empty database.
pub fn open_copy_of_database(collection_root: &Path, folder: &Path) -> Result<Arc<DatabaseService>, StageError> {
    let source = collection_root.join("mesh.db");
    if source.exists() {
        let mut files = vec![(source.clone(), folder.join("mesh.db"))];
        files.extend(
            JOURNAL_SUFFIXES.iter().map(|s| (with_suffix(&source, s), with_suffix(&folder.join("mesh.db"), s)))
                .filter(|(from, _)| from.exists()),
        );
        for (from, to) in files {
            std::fs::copy(&from, &to)
                .map_err(|e| StageError::Unreadable(UsbError::IoError(format!("Cannot read {}: {}", from.display(), e))))?;
        }
    }
    // The database library panics on some broken files
    let opened = catch_unwind(AssertUnwindSafe(|| {
        let db = DatabaseService::new(folder)?;
        load_metadata(&db)?;
        PlaylistQuery::get_all(db.db())?;
        Ok::<_, DbError>(db)
    }));
    match opened {
        Ok(Ok(db)) => Ok(db),
        Ok(Err(e)) => Err(StageError::Broken(e.to_string())),
        Err(_) => Err(StageError::Broken("the file is damaged".to_string())),
    }
}

/// Read what is on a stick: the track files and its database.
///
/// The database is optional. Without a working one, all metadata counts as
/// missing, and the next export makes a new one. Errors reading the stick are
/// returned: taking it for empty would plan to copy everything again.
pub fn scan_usb_collection(
    collection_root: &Path,
    progress: Option<ProgressCallback>,
) -> Result<CollectionState, UsbError> {
    let mut state = CollectionState::default();
    let mut metadata: HashMap<String, TrackMetadata> = HashMap::new();

    if collection_root.join("mesh.db").exists() {
        let folder = tempfile::tempdir().map_err(|e| UsbError::IoError(format!("No temporary folder: {}", e)))?;
        match open_copy_of_database(collection_root, folder.path()) {
            Ok(db) => {
                (metadata, state.playlists) = read_stick_database(&db).map_err(|e| UsbError::IoError(e.to_string()))?;
            }
            Err(StageError::Unreadable(e)) => return Err(e),
            Err(StageError::Broken(e)) => {
                log::error!("The database at {:?} is not usable: {}", collection_root, e);
                state.database_unusable = true;
            }
        }
    } else {
        state.database_unusable = true;
    }

    let tracks_dir = collection_root.join("tracks");
    let mut files = Vec::new();
    if tracks_dir.exists() {
        let read_error = |e: std::io::Error| UsbError::IoError(format!("Cannot read {}: {}", tracks_dir.display(), e));
        for entry in std::fs::read_dir(&tracks_dir).map_err(read_error)? {
            let path = entry.map_err(read_error)?.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            // macOS adds a "._" file to every file on such a stick
            if !name.starts_with("._") && matches!(path.extension().and_then(|x| x.to_str()), Some("wav" | "flac")) {
                files.push((path, name));
            }
        }
    }
    let total = files.len();
    for (i, (path, filename)) in files.into_iter().enumerate() {
        if let Some(cb) = &progress {
            cb(i + 1, total);
        }
        let size = std::fs::metadata(&path)
            .map_err(|e| UsbError::IoError(format!("Cannot read {}: {}", path.display(), e)))?
            .len();
        let metadata = metadata.remove(&filename).unwrap_or_default();
        state.tracks.insert(filename.clone(), TrackInfo { path, filename, size, metadata });
    }
    Ok(state)
}

/// Metadata by file name, and the playlists
#[allow(clippy::type_complexity)]
fn read_stick_database(
    db: &DatabaseService,
) -> Result<(HashMap<String, TrackMetadata>, Vec<PlaylistContent>), DbError> {
    let metadata = load_metadata(db)?
        .into_values()
        .filter_map(|metadata| {
            let path = metadata.row.as_ref()?.path.clone();
            // Old exports stored other paths. Players would not find these, so
            // they count as missing.
            let name = path.strip_prefix("tracks/")?.to_string();
            Some((name, metadata))
        })
        .collect();
    let mut playlists = Vec::new();
    for playlist in PlaylistQuery::get_all(db.db())? {
        let tracks = PlaylistQuery::get_tracks(db.db(), playlist.id)?.iter().map(|t| file_name(&t.path)).collect();
        playlists.push(PlaylistContent { playlist, tracks });
    }
    Ok((metadata, playlists))
}

/// Whether the stick has other metadata for a track than the local collection
fn metadata_differs(local: &TrackMetadata, usb: &TrackMetadata) -> bool {
    let plain = |metadata: &TrackMetadata| {
        let mut m = metadata.clone();
        // These belong to the database a record is in
        if let Some(row) = &mut m.row {
            row.id = 0;
            row.path = String::new();
            row.folder_path = String::new();
            row.file_mtime = 0;
            row.file_size = 0;
            row.waveform_path = None;
        }
        m.cue_points.iter_mut().for_each(|c| c.track_id = 0);
        m.saved_loops.iter_mut().for_each(|l| l.track_id = 0);
        m
    };
    plain(local) != plain(usb)
}

/// Playlists in a form that is the same for the same content, whatever their
/// ids are
fn comparable(playlists: &[PlaylistContent]) -> Vec<(String, i32, &[String])> {
    let by_id: HashMap<i64, &Playlist> = playlists.iter().map(|p| (p.playlist.id, &p.playlist)).collect();
    let mut result: Vec<_> = playlists
        .iter()
        .map(|p| (build_qualified_name(&p.playlist, &by_id), p.playlist.sort_order, p.tracks.as_slice()))
        .collect();
    result.sort();
    result
}

/// Compare both collections and list what an export has to do
pub fn build_sync_plan(local: &CollectionState, usb: &CollectionState) -> SyncPlan {
    let mut plan = SyncPlan {
        playlists: local.playlists.clone(),
        rebuild_database: usb.database_unusable,
        unavailable: local.unavailable.clone(),
        ..Default::default()
    };

    // Match is by filename + size only. Track files in the mesh collection are
    // immutable once imported, so filename equality is essentially a content
    // match; size is kept as a cheap defensive check against truncated/
    // corrupted copies. mtime is intentionally NOT compared — it gets reset
    // by any non-mtime-preserving copy (`cp` without `-p`, GUI drag-drop,
    // most backup restores), which would mass-flag every track for re-copy
    // after a host migration.
    for (filename, track) in &local.tracks {
        match usb.tracks.get(filename) {
            Some(on_stick) if on_stick.size == track.size => {
                if metadata_differs(&track.metadata, &on_stick.metadata) {
                    plan.tracks_to_update.push(track.path.clone());
                }
            }
            _ => {
                plan.total_bytes += track.size;
                plan.tracks_to_copy.push(TrackCopy {
                    source: track.path.clone(),
                    destination: Path::new("tracks").join(filename),
                    size: track.size,
                });
            }
        }
    }
    plan.tracks_to_copy.sort_by(|a, b| a.source.cmp(&b.source));
    plan.tracks_to_update.sort();

    // A track whose local file is missing right now stays on the stick, and so
    // does "A.flac" when it is to be replaced by "a.flac": to a stick they are
    // the same file
    let wanted: HashSet<String> = local.playlists.iter().flat_map(|p| &p.tracks).map(|t| t.to_lowercase()).collect();
    plan.tracks_to_delete = usb.tracks.keys().filter(|name| !wanted.contains(&name.to_lowercase())).cloned().collect();
    plan.tracks_to_delete.sort();

    let (ours, theirs) = (comparable(&local.playlists), comparable(&usb.playlists));
    plan.playlists_changed = ours != theirs;
    let entries = |playlists: &[(String, i32, &[String])]| -> HashSet<(String, String)> {
        playlists.iter().flat_map(|(name, _, tracks)| tracks.iter().map(move |t| (name.clone(), t.clone()))).collect()
    };
    let (ours, theirs) = (entries(&ours), entries(&theirs));
    plan.playlist_entries_added = ours.difference(&theirs).count();
    plan.playlist_entries_removed = theirs.difference(&ours).count();

    // For auto-analysis before export
    plan.tracks_missing_lufs = plan
        .tracks_to_copy
        .iter()
        .filter(|copy| {
            local.tracks.get(&file_name(&copy.destination.to_string_lossy()))
                .and_then(|t| t.metadata.row.as_ref())
                .is_none_or(|row| row.lufs.is_none())
        })
        .map(|copy| copy.source.clone())
        .collect();
    if !plan.tracks_missing_lufs.is_empty() {
        log::info!("[LUFS] {} tracks missing LUFS analysis", plan.tracks_missing_lufs.len());
    }

    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collection(tracks: &[(&str, u64)]) -> CollectionState {
        let tracks = tracks.iter().map(|(name, size)| {
            let info = TrackInfo {
                path: Path::new("/music").join(name),
                filename: name.to_string(),
                size: *size,
                metadata: TrackMetadata::default(),
            };
            (name.to_string(), info)
        }).collect();
        CollectionState { tracks, ..Default::default() }
    }

    fn playlist(id: i64, parent_id: Option<i64>, name: &str, tracks: &[&str]) -> PlaylistContent {
        PlaylistContent {
            playlist: Playlist { id, parent_id, name: name.to_string(), sort_order: 0 },
            tracks: tracks.iter().map(|t| t.to_string()).collect(),
        }
    }

    #[test]
    fn the_same_content_needs_nothing() {
        let mut local = collection(&[("a.flac", 10)]);
        local.playlists = vec![playlist(1, None, "Set", &["a.flac"])];
        let mut usb = collection(&[("a.flac", 10)]);
        // Other ids do not matter
        usb.playlists = vec![playlist(77, None, "Set", &["a.flac"])];
        assert!(build_sync_plan(&local, &usb).is_empty());
        assert!(build_sync_plan(&CollectionState::default(), &CollectionState::default()).is_empty());
    }

    #[test]
    fn files_are_compared_by_name_and_size() {
        let mut local = collection(&[("new.flac", 10), ("changed.flac", 20), ("same.flac", 30)]);
        local.playlists = vec![playlist(1, None, "Set", &["new.flac", "changed.flac", "same.flac"])];
        let usb = collection(&[("changed.flac", 21), ("same.flac", 30), ("old.flac", 40)]);
        let plan = build_sync_plan(&local, &usb);
        let copied: Vec<_> = plan.tracks_to_copy.iter().map(|t| t.destination.clone()).collect();
        assert_eq!(copied, [Path::new("tracks").join("changed.flac"), Path::new("tracks").join("new.flac")]);
        assert_eq!(plan.total_bytes, 30);
        assert_eq!(plan.tracks_to_delete, ["old.flac"]);
        // Without loudness they have to be analysed first
        assert_eq!(plan.tracks_missing_lufs.len(), 2);
        assert_eq!(plan.playlist_entries_added, 3);
        assert!(plan.summary().contains("2 tracks to copy"));
    }

    #[test]
    fn a_stick_without_database_is_never_up_to_date() {
        let usb = CollectionState { database_unusable: true, ..Default::default() };
        assert!(!build_sync_plan(&CollectionState::default(), &usb).is_empty());
    }

    #[test]
    fn selecting_a_playlist_includes_everything_below() {
        let all: Vec<Playlist> = [(1, None, "A"), (2, Some(1), "B"), (3, Some(2), "C"), (4, None, "B")]
            .map(|(id, parent, name)| playlist(id, parent, name, &[]).playlist).into();
        let select = |name: &str| {
            let mut ids: Vec<_> = select_playlists(&all, &[name.to_string()]).into_iter().collect();
            ids.sort();
            ids
        };
        assert_eq!(select("A"), [1, 2, 3]);
        assert_eq!(select("A/B"), [2, 3]);
        assert_eq!(select("B"), [4]);
        assert_eq!(select("C"), [3]);
        assert_eq!(select("unknown"), [0; 0]);
    }

    #[test]
    fn qualified_names() {
        let a = playlist(1, None, "Live Sets", &[]).playlist;
        let b = playlist(2, Some(1), "Opening", &[]).playlist;
        // Damaged data: a circle must not hang
        let c = playlist(3, Some(3), "Loop", &[]).playlist;
        let by_id = HashMap::from([(1, &a), (2, &b), (3, &c)]);
        assert_eq!(build_qualified_name(&b, &by_id), "Live Sets/Opening");
        assert!(build_qualified_name(&c, &by_id).starts_with("Loop"));
    }
}
