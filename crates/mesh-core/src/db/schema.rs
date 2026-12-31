//! CozoDB schema definitions for mesh-core
//!
//! This module defines the database schema using Rust structs that map to
//! CozoDB relations. The schema includes:
//!
//! - Core relations: tracks, playlists, cue_points, saved_loops
//! - Graph edges: similar_to, played_after, harmonic_match
//! - ML embeddings: 1280-dim EffNet + PCA-reduced for similarity search
//! - Intensity components: multi-frame audio analysis for scoring

use cozo::DbInstance;
use serde::{Deserialize, Serialize};
use super::DbError;

// ============================================================================
// Core Data Types
// ============================================================================

/// Internal database row representation of a track
///
/// This is the raw database schema - use `Track` from service.rs for the public API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackRow {
    pub id: i64,
    pub path: String,
    pub folder_path: String,
    pub title: String,
    pub original_name: String,
    pub artist: Option<String>,
    pub bpm: Option<f64>,
    pub original_bpm: Option<f64>,
    pub key: Option<String>,
    pub duration_seconds: f64,
    pub lufs: Option<f32>,
    pub integrated_lufs: Option<f32>,
    pub drop_marker: Option<i64>,
    /// First beat position in samples (for beat grid regeneration)
    pub first_beat_sample: i64,
    pub file_mtime: i64,
    pub file_size: i64,
    pub waveform_path: Option<String>,
}

/// A playlist (can be nested)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub sort_order: i32,
}

/// Association between playlist and track
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistTrack {
    pub playlist_id: i64,
    pub track_id: i64,
    pub sort_order: i32,
}

/// A cue point on a track (database format)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CuePoint {
    pub track_id: i64,
    pub index: u8,
    pub sample_position: i64,
    pub label: Option<String>,
    pub color: Option<String>,
}

impl CuePoint {
    /// Create from runtime CuePoint format
    ///
    /// Converts from audio_file::CuePoint (u64 sample, String label)
    /// to database format (i64 sample, Option<String> label).
    pub fn from_runtime(track_id: i64, cue: &crate::audio_file::CuePoint) -> Self {
        Self {
            track_id,
            index: cue.index,
            sample_position: cue.sample_position as i64,
            label: if cue.label.is_empty() { None } else { Some(cue.label.clone()) },
            color: cue.color.clone(),
        }
    }
}

/// A saved loop on a track (database format)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedLoop {
    pub track_id: i64,
    pub index: u8,
    pub start_sample: i64,
    pub end_sample: i64,
    pub label: Option<String>,
    pub color: Option<String>,
}

impl SavedLoop {
    /// Create from runtime SavedLoop format
    ///
    /// Converts from audio_file::SavedLoop (u64 samples)
    /// to database format (i64 samples).
    pub fn from_runtime(track_id: i64, loop_: &crate::audio_file::SavedLoop) -> Self {
        Self {
            track_id,
            index: loop_.index,
            start_sample: loop_.start_sample as i64,
            end_sample: loop_.end_sample as i64,
            label: if loop_.label.is_empty() { None } else { Some(loop_.label.clone()) },
            color: loop_.color.clone(),
        }
    }
}

/// A stem link for prepared mode (linking stems between tracks)
///
/// Allows replacing a stem (e.g., drums) from one track with another track's stem,
/// aligned at their respective drop markers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StemLink {
    /// Track that owns this link
    pub track_id: i64,
    /// Which stem slot is being replaced (0=vocals, 1=drums, 2=bass, 3=other)
    pub stem_index: u8,
    /// Source track providing the replacement stem
    pub source_track_id: i64,
    /// Which stem to use from source (0=vocals, 1=drums, 2=bass, 3=other)
    pub source_stem: u8,
}

// ============================================================================
// Graph Edge Types
// ============================================================================

/// Similarity edge between two tracks (computed from vector search)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarTo {
    pub from_track: i64,
    pub to_track: i64,
    pub similarity_score: f32,
}

// ============================================================================
// Session History Types
// ============================================================================

/// A DJ session (one continuous play session, started each time mesh-player launches)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    /// Unix millisecond timestamp at session start — also serves as unique session ID
    pub id: i64,
    /// Unix millisecond timestamp when session ended (None if still active)
    pub ended_at: Option<i64>,
}

/// Data captured when a track is first loaded to a deck
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackPlayRecord {
    pub session_id: i64,
    /// Unix ms timestamp of load — composite key with session_id
    pub loaded_at: i64,
    pub track_path: String,
    /// "{artist} - {title}" display name, self-contained for set reconstruction
    pub track_name: String,
    pub track_id: Option<i64>,
    pub deck_index: u8,
    /// "browser" or "suggestions"
    pub load_source: String,
    pub suggestion_score: Option<f32>,
    /// JSON: [["Key ▲", "#2d8a4e"], ...]
    pub suggestion_tags_json: Option<String>,
    pub suggestion_energy_dir: Option<f32>,
}

/// Playback data filled in after play starts and when track is finalized
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackPlayUpdate {
    pub play_started_at: Option<i64>,
    pub play_start_sample: Option<i64>,
    pub play_ended_at: Option<i64>,
    pub seconds_played: Option<f32>,
    pub hot_cues_used_json: Option<String>,
    pub loop_was_active: bool,
    /// JSON: ["Artist A - Title X", "Artist B - Title Y"]
    pub played_with_json: Option<String>,
}

/// Harmonic compatibility type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HarmonicMatchType {
    /// Same key
    Same,
    /// Adjacent on Camelot wheel (e.g., 8A to 8B or 7A)
    Adjacent,
    /// Energy boost (+1 on wheel)
    EnergyBoost,
    /// Energy drop (-1 on wheel)
    EnergyDrop,
}

impl HarmonicMatchType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Adjacent => "adjacent",
            Self::EnergyBoost => "energy_boost",
            Self::EnergyDrop => "energy_drop",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "same" => Some(Self::Same),
            "adjacent" => Some(Self::Adjacent),
            "energy_boost" => Some(Self::EnergyBoost),
            "energy_drop" => Some(Self::EnergyDrop),
            _ => None,
        }
    }
}

/// Harmonic compatibility between two tracks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarmonicMatch {
    pub from_track: i64,
    pub to_track: i64,
    pub match_type: HarmonicMatchType,
}


/// ML analysis results. It has no iced dependencies.
///
/// MuQ-MuLan emits a 512-d embedding only — no genre / classification head.
/// These fields are kept for schema compatibility (older rows may still
/// carry genre info from the prior MAEST integration) but new analyses
/// always populate them as `None` / empty. Downstream consumers
/// (USB sync, suggestion scoring) already tolerate missing genre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MlAnalysisData {
    /// Legacy: top genre label from the MAEST 519-class head. Always
    /// `None` under MuQ-MuLan; preserved on older rows for back-compat.
    pub top_genre: Option<String>,
    /// Legacy: per-style scores from MAEST. Always empty under MuQ-MuLan.
    pub genre_scores: Vec<(String, f32)>,
}

// ============================================================================
// Schema Creation
// ============================================================================

/// Get the set of existing relation names in the database
fn get_existing_relations(db: &DbInstance) -> Result<std::collections::HashSet<String>, DbError> {
    let result = db
        .run_script("::relations", Default::default(), cozo::ScriptMutability::Immutable)
        .map_err(|e| DbError::Schema(e.to_string()))?;

    // The result has columns [name, arity, access_level, description]
    // We want the first column (name)
    let mut relations = std::collections::HashSet::new();
    for row in result.rows {
        if let Some(name) = row.first().and_then(|v| v.get_str()) {
            relations.insert(name.to_string());
        }
    }
    Ok(relations)
}

/// Create all required relations in the database (idempotent)
///
/// This function checks which relations already exist and only creates
/// missing ones. Safe to call multiple times.
pub fn create_all_relations(db: &DbInstance) -> Result<(), DbError> {
    let existing = get_existing_relations(db)?;
    log::debug!("Existing relations: {:?}", existing);

    // Clean up stale temp relations from interrupted migrations.
    // Avoid underscore-prefixed names — CozoDB treats them as session-scoped.
    for stale in &["tracks_staging", "tracks_old"] {
        if existing.contains(*stale) {
            log::warn!("Found stale '{}' from interrupted migration, removing", stale);
            let _ = db.run_script(
                &format!("::remove {}", stale),
                Default::default(),
                cozo::ScriptMutability::Mutable,
            );
        }
    }

    // Run migrations on existing relations (drop + recreate if columns changed)
    if existing.contains("tracks") {
        migrate_tracks_if_needed(db)?;
    }
    if existing.contains("ml_analysis") {
        migrate_ml_analysis_if_needed(db)?;
    }

    // Its first format had other names, and nothing filled it. It is built from
    // the play history anyway.
    if existing.contains("played_after") && !column_names(db, "played_after")?.iter().any(|c| c == "from_id") {
        run_schema(db, "::remove played_after")?;
    }

    // Ensure all relations exist. run_schema() treats "already exists" as success,
    // so this is safe to call unconditionally on databases from older versions
    // that may be missing relations added after initial export.
    create_tracks_relation(db)?;
    create_playlists_relation(db)?;
    create_playlist_tracks_relation(db)?;
    create_cue_points_relation(db)?;
    create_saved_loops_relation(db)?;
    create_stem_links_relation(db)?;
    create_similar_to_relation(db)?;
    create_harmonic_match_relation(db)?;
    create_sessions_relation(db)?;
    create_track_plays_relation(db)?;
    create_track_tags_relation(db)?;
    create_ml_analysis_relation(db)?;

    // ML embedding relation + HNSW index.
    // Branch `muq-mulan-integration`: MuQ-MuLan-large 512-dim joint-space
    // audio embedding (l2-normalized, averaged across 10 s clips).
    // Replaces both the earlier MAEST 2304-dim and the original EffNet
    // 1280-dim schemas. Migration probes the existing relation with a
    // 512-element vector; if the typed schema rejects it we drop the
    // index + relation and recreate at the new dim. Embeddings are
    // repopulated on next reanalysis. No rollback —
    // see documents/embedding-models-research.md::Phase 2.
    let mut new_embeddings = !existing.contains("ml_embeddings");
    if !new_embeddings {
        let needs_migration = {
            let mut params = std::collections::BTreeMap::new();
            params.insert(
                "vec".to_string(),
                cozo::DataValue::List((0..512).map(|_| cozo::DataValue::from(0.0_f64)).collect()),
            );
            let probe = db.run_script(
                "?[track_id, vec] <- [[-1, $vec]] :put ml_embeddings {track_id => vec}",
                params,
                cozo::ScriptMutability::Mutable,
            );
            if probe.is_err() {
                true
            } else {
                // Probe row landed — clean it up. Schema is already 512-wide.
                let _ = db.run_script(
                    "?[track_id] <- [[-1]] :rm ml_embeddings {track_id}",
                    std::collections::BTreeMap::new(),
                    cozo::ScriptMutability::Mutable,
                );
                false
            }
        };
        if needs_migration {
            log::warn!("Migrating ml_embeddings to MuQ-MuLan 512-dim — rerun analysis to repopulate");
            let _ = db.run_script("::hnsw drop ml_embeddings:similarity_index", std::collections::BTreeMap::new(), cozo::ScriptMutability::Mutable);
            let _ = db.run_script("::remove ml_embeddings", std::collections::BTreeMap::new(), cozo::ScriptMutability::Mutable);
            new_embeddings = true;
        }
    }
    create_ml_embeddings_relation(db)?;
    if new_embeddings {
        log::debug!("Creating 'ml_embeddings' HNSW index");
        create_ml_embeddings_index(db)?;
    }

    // Round-7.7: 1024-d MuQ-MuLan Conformer hidden state, populated alongside
    // the 512-d ml_embeddings. Used as the input substrate for the intensity
    // probe (V18.X+) per the MuQ paper's recipe. No HNSW index — this table
    // is read sequentially by `intensity_axis.project()`, not by similarity
    // search. Relation is created additively; existing rows in `ml_embeddings`
    // simply have no corresponding row here until re-analysis populates them
    // (mesh-cue surfaces a re-analysis prompt to the user when this gap is
    // detected).
    create_ml_intensity_embeddings_relation(db)?;

    // V18.X intensity scalar: projected once at analysis time from the
    // 1024-d Conformer hidden through the active intensity axis, stamped
    // with the axis version so a future axis can re-project from the stored
    // hidden states without re-analysis. Read by suggestion scoring (pooled
    // percentile rank), opener mode, and the browser intensity columns.
    // Synced to USB (the 1024-d hidden states are NOT — devices only need
    // the scalar).
    create_intensity_score_relation(db)?;

    // Stem energy density relation (vocal + other)
    create_stem_energy_relation(db)?;

    // Transition graph: tracks played together → time-decayed co-play edges
    // Built explicitly via build_played_after_graph(); not auto-populated on import.
    create_played_after_relation(db)?;

    // PCA-reduced embeddings for brute-force similarity scoring.
    // Dynamic dimensionality (auto-detected via 95% explained variance).
    // Built via "Build Similarity Index" in mesh-cue or auto-rebuilt after import.
    //
    // Migration: old DBs have <F32; 128> typed vectors + HNSW index.
    // New schema uses [Float] (untyped list, any dimension). Drop and recreate
    // if the old typed relation exists — PCA will be rebuilt on next index build.
    if existing.contains("ml_pca_embeddings") {
        // Check if it's the old fixed-128 schema by trying to store a short vector
        let params = std::collections::BTreeMap::new();
        let test_result = db.run_script(
            "?[track_id, vec] <- [[0, [1.0, 2.0, 3.0]]] :put ml_pca_embeddings {track_id => vec}",
            params,
            cozo::ScriptMutability::Mutable,
        );
        if test_result.is_err() {
            // Old typed schema — drop and recreate
            log::info!("Migrating ml_pca_embeddings from fixed <F32; 128> to dynamic [Float]");
            let _ = db.run_script("::hnsw drop ml_pca_embeddings:similarity_index", std::collections::BTreeMap::new(), cozo::ScriptMutability::Mutable);
            let _ = db.run_script("::remove ml_pca_embeddings", std::collections::BTreeMap::new(), cozo::ScriptMutability::Mutable);
        } else {
            // Clean up test row
            let _ = db.run_script("?[track_id] <- [[0]] :rm ml_pca_embeddings {track_id}", std::collections::BTreeMap::new(), cozo::ScriptMutability::Mutable);
        }
    }
    create_ml_pca_embeddings_relation(db)?;

    // NOTE (round-7.7 intensity rewire): the V15-era `pca_aggression_axis`
    // and legacy 10-component `track_intensity` relations are soft-retired —
    // no longer created for new DBs, never read or written. Existing DBs
    // keep their orphan rows untouched; a future DB-versioning pass can
    // drop them. Intensity now lives in `intensity_score` (scalar per
    // track, projected at analysis time).

    // Aggression calibration: user pairwise comparison data
    create_aggression_calibration_pairs_relation(db)?;

    // Calibration completion snapshot — prevents re-prompting on library
    // restart once the user has finished calibrating this library state.
    create_calibration_completion_relation(db)?;

    // Cached graph positions (t-SNE / UMAP) for deterministic communities
    create_graph_positions_relation(db)?;
    create_graph_clusters_relation(db)?;

    Ok(())
}

fn run_schema(db: &DbInstance, script: &str) -> Result<(), DbError> {
    match db.run_script(script, Default::default(), cozo::ScriptMutability::Mutable) {
        Ok(_) => Ok(()),
        Err(e) => {
            let msg = e.to_string();
            // {:create} fails if the relation already exists. Treat this as
            // success so schema init is fully idempotent — safe to re-run on
            // databases from older versions that may have some but not all
            // relations.
            if msg.contains("already exists") || msg.contains("conflicts with an existing one") {
                Ok(())
            } else {
                Err(DbError::Schema(msg))
            }
        }
    }
}

fn create_tracks_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, &create_tracks_script("tracks"))
}

fn create_playlists_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create playlists {
            id: Int =>
            parent_id: Int?,
            name: String,
            sort_order: Int
        }}
    "#)
}

fn create_playlist_tracks_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create playlist_tracks {
            playlist_id: Int,
            track_id: Int =>
            sort_order: Int
        }}
    "#)
}

fn create_cue_points_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create cue_points {
            track_id: Int,
            index: Int =>
            sample_position: Int,
            label: String?,
            color: String?
        }}
    "#)
}

fn create_saved_loops_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create saved_loops {
            track_id: Int,
            index: Int =>
            start_sample: Int,
            end_sample: Int,
            label: String?,
            color: String?
        }}
    "#)
}

fn create_stem_links_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create stem_links {
            track_id: Int,
            stem_index: Int =>
            source_track_id: Int,
            source_stem: Int
        }}
    "#)
}

fn create_similar_to_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create similar_to {
            from_track: Int,
            to_track: Int =>
            similarity_score: Float
        }}
    "#)
}

fn create_sessions_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create sessions {
            id: Int =>
            ended_at: Int?
        }}
    "#)
}

fn create_track_plays_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create track_plays {
            session_id: Int,
            loaded_at: Int =>
            track_path: String,
            track_name: String,
            track_id: Int?,
            deck_index: Int,
            load_source: String,
            suggestion_score: Float?,
            suggestion_tags_json: String?,
            suggestion_energy_dir: Float?,
            play_started_at: Int?,
            play_start_sample: Int?,
            play_ended_at: Int?,
            seconds_played: Float?,
            hot_cues_used_json: String?,
            loop_was_active: Bool default false,
            played_with_json: String?
        }}
    "#)
}

fn create_harmonic_match_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create harmonic_match {
            from_track: Int,
            to_track: Int =>
            match_type: String
        }}
    "#)
}

fn create_track_tags_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create track_tags {
            track_id: Int,
            label: String =>
            color: String?,
            sort_order: Int default 0
        }}
    "#)
}

fn create_ml_analysis_relation(db: &DbInstance) -> Result<(), DbError> {
    run_schema(db, r#"
        {:create ml_analysis {
            track_id: Int =>
            top_genre: String?,
            genre_scores_json: String?
        }}
    "#)
}

/// Check if ml_analysis needs schema migration (e.g., the legacy 14-column
/// schema is still in place). If so, drop and recreate. ML data is
/// regenerated via Similarity reanalysis.
fn migrate_ml_analysis_if_needed(db: &DbInstance) -> Result<(), DbError> {
    let result = db
        .run_script("::columns ml_analysis", Default::default(), cozo::ScriptMutability::Immutable)
        .map_err(|e| DbError::Schema(e.to_string()))?;

    let has_column = |name: &str| -> bool {
        result.rows.iter().any(|row| {
            row.first().and_then(|v| v.get_str()) == Some(name)
        })
    };

    // Trigger migration when the legacy classification-head columns are still
    // present (pre-MuQ-MuLan schema). Drop+recreate is fine — analysis is
    // regenerated via the Similarity reanalysis pipeline.
    let needs_migration = has_column("vocal_presence");

    if needs_migration {
        log::info!("Migrating 'ml_analysis' schema: collapsing to MuQ-MuLan-compatible (top_genre + genre_scores_json kept for back-compat, always empty for new rows)");
        db.run_script("::remove ml_analysis", Default::default(), cozo::ScriptMutability::Mutable)
            .map_err(|e| DbError::Schema(e.to_string()))?;
        create_ml_analysis_relation(db)?;
    }

    Ok(())
}

/// The columns of `tracks` after its `id`: name, type, and what a track gets
/// if its database is older than the column. Without that, the column has
/// existed from the start.
const TRACK_COLUMNS: &[(&str, &str, Option<&str>)] = &[
    ("path", "String", None),
    ("folder_path", "String", None),
    ("title", "String", None), // was called "name"
    ("original_name", "String default ''", Some("''")),
    ("artist", "String?", None),
    ("bpm", "Float?", None),
    ("original_bpm", "Float?", None),
    ("key", "String?", None),
    ("duration_seconds", "Float", None),
    ("lufs", "Float?", None),
    ("integrated_lufs", "Float?", Some("null")),
    ("drop_marker", "Int?", None),
    ("first_beat_sample", "Int default 0", Some("0")),
    ("file_mtime", "Int", None),
    ("file_size", "Int", None),
    ("waveform_path", "String?", None),
];

fn create_tracks_script(relation: &str) -> String {
    let columns: Vec<String> = TRACK_COLUMNS.iter().map(|(name, kind, _)| format!("{name}: {kind}")).collect();
    format!("{{:create {relation} {{ id: Int => {} }}}}", columns.join(", "))
}

/// The names of a relation's columns
fn column_names(db: &DbInstance, relation: &str) -> Result<Vec<String>, DbError> {
    let result = db
        .run_script(&format!("::columns {relation}"), Default::default(), cozo::ScriptMutability::Immutable)
        .map_err(|e| DbError::Schema(e.to_string()))?;
    Ok(result.rows.iter().filter_map(|row| row.first()?.get_str().map(str::to_string)).collect())
}

/// Bring the tracks relation of any earlier version to the current columns.
///
/// CozoDB doesn't support ALTER TABLE. We use `::rename` for an atomic swap:
///
/// 1. Create `tracks_staging` with the target schema
/// 2. Copy all rows from `tracks` → `tracks_staging` (with defaults for new columns)
/// 3. Verify row count matches
/// 4. Atomic swap: `::rename tracks -> tracks_old, tracks_staging -> tracks`
/// 5. Drop `tracks_old`
///
/// The `::rename` in step 4 is atomic — `tracks` always exists with valid data.
/// Crash before step 4: old `tracks` is untouched, `tracks_staging` is cleaned up
/// on next startup. Crash after step 4: `tracks` has new schema, `tracks_old`
/// is cleaned up on next startup.
fn migrate_tracks_if_needed(db: &DbInstance) -> Result<(), DbError> {
    let existing = column_names(db, "tracks")?;
    let has = |name: &str| existing.iter().any(|column| column == name);
    let missing: Vec<&str> = TRACK_COLUMNS.iter().map(|(name, ..)| *name).filter(|name| !has(name)).collect();
    if missing.is_empty() {
        return Ok(());
    }

    // What to read from the old relation, and what the other columns are set to
    let mut read = vec!["id"];
    let mut set = Vec::new();
    for (name, _, default) in TRACK_COLUMNS {
        if has(name) {
            read.push(name);
        } else if *name == "title" && has("name") {
            read.push("name");
            set.push("title = name".to_string());
        } else if let Some(default) = default {
            set.push(format!("{name} = {default}"));
        } else {
            return Err(DbError::Schema(format!("The tracks in this database have no '{name}'")));
        }
    }

    let old_count = count_relation(db, "tracks")?;
    log::info!("Migrating 'tracks' schema: adding {missing:?} to {old_count} tracks");

    let run = |step: &str, script: &str| {
        db.run_script(script, Default::default(), cozo::ScriptMutability::Mutable)
            .map_err(|e| DbError::Schema(format!("Failed to {step}: {e}")))
    };

    run("create staging relation", &create_tracks_script("tracks_staging"))?;
    if old_count > 0 {
        let columns = TRACK_COLUMNS.iter().map(|(name, ..)| *name).collect::<Vec<_>>().join(", ");
        run("copy tracks to staging", &format!(
            "?[id, {columns}] := *tracks{{{}}}, {} :put tracks_staging {{id => {columns}}}",
            read.join(", "), set.join(", "),
        ))?;
    }

    // Verify staging has all rows before touching old data
    let staging_count = count_relation(db, "tracks_staging")?;
    if staging_count != old_count {
        let _ = run("remove staging relation", "::remove tracks_staging");
        return Err(DbError::Schema(format!(
            "Migration verification failed: expected {} tracks in staging, got {}. Old data preserved.",
            old_count, staging_count
        )));
    }

    // Atomic swap — tracks always exists with valid data
    run("swap tracks", "::rename tracks -> tracks_old, tracks_staging -> tracks")?;
    // Safe — tracks already points to new data
    let _ = run("remove old tracks", "::remove tracks_old");

    log::info!("Tracks migration complete — {} tracks migrated successfully", staging_count);
    Ok(())
}

/// Count rows in a CozoDB stored relation
fn count_relation(db: &DbInstance, relation: &str) -> Result<usize, DbError> {
    let query = format!("?[count(id)] := *{}{{id}}", relation);
    let result = db
        .run_script(&query, Default::default(), cozo::ScriptMutability::Immutable)
        .map_err(|e| DbError::Schema(e.to_string()))?;
    let count = result.rows.first()
        .and_then(|row| row.first())
        .and_then(|v| v.get_int())
        .unwrap_or(0) as usize;
    Ok(count)
}

fn create_ml_embeddings_relation(db: &DbInstance) -> Result<(), DbError> {
    // MuQ-MuLan-large 512-dim joint-space audio embedding, populated by
    // ML import / re-analyse. Replaces the earlier MAEST 2304-dim vector.
    run_schema(db, r#"
        {:create ml_embeddings {
            track_id: Int =>
            vec: <F32; 512>
        }}
    "#)
}

fn create_ml_intensity_embeddings_relation(db: &DbInstance) -> Result<(), DbError> {
    // Round-7.7: MuQ-MuLan-large 1024-dim Conformer hidden state, populated
    // alongside ml_embeddings. The intensity-axis probe (V18.X+) reads from
    // this table; the 512-d ml_embeddings table is reserved for similarity
    // (HNSW index) and future text-tower work.
    //
    // Per the MuQ paper (arXiv 2501.01108): probe tasks like the V18
    // intensity head do better on the 1024-d pre-projection hidden states
    // than on the 512-d post-projection joint-space output.
    //
    // No HNSW index here — intensity is a per-track scalar projection, not a
    // similarity space. Sequential reads via `intensity_axis.project()`.
    run_schema(db, r#"
        {:create ml_intensity_embeddings {
            track_id: Int =>
            vec: <F32; 1024>
        }}
    "#)
}

fn create_ml_embeddings_index(db: &DbInstance) -> Result<(), DbError> {
    // Ensure the relation exists first
    create_ml_embeddings_relation(db)?;

    // HNSW index for MuQ-MuLan embeddings.
    // m=32 to match prior MAEST tuning; the model already l2-normalizes
    // per-clip outputs so cosine + averaged embedding remains a sensible
    // similarity geometry.
    let result = db.run_script(
        r#"
        ::hnsw create ml_embeddings:similarity_index {
            dim: 512,
            m: 32,
            ef_construction: 300,
            dtype: F32,
            fields: [vec],
            distance: Cosine,
            extend_candidates: true,
            keep_pruned_connections: false
        }
        "#,
        Default::default(),
        cozo::ScriptMutability::Mutable,
    );

    match result {
        Ok(_) => {
            log::info!("ML embeddings HNSW index created successfully");
            Ok(())
        }
        Err(e) => {
            let err_str = e.to_string();
            if err_str.contains("already exists") {
                log::debug!("ML embeddings HNSW index already exists");
                Ok(())
            } else {
                Err(DbError::Schema(err_str))
            }
        }
    }
}

fn create_intensity_score_relation(db: &DbInstance) -> Result<(), DbError> {
    // One scalar per track: `project_normalised` output of the active
    // intensity axis over the track's 1024-d Conformer hidden state,
    // computed at analysis time (batch import / reanalysis) or by the
    // startup backfill. `axis_version` is the axis JSON's `version` field;
    // rows whose version differs from the active axis are re-projected at
    // mesh-cue startup (where the hidden states exist) or refreshed on the
    // next USB export.
    run_schema(db, r#"
        {:create intensity_score {
            track_id: Int =>
            intensity: Float,
            axis_version: String
        }}
    "#)
}

fn create_stem_energy_relation(db: &DbInstance) -> Result<(), DbError> {
    // Per-stem RMS energy density as fraction of total (vocals + drums + bass + other).
    // Point-lookup only — no HNSW needed.
    run_schema(db, r#"
        {:create stem_energy {
            track_id: Int =>
            vocal_density: Float,
            drums_density: Float,
            bass_density: Float,
            other_density: Float
        }}
    "#)
}

fn create_played_after_relation(db: &DbInstance) -> Result<(), DbError> {
    // Transition graph: how many times track A was playing when track B started.
    // Bidirectional (both directions stored separately). Built from track_plays.played_with_json
    // via build_played_after_graph(). Point-lookup only — no HNSW.
    // Time-decayed at query time: weight = count * exp(-age_days / 30.0).
    run_schema(db, r#"
        {:create played_after {
            from_id: Int,
            to_id: Int =>
            count: Int,
            last_played_epoch: Int
        }}
    "#)
}


fn create_calibration_completion_relation(db: &DbInstance) -> Result<(), DbError> {
    // Snapshot of the library state at the moment the user finished
    // calibration (either auto-stop or manual "Finish Early"). Used on
    // subsequent launches to decide whether to re-prompt: if the library
    // hasn't grown materially since finish, the coverage-check modal stays
    // closed. Cleared by "Restart Aggression Calibration".
    //
    // id=0 (single-row relation), track_count and pair_count are the
    // snapshot counts, finished_at is a UNIX timestamp for diagnostics.
    run_schema(db, r#"
        {:create calibration_completion {
            id: Int =>
            track_count: Int,
            pair_count: Int,
            finished_at: Int
        }}
    "#)
}

fn create_aggression_calibration_pairs_relation(db: &DbInstance) -> Result<(), DbError> {
    // User pairwise comparisons for aggression calibration.
    // Each row records "user judged track_a vs track_b" with choice:
    //   0 = track_a more aggressive, 1 = track_b more aggressive, 2 = about equal.
    // Auto-incrementing id. Pairs accumulate across calibration sessions.
    run_schema(db, r#"
        {:create aggression_calibration_pairs {
            id: Int =>
            track_a: Int,
            track_b: Int,
            choice: Int,
            timestamp: Int
        }}
    "#)
}

fn create_graph_positions_relation(db: &DbInstance) -> Result<(), DbError> {
    // Cached 2D positions from t-SNE/UMAP layout.
    // cache_key = hash of (sorted track IDs, algorithm, normalize, whitening).
    // Reused across restarts for deterministic community detection.
    // Invalidated when the track set or settings change (different cache_key).
    run_schema(db, r#"
        {:create graph_positions {
            cache_key: String,
            track_id: Int =>
            x: Float,
            y: Float
        }}
    "#)
}

fn create_graph_clusters_relation(db: &DbInstance) -> Result<(), DbError> {
    // Cached clustering result (clusters + confidence + colors + thresholds)
    // serialized as JSON. Same cache_key as graph_positions.
    // Required because HDBSCAN has internal non-determinism — even with
    // identical positions, different runs can produce slightly different
    // community counts. Caching the full result ensures stable communities.
    run_schema(db, r#"
        {:create graph_clusters {
            cache_key: String =>
            data_json: String
        }}
    "#)
}

fn create_ml_pca_embeddings_relation(db: &DbInstance) -> Result<(), DbError> {
    // PCA-projected embeddings with dynamic dimensionality (auto-detected via
    // 95% explained variance threshold). Uses [Float] list instead of typed
    // <F32; N> to support variable dimensions across index rebuilds.
    // No HNSW index — brute-force cosine distance is used for scoring.
    run_schema(db, r#"
        {:create ml_pca_embeddings {
            track_id: Int =>
            vec: [Float]
        }}
    "#)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tracks` in every format it ever had, oldest first
    const OLD_TRACKS: [&str; 4] = [
        // January 2026
        "name: String, artist: String?, bpm: Float?, original_bpm: Float?, key: String?, duration_seconds: Float, \
         lufs: Float?, drop_marker: Int?",
        "name: String, artist: String?, bpm: Float?, original_bpm: Float?, key: String?, duration_seconds: Float, \
         lufs: Float?, drop_marker: Int?, first_beat_sample: Int default 0",
        // February 2026
        "name: String, artist: String?, bpm: Float?, original_bpm: Float?, key: String?, duration_seconds: Float, \
         lufs: Float?, integrated_lufs: Float?, drop_marker: Int?, first_beat_sample: Int default 0",
        "name: String, original_name: String default '', artist: String?, bpm: Float?, original_bpm: Float?, \
         key: String?, duration_seconds: Float, lufs: Float?, integrated_lufs: Float?, drop_marker: Int?, \
         first_beat_sample: Int default 0",
    ];

    /// Put two tracks into a new database, in one of the old formats
    fn fill_old_database(db: &DbInstance, version: usize) {
        let columns = OLD_TRACKS[version];
        let run = |script: &str| {
            db.run_script(script, Default::default(), cozo::ScriptMutability::Mutable)
                .unwrap_or_else(|e| panic!("version {version}: {e}\n{script}"))
        };
        run(&format!(
            "{{:create tracks {{ id: Int => path: String, folder_path: String, {columns}, \
             file_mtime: Int, file_size: Int, waveform_path: String? }}}}"
        ));
        run("{:create played_after { from_track: Int, to_track: Int => count: Int, avg_transition_quality: Float? }}");
        run("{:create ml_embeddings { track_id: Int => vec: <F32; 1280> }}");
        // This one had no default when it was new
        let (lufs, null) = if columns.contains("integrated_lufs") { ("integrated_lufs, ", "null, ") } else { ("", "") };
        run(&format!("?[id, path, folder_path, name, artist, bpm, original_bpm, key, duration_seconds, lufs, {lufs}drop_marker, \
             file_mtime, file_size, waveform_path] <- [\
             [7, '/a.flac', 'dnb', 'One', 'Me', 174.0, 174.0, '8A', 300.5, -9.0, {null}1234, 5, 6, null], \
             [8, '/b.flac', '', 'Two', null, null, null, null, 10.0, null, {null}null, 5, 6, null]] \
             :put tracks {{id => path, folder_path, name, artist, bpm, original_bpm, key, duration_seconds, lufs, {lufs}\
             drop_marker, file_mtime, file_size, waveform_path}}"));
    }

    #[test]
    fn databases_of_all_earlier_versions_open() {
        for version in 0..OLD_TRACKS.len() {
            let db = DbInstance::new("mem", "", "").unwrap();
            fill_old_database(&db, version);
            let run = |script: &str| {
                db.run_script(script, Default::default(), cozo::ScriptMutability::Mutable)
                    .unwrap_or_else(|e| panic!("version {version}: {e}\n{script}"))
            };

            // The second time finds everything in place
            create_all_relations(&db).unwrap_or_else(|e| panic!("version {version}: {e}"));
            create_all_relations(&db).unwrap();

            let rows = run("?[id, title, original_name, artist, bpm, integrated_lufs, first_beat_sample, drop_marker] := \
                            *tracks{id, title, original_name, artist, bpm, integrated_lufs, first_beat_sample, drop_marker}").rows;
            assert_eq!(rows.len(), 2, "version {version}");
            assert_eq!(rows[0][1].get_str(), Some("One"));
            assert_eq!(rows[0][2].get_str(), Some(""));
            assert_eq!(rows[0][4].get_float(), Some(174.0));
            assert_eq!(rows[0][5], cozo::DataValue::Null);
            assert_eq!(rows[0][6].get_int(), Some(0));
            assert_eq!(rows[0][7].get_int(), Some(1234));
            assert_eq!(rows[1][3], cozo::DataValue::Null);
            run("?[from_id, to_id] := *played_after{from_id, to_id}");
            assert!(run("::indices ml_embeddings").rows.iter().any(|r| r[0].get_str() == Some("similarity_index")));
        }
    }

    /// Makes the file that the release's start test on Windows opens:
    /// `OLD_DATABASE=packaging/windows-start-test/mesh.db cargo test -p mesh-core old_database_file -- --ignored`
    #[test]
    #[ignore = "writes a file"]
    fn old_database_file() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(std::env::var("OLD_DATABASE").unwrap());
        let _ = std::fs::remove_file(&path);
        fill_old_database(&DbInstance::new("sqlite", path, "").unwrap(), 1);
    }


    #[test]
    fn test_harmonic_match_type() {
        assert_eq!(HarmonicMatchType::Same.as_str(), "same");
        assert_eq!(HarmonicMatchType::from_str("adjacent"), Some(HarmonicMatchType::Adjacent));
        assert_eq!(HarmonicMatchType::from_str("invalid"), None);
    }
}
