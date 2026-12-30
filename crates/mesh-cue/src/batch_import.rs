//! Batch import system for stem files
//!
//! Scans an import folder for stem files, groups them by track name,
//! and processes them in parallel using a worker pool.
//!
//! # File Naming Convention
//!
//! Stems should follow the pattern: `BaseName_(StemType).wav`
//! - `Artist - Track_(Vocals).wav`
//! - `Artist - Track_(Drums).wav`
//! - `Artist - Track_(Bass).wav`
//! - `Artist - Track_(Other).wav`
//!
//! # Usage
//!
//! ```ignore
//! let (progress_tx, progress_rx) = std::sync::mpsc::channel();
//! let (cancel_tx, cancel_rx) = std::sync::mpsc::channel();
//!
//! let config = ImportConfig {
//!     import_folder: PathBuf::from("~/Music/mesh-collection/import"),
//!     collection_path: PathBuf::from("~/Music/mesh-collection"),
//!     bpm_config: BpmConfig::default(),
//! };
//!
//! std::thread::spawn(move || {
//!     run_batch_import(config, progress_tx, cancel_rx);
//! });
//!
//! // Poll progress_rx for updates
//! ```

use crate::analysis::{analyze_audio, AnalysisResult};
use crate::config::{BpmConfig, BpmSource, LoudnessConfig};
use crate::export::export_stem_file;
use crate::import::StemImporter;
use crate::ml_analysis::{self, MlAnalysisResult};
use crate::separation::{SeparationConfig, SeparationService, StemData};
use anyhow::{Context, Result};
use mesh_core::db::{DatabaseService, MlAnalysisData, Track};
use mesh_core::audio_file::StemBuffers;
use mesh_core::types::{StereoSample, SAMPLE_RATE};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Instant;

/// RAII guard for temp file cleanup - deletes file on drop unless disarmed.
///
/// This ensures temp files are cleaned up even on early returns or panics.
/// Use `disarm()` if you want to keep the file (e.g., after successful move).
struct TempFileGuard {
    path: PathBuf,
    disarmed: bool,
}

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, disarmed: false }
    }

    /// Prevent cleanup on drop (call after successful move/rename)
    #[allow(dead_code)]
    fn disarm(&mut self) {
        self.disarmed = true;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if !self.disarmed {
            if let Err(e) = std::fs::remove_file(&self.path) {
                // Only warn if file exists - it's OK if it was never created
                if e.kind() != std::io::ErrorKind::NotFound {
                    log::warn!("Failed to cleanup temp file {:?}: {}", self.path, e);
                }
            }
        }
    }
}

/// Run audio analysis in an isolated subprocess.
///
/// Essentia's C++ library is NOT thread-safe - it has global state for logging,
/// FFT plan caches, and algorithm registries. Running multiple threads causes
/// segfaults and garbled output.
///
/// By spawning each analysis in a separate process, we get true isolation:
/// each process has its own copy of Essentia's globals.
///
/// NOTE: We use temp files instead of serializing samples over IPC.
/// Serializing 14M+ f32 samples (56MB+) through procspawn's bincode/IPC
/// causes failures due to buffer limits and memory pressure.
///
/// See: <https://github.com/MTG/essentia/issues/87>
/// # Arguments
/// * `samples` - Full mix audio samples (for key/LUFS/features)
/// * `bpm_samples` - Optional separate audio for BPM analysis (drums-only when BpmSource::Drums)
/// * `bpm_config` - BPM detection configuration
fn analyze_in_subprocess(samples: Vec<f32>, bpm_samples: Option<Vec<f32>>, bpm_config: BpmConfig) -> Result<AnalysisResult> {
    use std::io::{Read, Write};

    // Generate unique temp file paths
    let uid = std::process::id() ^ (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u32);
    let temp_path = std::env::temp_dir().join(format!("mesh_audio_{}.bin", uid));
    let bpm_temp_path = std::env::temp_dir().join(format!("mesh_audio_{}_bpm.bin", uid));

    // RAII guard ensures cleanup on any exit path (early return, panic, or normal)
    let _temp_guard = TempFileGuard::new(temp_path.clone());
    let _bpm_temp_guard = TempFileGuard::new(bpm_temp_path.clone());

    // Helper to write f32 samples to a temp file
    let write_samples = |path: &std::path::Path, data: &[f32]| -> Result<()> {
        let mut file = std::fs::File::create(path)
            .with_context(|| format!("Failed to create temp file: {:?}", path))?;
        let bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                data.as_ptr() as *const u8,
                data.len() * std::mem::size_of::<f32>(),
            )
        };
        file.write_all(bytes)
            .with_context(|| "Failed to write samples to temp file")?;
        Ok(())
    };

    // Write main samples
    write_samples(&temp_path, &samples)?;
    let sample_count = samples.len();

    // Write BPM samples if separate
    let bpm_sample_count = bpm_samples.as_ref().map(|s| s.len());
    if let Some(ref bpm) = bpm_samples {
        write_samples(&bpm_temp_path, bpm)?;
    }

    drop(samples); // Free memory before spawning subprocess
    drop(bpm_samples);

    // Spawn subprocess with temp file paths
    let temp_path_str = temp_path.to_string_lossy().to_string();
    let bpm_temp_path_str = bpm_temp_path.to_string_lossy().to_string();
    let handle = procspawn::spawn(
        (temp_path_str.clone(), sample_count, bpm_temp_path_str.clone(), bpm_sample_count, bpm_config),
        |(path, count, bpm_path, bpm_count, config)| {
            // Helper to read f32 samples from a temp file
            let read_samples = |path: &str, count: usize| -> std::result::Result<Vec<f32>, String> {
                let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
                let mut bytes = vec![0u8; count * std::mem::size_of::<f32>()];
                file.read_exact(&mut bytes).map_err(|e| e.to_string())?;
                Ok(bytes
                    .chunks_exact(4)
                    .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
                    .collect())
            };

            let samples = read_samples(&path, count)?;
            let bpm_samples = match bpm_count {
                Some(c) => Some(read_samples(&bpm_path, c)?),
                None => None,
            };

            // Run analysis in isolated process
            analyze_audio(&samples, bpm_samples.as_deref(), &config).map_err(|e| e.to_string())
        },
    );

    // Wait for result - temp file cleanup is handled by guards on drop
    handle
        .join()
        .map_err(|e| anyhow::anyhow!("Analysis subprocess failed: {:?}", e))?
        .map_err(|e| anyhow::anyhow!("Analysis error: {}", e))
}

/// Stem types supported by the import system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StemType {
    Vocals,
    Drums,
    Bass,
    Other,
}

impl StemType {
    /// Parse stem type from filename suffix (case-insensitive)
    pub fn from_suffix(suffix: &str) -> Option<Self> {
        match suffix.to_lowercase().as_str() {
            "vocals" => Some(StemType::Vocals),
            "drums" => Some(StemType::Drums),
            "bass" => Some(StemType::Bass),
            "other" | "instrumental" => Some(StemType::Other),
            _ => None,
        }
    }
}

/// A group of stems forming a complete track
#[derive(Debug, Clone)]
pub struct StemGroup {
    /// Base name of the track (e.g., "Artist - Track")
    pub base_name: String,
    /// Original source file for embedded tag reading (None for pre-separated stems)
    pub source_path: Option<PathBuf>,
    /// Path to vocals stem
    pub vocals: Option<PathBuf>,
    /// Path to drums stem
    pub drums: Option<PathBuf>,
    /// Path to bass stem
    pub bass: Option<PathBuf>,
    /// Path to other/instrumental stem
    pub other: Option<PathBuf>,
}

impl StemGroup {
    /// Create a new empty stem group
    pub fn new(base_name: String) -> Self {
        Self {
            base_name,
            source_path: None,
            vocals: None,
            drums: None,
            bass: None,
            other: None,
        }
    }

    /// Check if all 4 stems are present
    pub fn is_complete(&self) -> bool {
        self.vocals.is_some()
            && self.drums.is_some()
            && self.bass.is_some()
            && self.other.is_some()
    }

    /// Get count of loaded stems (0-4)
    pub fn stem_count(&self) -> usize {
        [
            self.vocals.is_some(),
            self.drums.is_some(),
            self.bass.is_some(),
            self.other.is_some(),
        ]
        .iter()
        .filter(|&&b| b)
        .count()
    }

    /// Set a stem path by type
    pub fn set_stem(&mut self, stem_type: StemType, path: PathBuf) {
        match stem_type {
            StemType::Vocals => self.vocals = Some(path),
            StemType::Drums => self.drums = Some(path),
            StemType::Bass => self.bass = Some(path),
            StemType::Other => self.other = Some(path),
        }
    }

    /// Get all source stem paths (for deletion after import)
    pub fn all_paths(&self) -> Vec<&Path> {
        [&self.vocals, &self.drums, &self.bass, &self.other]
            .iter()
            .filter_map(|opt| opt.as_deref())
            .collect()
    }
}

/// Result from processing a single track
#[derive(Debug, Clone)]
pub struct TrackImportResult {
    /// Base name of the track
    pub base_name: String,
    /// Whether the import succeeded
    pub success: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Output path in collection (if successful)
    pub output_path: Option<PathBuf>,
}

/// Progress updates sent from import thread to UI
#[derive(Debug, Clone)]
pub enum ImportProgress {
    /// Import started, groups detected
    Started {
        total: usize,
    },
    /// Starting to process a track
    TrackStarted {
        base_name: String,
        index: usize,
        total: usize,
    },
    /// Separating a mixed audio file into stems
    Separating {
        base_name: String,
        /// "separating", or "downloading the model" before the first track
        step: &'static str,
        /// Whole percent. Sent only when it changes.
        percent: u8,
    },
    /// Finished processing a track
    TrackCompleted(TrackImportResult),
    /// All imports complete
    AllComplete {
        results: Vec<TrackImportResult>,
    },
}

/// Configuration for batch import
#[derive(Clone)]
pub struct ImportConfig {
    /// Folder to scan for stems
    pub import_folder: PathBuf,
    /// Collection folder to export to
    pub collection_path: PathBuf,
    /// Shared database service for thread-safe track insertion
    pub db_service: Arc<DatabaseService>,
    /// BPM detection configuration
    pub bpm_config: BpmConfig,
    /// Loudness normalization configuration
    pub loudness_config: LoudnessConfig,
    /// Stem separation configuration (for mixed audio files)
    pub separation_config: Option<SeparationConfig>,
}

/// A mixed audio file to be separated into stems
#[derive(Debug, Clone)]
pub struct MixedAudioFile {
    /// Path to the audio file
    pub path: PathBuf,
    /// Base name extracted from filename (without extension)
    pub base_name: String,
}

/// Scan import folder for mixed audio files (MP3, FLAC, WAV without stem suffix)
///
/// These files will be separated into stems before import.
pub fn scan_mixed_audio_files(import_folder: &Path) -> Result<Vec<MixedAudioFile>> {
    log::info!("scan_mixed_audio_files: Scanning {:?}", import_folder);

    if !import_folder.exists() {
        fs::create_dir_all(import_folder)
            .with_context(|| format!("Failed to create import folder: {:?}", import_folder))?;
        return Ok(Vec::new());
    }

    let mut files = Vec::new();
    let supported_extensions = ["mp3", "flac", "wav", "ogg", "m4a", "aac"];

    let entries = fs::read_dir(import_folder)
        .with_context(|| format!("Failed to read import folder: {:?}", import_folder))?;

    for entry in entries.flatten() {
        let path = entry.path();

        // Skip directories
        if path.is_dir() {
            continue;
        }

        // Check extension
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase());

        if !ext.as_ref().map_or(false, |e| supported_extensions.contains(&e.as_str())) {
            continue;
        }

        // Get filename
        let filename = match path.file_stem().and_then(|n| n.to_str()) {
            Some(name) => name,
            None => continue,
        };

        // Skip files that look like stems (have _(Vocals), _(Drums), etc.)
        if filename.contains("_(") && filename.contains(")") {
            // Check if it's a stem file pattern
            let lower = filename.to_lowercase();
            if lower.contains("_(vocals)")
                || lower.contains("_(drums)")
                || lower.contains("_(bass)")
                || lower.contains("_(other)")
                || lower.contains("_(instrumental)")
            {
                continue;
            }
        }

        files.push(MixedAudioFile {
            path: path.clone(),
            base_name: filename.to_string(),
        });
    }

    files.sort_by(|a, b| a.base_name.cmp(&b.base_name));

    log::info!(
        "scan_mixed_audio_files: Found {} mixed audio files",
        files.len()
    );

    Ok(files)
}

/// Parse a stem filename to extract base name and stem type
///
/// Supported patterns:
/// - `BaseName_(Vocals).wav` → Some(("BaseName", Vocals))
/// - `BaseName_(Drums).wav` → Some(("BaseName", Drums))
/// - `BaseName_(Bass).wav` → Some(("BaseName", Bass))
/// - `BaseName_(Other).wav` → Some(("BaseName", Other))
/// - `BaseName_(Instrumental).wav` → Some(("BaseName", Other))
///
/// Returns None if the filename doesn't match the expected pattern.
pub fn parse_stem_filename(filename: &str) -> Option<(String, StemType)> {
    // Remove .wav extension (case-insensitive)
    let name = filename.strip_suffix(".wav").or_else(|| filename.strip_suffix(".WAV"))?;

    // Find the stem type suffix: _(Type)
    let suffix_start = name.rfind("_(")?;
    let suffix_end = name.rfind(')')?;

    if suffix_end <= suffix_start + 2 {
        return None;
    }

    // Extract parts
    let base_name = &name[..suffix_start];
    let stem_suffix = &name[suffix_start + 2..suffix_end];

    // Parse stem type
    let stem_type = StemType::from_suffix(stem_suffix)?;

    Some((base_name.to_string(), stem_type))
}

/// Scan import folder and group stems by track name
///
/// Returns a list of stem groups, each containing 0-4 stems.
/// Only complete groups (all 4 stems) can be imported.
pub fn scan_and_group_stems(import_folder: &Path) -> Result<Vec<StemGroup>> {
    log::info!("scan_and_group_stems: Scanning {:?}", import_folder);

    // Ensure directory exists
    if !import_folder.exists() {
        fs::create_dir_all(import_folder)
            .with_context(|| format!("Failed to create import folder: {:?}", import_folder))?;
        return Ok(Vec::new());
    }

    // Build a map of base_name -> StemGroup
    let mut groups: HashMap<String, StemGroup> = HashMap::new();

    let entries = fs::read_dir(import_folder)
        .with_context(|| format!("Failed to read import folder: {:?}", import_folder))?;

    for entry in entries.flatten() {
        let path = entry.path();

        // Skip non-WAV files
        if !path
            .extension()
            .map_or(false, |ext| ext.eq_ignore_ascii_case("wav"))
        {
            continue;
        }

        // Get filename
        let filename = match path.file_name().and_then(|n| n.to_str()) {
            Some(name) => name,
            None => continue,
        };

        // Parse the filename
        if let Some((base_name, stem_type)) = parse_stem_filename(filename) {
            log::debug!(
                "scan_and_group_stems: Found {:?} stem for '{}'",
                stem_type,
                base_name
            );

            // Get or create group
            let group = groups
                .entry(base_name.clone())
                .or_insert_with(|| StemGroup::new(base_name));

            // Add this stem
            group.set_stem(stem_type, path);
        } else {
            log::warn!(
                "scan_and_group_stems: Couldn't parse filename: {}",
                filename
            );
        }
    }

    // Convert to sorted vec
    let mut result: Vec<StemGroup> = groups.into_values().collect();
    result.sort_by(|a, b| a.base_name.cmp(&b.base_name));

    log::info!(
        "scan_and_group_stems: Found {} track groups ({} complete)",
        result.len(),
        result.iter().filter(|g| g.is_complete()).count()
    );

    Ok(result)
}

/// Compute per-stem RMS energy densities as fractions of total RMS.
///
/// Returns `(vocal, drums, bass, other)` where each value is in [0, 1] and
/// the four values sum to 1.0. Captures the stem energy balance of a track
/// for complement scoring in suggestions.
pub fn compute_stem_energy_ratios(
    buffers: &mesh_core::audio_file::StemBuffers,
) -> (f32, f32, f32, f32) {
    fn rms(buf: &mesh_core::types::StereoBuffer) -> f32 {
        let s = buf.as_slice();
        if s.is_empty() {
            return 0.0;
        }
        let sum: f32 = s.iter().map(|s| s.left * s.left + s.right * s.right).sum();
        (sum / (2.0 * s.len() as f32)).sqrt()
    }
    let v = rms(&buffers.vocals);
    let d = rms(&buffers.drums);
    let b = rms(&buffers.bass);
    let o = rms(&buffers.other);
    let total = v + d + b + o;
    if total < 1e-9 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    (v / total, d / total, b / total, o / total)
}

/// Process a single track group: load the stem files, then run the shared
/// import stage
///
/// This is run by worker threads. When `ml_model_dir` is provided, also runs
/// ML analysis (genre, embedding, auto-tagging) using a per-worker analyzer
/// built lazily by `ml_analysis::with_thread_local_analyzer` — no shared
/// Mutex, so all rayon workers run MAEST in parallel.
fn process_single_track(
    group: &StemGroup,
    config: &ImportConfig,
    ml_model_dir: Option<&Path>,
    known_artists: &std::collections::HashSet<String>,
) -> TrackImportResult {
    let base_name = group.base_name.clone();
    log::info!("process_single_track: Processing '{}'", base_name);

    // Verify group is complete
    if !group.is_complete() {
        return failed(
            &base_name,
            format!("Incomplete stem group: only {}/4 stems found", group.stem_count()),
        );
    }

    // Check if this track already exists in the collection (skip duplicates)
    if track_exists(config, &base_name) {
        log::info!(
            "process_single_track: '{}' already exists in collection, skipping duplicate import",
            base_name
        );
        return failed(&base_name, "Track already exists in collection".to_string());
    }

    // Set up the importer
    let mut importer = StemImporter::new();
    importer.set_vocals(group.vocals.as_ref().unwrap());
    importer.set_drums(group.drums.as_ref().unwrap());
    importer.set_bass(group.bass.as_ref().unwrap());
    importer.set_other(group.other.as_ref().unwrap());

    // Load the four files (checks equal rate and length)
    let imported = match importer.import() {
        Ok(b) => b,
        Err(e) => return failed(&base_name, format!("Failed to load stems: {}", e)),
    };

    import_stems(
        &base_name,
        group.source_path.as_deref(),
        imported.buffers,
        imported.source_sample_rate,
        config,
        ml_model_dir,
        known_artists,
    )
}

/// Result for a track that could not be imported
fn failed(base_name: &str, error: String) -> TrackImportResult {
    TrackImportResult {
        base_name: base_name.to_string(),
        success: false,
        error: Some(error),
        output_path: None,
    }
}

/// Whether a track with this name is already in the collection
fn track_exists(config: &ImportConfig, base_name: &str) -> bool {
    config
        .collection_path
        .join("tracks")
        .join(format!("{}.flac", sanitize_filename(base_name)))
        .exists()
}

/// Mono mix of all four stems: each stem's (L + R) / 2, summed at full level
fn mono_mix(buffers: &StemBuffers) -> Vec<f32> {
    (0..buffers.len())
        .map(|i| {
            let mono = |s: StereoSample| (s.left + s.right) * 0.5;
            mono(buffers.vocals[i]) + mono(buffers.drums[i]) + mono(buffers.bass[i]) + mono(buffers.other[i])
        })
        .collect()
}

/// Mono drums stem: (L + R) / 2
fn drums_mono(buffers: &StemBuffers) -> Vec<f32> {
    buffers.drums.as_slice().iter().map(|s| (s.left + s.right) * 0.5).collect()
}

/// Highest absolute sample over all four stems and both channels
fn stems_peak(buffers: &StemBuffers) -> f32 {
    [&buffers.vocals, &buffers.drums, &buffers.bass, &buffers.other]
        .iter()
        .flat_map(|stem| stem.as_slice().iter())
        .fold(0.0f32, |peak, s| peak.max(s.left.abs()).max(s.right.abs()))
}

/// Common gain that brings the loudest sample to full scale. Never above 1:
/// tracks are only turned down, and only when they would clip.
fn headroom_gain(peak: f32) -> f32 {
    if peak > 1.0 {
        1.0 / peak
    } else {
        1.0
    }
}

/// Scale all four stems by the same factor, keeping the balance between them
fn apply_gain(buffers: &mut StemBuffers, gain: f32) {
    for stem in [&mut buffers.vocals, &mut buffers.drums, &mut buffers.bass, &mut buffers.other] {
        for s in stem.as_mut_slice() {
            s.left *= gain;
            s.right *= gain;
        }
    }
}

/// Shared import stage for every track, separated by Mesh or supplied as
/// ready-made stems
///
/// 1. Stems arrive in float at `source_sample_rate`, already checked for rate and length.
/// 2. Convert to SAMPLE_RATE (48 kHz) if needed.
/// 3. One common gain for all stems if the peak is above full scale.
/// 4. Analysis on audio with the same gain (beat/key/loudness at 44.1 kHz).
/// 5. 16-bit FLAC at 48 kHz.
fn import_stems(
    base_name: &str,
    source_path: Option<&Path>,
    buffers: StemBuffers,
    source_sample_rate: u32,
    config: &ImportConfig,
    ml_model_dir: Option<&Path>,
    known_artists: &std::collections::HashSet<String>,
) -> TrackImportResult {
    let base_name = base_name.to_string();

    // Stem energy ratios (unchanged by a common gain)
    let (vocal_density, drums_density, bass_density, other_density) = compute_stem_energy_ratios(&buffers);

    // Analysis audio, built from the stems in memory at the source rate.
    // Key/LUFS always need the full mix. BPM uses drums only when configured.
    let mut mono_samples = mono_mix(&buffers);
    let mut bpm_mono = match config.bpm_config.source {
        BpmSource::Drums => {
            log::info!("import_stems: Using drums-only for BPM analysis");
            Some(drums_mono(&buffers))
        }
        BpmSource::FullMix => None, // Will use mono_samples directly
    };

    // Convert to the stored rate. Converting can create new peaks, so the
    // gain is measured afterwards.
    let mut stored = if source_sample_rate == SAMPLE_RATE {
        buffers
    } else {
        log::info!(
            "import_stems: '{}' converting {} Hz → {} Hz ({} samples)",
            base_name, source_sample_rate, SAMPLE_RATE, buffers.len()
        );
        let converted = buffers.resample(source_sample_rate, SAMPLE_RATE);
        drop(buffers);
        match converted {
            Ok(c) => c,
            Err(e) => return failed(&base_name, format!("Failed to convert sample rate: {}", e)),
        }
    };

    // One common gain for all stems, never per stem and never upwards
    let peak = stems_peak(&stored);
    let gain = headroom_gain(peak);
    if gain < 1.0 {
        apply_gain(&mut stored, gain);
        for s in &mut mono_samples {
            *s *= gain;
        }
        if let Some(bpm) = bpm_mono.as_mut() {
            for s in bpm.iter_mut() {
                *s *= gain;
            }
        }
        log::info!(
            "import_stems: '{}' peak {:.3} ({:+.2} dBFS), all stems turned down by {:.2} dB",
            base_name, peak, 20.0 * peak.log10(), -20.0 * gain.log10()
        );
    } else {
        log::info!("import_stems: '{}' peak {:.3}, no gain applied", base_name, peak);
    }

    // Essentia's algorithms (BPM, key, onset) assume 44100 Hz input. A 44.1 kHz
    // source is used as it is, other rates are converted from the source.
    let (mono_samples, bpm_mono) = if source_sample_rate != 44100 {
        log::info!(
            "import_stems: Resampling mono analysis audio {} Hz → 44100 Hz ({} samples)",
            source_sample_rate,
            mono_samples.len()
        );
        let resampled = match mesh_core::audio_file::resample_mono_audio(&mono_samples, source_sample_rate, 44100) {
            Ok(r) => r,
            Err(e) => return failed(&base_name, format!("Failed to resample for analysis: {}", e)),
        };
        let bpm_resampled = match bpm_mono {
            Some(bpm) => match mesh_core::audio_file::resample_mono_audio(&bpm, source_sample_rate, 44100) {
                Ok(r) => Some(r),
                Err(e) => {
                    log::warn!("import_stems: Failed to resample BPM mono, using full mix: {}", e);
                    None
                }
            },
            None => None,
        };
        (resampled, bpm_resampled)
    } else {
        (mono_samples, bpm_mono)
    };

    // Intensity is the V18.X scalar projected inside ML analysis and stored
    // in `intensity_score`. No DSP-based intensity components extracted here.

    // Analyze audio in isolated subprocess (Essentia for key, LUFS, features, BPM, beat grid)
    let analysis = match analyze_in_subprocess(mono_samples, bpm_mono, config.bpm_config.clone()) {
        Ok(a) => a,
        Err(e) => return failed(&base_name, format!("Analysis failed: {}", e)),
    };

    log::info!(
        "import_stems: '{}' analyzed: BPM={:.1}, Key={}",
        base_name,
        analysis.bpm,
        analysis.key
    );

    // Extract artist/title from embedded tags and filename patterns
    let resolved = crate::metadata::resolve_metadata(source_path, &base_name, known_artists);

    // Duration of the stored audio, the same length the beat grid covers
    let duration_samples = stored.len() as u64;

    // First beat position from analysis — already at SAMPLE_RATE (48 kHz)
    // because generate_beat_grid() outputs positions at SAMPLE_RATE.
    let first_beat = analysis.beat_grid.first().copied().unwrap_or(0);

    // ML mel input, taken before the stored buffers are freed
    let mono_for_mel = if ml_model_dir.is_some() { mono_mix(&stored) } else { Vec::new() };

    // Export to temp file first
    let temp_dir = std::env::temp_dir();
    let sanitized_name = sanitize_filename(&base_name);
    let temp_path = temp_dir.join(format!("{}.flac", sanitized_name));

    // RAII guard ensures temp file cleanup on any exit path (early return, panic, or normal)
    let _temp_guard = TempFileGuard::new(temp_path.clone());

    // Export audio only - all metadata (BPM, key, cues, loops) is stored in the database
    if let Err(e) = export_stem_file(&temp_path, &stored, SAMPLE_RATE) {
        return failed(&base_name, format!("Export failed: {}", e));
    }
    drop(stored);

    // Move to collection
    let tracks_dir = config.collection_path.join("tracks");
    if let Err(e) = fs::create_dir_all(&tracks_dir) {
        return failed(&base_name, format!("Failed to create tracks directory: {}", e));
    }

    let final_path = tracks_dir.join(format!("{}.flac", sanitized_name));

    // Copy from temp to collection (fs::rename might fail across filesystems)
    // Temp file cleanup is handled by _temp_guard on drop
    if let Err(e) = fs::copy(&temp_path, &final_path) {
        return failed(&base_name, format!("Failed to copy to collection: {}", e));
    }

    log::info!("import_stems: '{}' exported to {:?}", base_name, final_path);

    // ── ML Analysis (24 kHz / 128-band mel → MuQ-MuLan 512-d embedding) ──
    let ml_result: Option<MlAnalysisResult> = if let Some(model_dir) = ml_model_dir {
        // Mel input is the stored 48 kHz audio (with headroom gain), the same
        // audio re-analysis reads, so imported and re-analysed tracks match.
        let mel = if mono_for_mel.is_empty() {
            None
        } else {
            match ml_analysis::preprocessing::compute_mel_spectrogram(&mono_for_mel, SAMPLE_RATE as f32) {
                Ok(mel) => {
                    log::info!(
                        "import_stems: '{}' mel spectrogram: {} frames × {} bands",
                        base_name, mel.frames.len(), mel.n_bands
                    );
                    Some(mel)
                }
                Err(e) => {
                    log::warn!("import_stems: '{}' mel spectrogram failed: {}", base_name, e);
                    None
                }
            }
        };

        // Empty result used when we can't run inference for this track —
        // genre stays None (MuQ-MuLan never sets it) and embedding is empty
        // so downstream callers recognize "ML attempted but unavailable"
        // vs "ML disabled".
        let empty = || MlAnalysisResult {
            data: MlAnalysisData {
                top_genre: None,
                genre_scores: Vec::new(),
            },
            embedding: Vec::new(),
            embedding_1024: Vec::new(),
            intensity: None,
        };

        match mel {
            Some(mel) => {
                let inference = ml_analysis::with_thread_local_analyzer(model_dir, |analyzer| {
                    analyzer.analyze(&mel)
                });
                match inference {
                    Ok(Ok(result)) => {
                        log::info!(
                            "import_stems: '{}' ML analysis complete — genre={:?}",
                            base_name, result.data.top_genre,
                        );
                        Some(result)
                    }
                    Ok(Err(e)) => {
                        log::warn!("import_stems: '{}' ML inference failed: {}", base_name, e);
                        Some(empty())
                    }
                    Err(e) => {
                        log::warn!("import_stems: '{}' MuQ-MuLan init failed: {}", base_name, e);
                        Some(empty())
                    }
                }
            }
            None => Some(empty()),
        }
    } else {
        None
    };

    // Insert track into the shared database service using new Track API
    let mut track = Track::new(final_path.clone(), resolved.title.clone());
    track.original_name = base_name.clone();
    track.artist = resolved.artist;
    track.bpm = Some(analysis.bpm);
    track.original_bpm = Some(analysis.original_bpm);
    track.key = Some(analysis.key.clone());
    track.duration_seconds = (duration_samples as f64) / (SAMPLE_RATE as f64);
    track.lufs = analysis.lufs;
    track.integrated_lufs = analysis.integrated_lufs;
    track.first_beat_sample = first_beat as i64;

    match config.db_service.save_track(&track) {
        Ok(track_id) => {
            log::info!(
                "import_stems: '{}' inserted into database (id={})",
                base_name, track_id
            );

            // Store ML analysis results and auto-tag
            if let Some(ref ml) = ml_result {
                if let Err(e) = config.db_service.store_ml_analysis(track_id, &ml.data) {
                    log::warn!(
                        "import_stems: Failed to store ML analysis for '{}': {}",
                        base_name, e
                    );
                } else {
                    log::info!(
                        "import_stems: '{}' ML analysis stored",
                        base_name
                    );
                    // Auto-tag from ML results
                    auto_tag_from_ml(track_id, &ml.data, &config.db_service);
                }

                // Persist MuQ-MuLan 512-d embedding for HNSW similarity search.
                // Hard-fail on dim mismatch: store_ml_embedding requires exactly
                // MUQ_MULAN_EMBEDDING_DIM, anything else means inference returned
                // a malformed vector (the ONNX is contractually 512-d).
                if ml.embedding.len() == ml_analysis::MUQ_MULAN_EMBEDDING_DIM {
                    if let Err(e) = config.db_service.store_ml_embedding(track_id, &ml.embedding) {
                        log::warn!("import_stems: Failed to store ML embedding for '{}': {}", base_name, e);
                    }
                } else if !ml.embedding.is_empty() {
                    log::error!(
                        "import_stems: '{}' MuQ-MuLan returned wrong embedding dim {} (expected {}); skipping store",
                        base_name, ml.embedding.len(), ml_analysis::MUQ_MULAN_EMBEDDING_DIM,
                    );
                }

                // Round-7.7: persist MuQ-MuLan 1024-d Conformer hidden for the
                // V18.X+ intensity probe. Empty on legacy single-output ONNX
                // (pre-round-7.7 models still work via the 512-d store above).
                if ml.embedding_1024.len() == ml_analysis::MUQ_MULAN_HIDDEN_DIM {
                    if let Err(e) = config.db_service.store_ml_intensity_embedding(track_id, &ml.embedding_1024) {
                        log::warn!("import_stems: Failed to store ML intensity embedding for '{}': {}", base_name, e);
                    }
                } else if !ml.embedding_1024.is_empty() {
                    log::error!(
                        "import_stems: '{}' MuQ-MuLan intensity head returned wrong dim {} (expected {}); skipping store",
                        base_name, ml.embedding_1024.len(), ml_analysis::MUQ_MULAN_HIDDEN_DIM,
                    );
                }

                // V18.X intensity scalar: projected inside `analyze()` from the
                // final 1024-d hidden through the analysis axis. None on legacy
                // ONNX — track then scores as intensity-neutral until re-analysed.
                if let Some((score, ref axis_version)) = ml.intensity {
                    if let Err(e) = config.db_service.store_intensity_score(track_id, score, axis_version) {
                        log::warn!("import_stems: Failed to store intensity score for '{}': {}", base_name, e);
                    }
                }

                // Persist stem energy densities for complement scoring in suggestions
                if let Err(e) = config.db_service.store_stem_energy(track_id, vocal_density, drums_density, bass_density, other_density) {
                    log::warn!("import_stems: Failed to store stem energy for '{}': {}", base_name, e);
                }
            }
        }
        Err(e) => {
            log::warn!(
                "import_stems: Failed to insert '{}' into database: {}",
                base_name, e
            );
        }
    }

    TrackImportResult {
        base_name,
        success: true,
        error: None,
        output_path: Some(final_path),
    }
}

/// ML-generated tag colors (used for clearing before re-tagging)
pub const ML_TAG_COLORS: &[&str] = &[
    "#2563eb", // genre super (dark blue)
    "#60a5fa", // genre sub (light blue)
    "#3b82f6", // genre plain (blue)
    "#8b5cf6", // Jamendo mood (purple)
    "#b8bb26", // vocal (gruvbox green — matches vocal stem color)
    "#2d8a4e", // vocal legacy (green — kept for clearing old tags)
    "#ec4899", // binary mood (pink)
    "#0d9488", // audio characteristics (teal)
];

/// Remove all ML-generated tags from a track before re-tagging.
///
/// Identifies ML tags by their color codes (genre, mood, vocal/instrumental).
pub fn clear_ml_tags(track_id: i64, db: &DatabaseService) {
    match db.get_tags(track_id) {
        Ok(tags) => {
            for (label, color) in tags {
                if let Some(ref c) = color {
                    if ML_TAG_COLORS.contains(&c.as_str()) {
                        let _ = db.remove_tag(track_id, &label);
                    }
                }
            }
        }
        Err(e) => {
            log::warn!("clear_ml_tags: Failed to get tags for track {}: {}", track_id, e);
        }
    }
}

/// Auto-generate tags from ML analysis results
///
/// Creates colored tags for the top Discogs styles emitted by MAEST. The
/// previous mood / vocal / characteristic tag blocks were tied to the
/// EffNet classification heads and have been removed alongside them; they
/// will return once MAEST-trained heads are available.
pub fn auto_tag_from_ml(track_id: i64, ml: &MlAnalysisData, db: &DatabaseService) {
    // Genre tags — split Discogs "SuperGenre---SubGenre" into separate tags
    // Super-genres (dark blue), sub-genres (blue) — deduplicate super-genres
    let mut seen_super = std::collections::HashSet::new();
    for (label, score) in ml.genre_scores.iter().take(3) {
        if *score < 0.15 {
            continue;
        }
        if let Some((super_genre, sub_genre)) = label.split_once("---") {
            // Add super-genre once (darker blue)
            if seen_super.insert(super_genre.to_string()) {
                if let Err(e) = db.add_tag(track_id, super_genre, Some("#2563eb")) {
                    log::warn!("auto_tag_from_ml: Failed to add genre tag '{}': {}", super_genre, e);
                }
            }
            // Consolidate DnB-family sub-genres into a single "DnB" tag,
            // and skip "Instrumental" (redundant with future ML voice detection)
            let sub_tag = match sub_genre {
                "Drum n Bass" | "Breakcore" | "Jungle" => "DnB",
                "Instrumental" => continue,
                other => other,
            };
            // Add sub-genre (lighter blue)
            if let Err(e) = db.add_tag(track_id, sub_tag, Some("#60a5fa")) {
                log::warn!("auto_tag_from_ml: Failed to add genre tag '{}': {}", sub_tag, e);
            }
        } else {
            // No separator — use as-is
            if let Err(e) = db.add_tag(track_id, label, Some("#3b82f6")) {
                log::warn!("auto_tag_from_ml: Failed to add genre tag '{}': {}", label, e);
            }
        }
    }
}

/// Process a mixed audio file: separate into stems, then import
///
/// The separated stems go straight into the shared import stage in memory,
/// in float at the splitter's rate.
///
/// Returns the stems and their rate, or the result for a track that stops here.
fn separate_mixed_track(
    file: &MixedAudioFile,
    service: &mut SeparationService,
    cancel_flag: &AtomicBool,
    config: &ImportConfig,
    progress_tx: &Sender<ImportProgress>,
) -> Result<(StemBuffers, u32), TrackImportResult> {
    let base_name = file.base_name.clone();
    log::info!("separate_mixed_track: Separating '{}'", base_name);

    // Check if this track already exists in the collection (skip duplicates)
    if track_exists(config, &base_name) {
        log::info!(
            "separate_mixed_track: '{}' already exists in collection, skipping duplicate import",
            base_name
        );
        return Err(failed(&base_name, "Track already exists in collection".to_string()));
    }

    // Tell the UI about every new percent. A download reports thousands of times.
    let progress_cb = {
        use crate::separation::SeparationStage;
        let (base_name, progress_tx) = (base_name.clone(), progress_tx.clone());
        let last = std::sync::Mutex::new(None);
        std::sync::Arc::new(move |progress: crate::separation::SeparationProgress| {
            let step = match progress.stage {
                SeparationStage::DownloadingModel => "downloading the model",
                SeparationStage::LoadingModel => "loading",
                SeparationStage::Separating | SeparationStage::Complete => "separating",
            };
            let now = Some((step, (progress.progress * 100.0) as u8));
            let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
            if *last != now {
                *last = now;
                let (step, percent) = now.unwrap_or_default();
                let _ = progress_tx.send(ImportProgress::Separating { base_name: base_name.clone(), step, percent });
            }
        })
    };

    // Run separation
    let stems = match service.separate(&file.path, Some(progress_cb), Some(cancel_flag)) {
        Ok(s) => s,
        Err(e) => return Err(failed(&base_name, format!("Separation failed: {}", e))),
    };

    log::info!(
        "separate_mixed_track: '{}' separated, {} samples per stem @ {} Hz",
        base_name,
        stems.samples_per_channel(),
        stems.sample_rate
    );

    Ok((stem_data_to_buffers(&stems), stems.sample_rate))
}

/// Interleaved stereo stems from a splitter → StemBuffers
fn stem_data_to_buffers(stems: &StemData) -> StemBuffers {
    let len = stems.samples_per_channel();
    let mut buffers = StemBuffers::with_length(len);
    let copy = |src: &[f32], dst: &mut mesh_core::types::StereoBuffer| {
        for (frame, out) in src.chunks_exact(2).zip(dst.as_mut_slice().iter_mut()) {
            *out = StereoSample::new(frame[0], frame[1]);
        }
    };
    copy(&stems.vocals, &mut buffers.vocals);
    copy(&stems.drums, &mut buffers.drums);
    copy(&stems.bass, &mut buffers.bass);
    copy(&stems.other, &mut buffers.other);
    buffers
}

/// Run the batch import process
///
/// This is meant to be called from a delegation thread.
/// It uses rayon's thread pool for parallel processing.
///
/// # Arguments
///
/// * `groups` - Stem groups to import (only complete groups will be processed)
/// * `config` - Import configuration
/// * `progress_tx` - Channel to send progress updates
/// * `cancel_flag` - Atomic flag to signal cancellation
pub fn run_batch_import(
    groups: Vec<StemGroup>,
    config: ImportConfig,
    progress_tx: Sender<ImportProgress>,
    cancel_flag: Arc<AtomicBool>,
) {
    let start_time = Instant::now();

    // Filter to complete groups only
    let complete_groups: Vec<_> = groups.into_iter().filter(|g| g.is_complete()).collect();
    let total = complete_groups.len();

    log::info!(
        "run_batch_import: Starting import of {} tracks",
        total
    );

    // Send start notification
    let _ = progress_tx.send(ImportProgress::Started { total });

    // Check for early cancellation
    if cancel_flag.load(Ordering::Relaxed) {
        log::info!("run_batch_import: Cancelled before processing");
        let _ = progress_tx.send(ImportProgress::AllComplete {
            results: Vec::new(),
        });
        return;
    }

    // Resolve the MAEST model directory once (downloads on demand). Each
    // worker builds its own per-thread analyzer via
    // `ml_analysis::with_thread_local_analyzer` so MAEST inference runs
    // unserialized across the rayon pool.
    let ml_model_dir: Option<PathBuf> = ml_analysis::ensure_ml_model_dir(|_, _, _| {});

    // Load known artists once for filename disambiguation across all tracks
    let known_artists = crate::metadata::get_known_artists(&config.db_service);

    // Configure rayon thread pool sized to runtime parallelism
    let num_workers = crate::analysis_workers();
    log::info!("run_batch_import: Using {} parallel workers", num_workers);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(num_workers)
        .build()
        .expect("Failed to create thread pool");

    // Process groups in parallel, collecting results
    let results: Vec<TrackImportResult> = pool.install(|| {
        complete_groups
            .par_iter()
            .enumerate()
            .map(|(index, group)| {
                // Check for cancellation
                if cancel_flag.load(Ordering::Relaxed) {
                    return TrackImportResult {
                        base_name: group.base_name.clone(),
                        success: false,
                        error: Some("Cancelled".to_string()),
                        output_path: None,
                    };
                }

                // Send track started notification
                let _ = progress_tx.send(ImportProgress::TrackStarted {
                    base_name: group.base_name.clone(),
                    index,
                    total,
                });

                // Process the track
                let result = process_single_track(group, &config, ml_model_dir.as_deref(), &known_artists);

                // Delete source files on success
                if result.success {
                    for path in group.all_paths() {
                        if let Err(e) = fs::remove_file(path) {
                            log::warn!(
                                "run_batch_import: Failed to delete source file {:?}: {}",
                                path,
                                e
                            );
                        } else {
                            log::debug!("run_batch_import: Deleted source file {:?}", path);
                        }
                    }
                }

                // Send track completed notification
                let _ = progress_tx.send(ImportProgress::TrackCompleted(result.clone()));

                result
            })
            .collect()
    });

    let duration = start_time.elapsed();
    let success_count = results.iter().filter(|r| r.success).count();
    let fail_count = results.len() - success_count;

    log::info!(
        "run_batch_import: Complete in {:.1}s - {} succeeded, {} failed",
        duration.as_secs_f64(),
        success_count,
        fail_count
    );

    // Send completion notification
    let _ = progress_tx.send(ImportProgress::AllComplete { results });
}

/// Run batch import for mixed audio files (with automatic stem separation)
///
/// Similar to `run_batch_import`, but processes mixed audio files by:
/// 1. Separating each file into stems using the configured backend
/// 2. Importing the separated stems using the standard pipeline
///
/// Requires `config.separation_config` to be set.
///
/// # Arguments
///
/// * `files` - Mixed audio files to import
/// * `config` - Import configuration (must include separation_config)
/// * `progress_tx` - Channel to send progress updates
/// * `cancel_flag` - Atomic flag to signal cancellation
pub fn run_batch_import_mixed(
    files: Vec<MixedAudioFile>,
    config: ImportConfig,
    progress_tx: Sender<ImportProgress>,
    cancel_flag: Arc<AtomicBool>,
) {
    let start_time = Instant::now();
    let total = files.len();

    log::info!(
        "run_batch_import_mixed: Starting import of {} mixed audio files",
        total
    );

    // Send start notification
    let _ = progress_tx.send(ImportProgress::Started { total });

    // Check for early cancellation
    if cancel_flag.load(Ordering::Relaxed) {
        log::info!("run_batch_import_mixed: Cancelled before processing");
        let _ = progress_tx.send(ImportProgress::AllComplete {
            results: Vec::new(),
        });
        return;
    }

    // Verify separation config is present
    if config.separation_config.is_none() {
        log::error!("run_batch_import_mixed: No separation config provided");
        let results: Vec<TrackImportResult> = files
            .iter()
            .map(|f| TrackImportResult {
                base_name: f.base_name.clone(),
                success: false,
                error: Some("Separation not configured".to_string()),
                output_path: None,
            })
            .collect();
        let _ = progress_tx.send(ImportProgress::AllComplete { results });
        return;
    }

    // Resolve MAEST model dir once; per-worker analyzers built lazily via
    // `ml_analysis::with_thread_local_analyzer` (no shared Mutex).
    let ml_model_dir: Option<PathBuf> = ml_analysis::ensure_ml_model_dir(|_, _, _| {});

    // Load known artists once for filename disambiguation across all tracks
    let known_artists = crate::metadata::get_known_artists(&config.db_service);

    // One separation service for the whole batch, so model sessions stay open
    let mut service = match SeparationService::with_config(config.separation_config.clone().unwrap_or_default()) {
        Ok(s) => s,
        Err(e) => {
            log::error!("run_batch_import_mixed: Failed to create separation service: {}", e);
            let results: Vec<TrackImportResult> = files
                .iter()
                .map(|f| failed(&f.base_name, format!("Failed to create separation service: {}", e)))
                .collect();
            let _ = progress_tx.send(ImportProgress::AllComplete { results });
            return;
        }
    };

    // One track after the other is separated in this thread, as a single one
    // already uses the whole graphics card. The rest of its import runs in other
    // threads, so the card goes on with the next track meanwhile. There are as
    // many of them as fit into the memory. If all are busy, separation waits.
    let workers = crate::analysis_workers();
    log::info!("run_batch_import_mixed: Up to {} tracks are analysed while the next one is separated", workers);
    let results = std::sync::Mutex::new(Vec::with_capacity(total));
    let finish = |index: usize, result: TrackImportResult| {
        let _ = progress_tx.send(ImportProgress::TrackCompleted(result.clone()));
        results.lock().unwrap_or_else(|e| e.into_inner()).push((index, result));
    };
    let (hand_over, separated) = std::sync::mpsc::sync_channel::<(usize, &MixedAudioFile, StemBuffers, u32)>(0);
    let separated = std::sync::Mutex::new(separated);

    std::thread::scope(|scope| {
        for _ in 0..workers.min(total) {
            scope.spawn(|| loop {
                // The lock is only held while waiting for a track
                let next = separated.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok((index, file, buffers, sample_rate)) = next else { break };
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    import_stems(
                        &file.base_name,
                        Some(&file.path),
                        buffers,
                        sample_rate,
                        &config,
                        ml_model_dir.as_deref(),
                        &known_artists,
                    )
                }))
                .unwrap_or_else(|_| failed(&file.base_name, "Import crashed, see the log".to_string()));

                // Delete source file on success
                if result.success {
                    match fs::remove_file(&file.path) {
                        Ok(()) => log::debug!("run_batch_import_mixed: Deleted source file {:?}", file.path),
                        Err(e) => log::warn!(
                            "run_batch_import_mixed: Failed to delete source file {:?}: {}",
                            file.path, e
                        ),
                    }
                }
                finish(index, result);
            });
        }

        // A track that is still being analysed is not in the collection yet
        let mut handed_over = std::collections::HashSet::new();
        for (index, file) in files.iter().enumerate() {
            if cancel_flag.load(Ordering::Relaxed) {
                finish(index, failed(&file.base_name, "Cancelled".to_string()));
                break;
            }
            let _ = progress_tx.send(ImportProgress::TrackStarted {
                base_name: file.base_name.clone(),
                index,
                total,
            });
            if handed_over.contains(&file.base_name) {
                finish(index, failed(&file.base_name, "Track already exists in collection".to_string()));
                continue;
            }
            match separate_mixed_track(file, &mut service, &cancel_flag, &config, &progress_tx) {
                Ok((buffers, sample_rate)) => {
                    handed_over.insert(file.base_name.clone());
                    if hand_over.send((index, file, buffers, sample_rate)).is_err() {
                        break;
                    }
                }
                Err(result) => finish(index, result),
            }
        }
        // The model is not needed any more, its memory can go
        drop(service);
        // Lets the workers end once they have finished
        drop(hand_over);
    });

    let mut results = results.into_inner().unwrap_or_else(|e| e.into_inner());
    results.sort_by_key(|(index, _)| *index);
    let results: Vec<TrackImportResult> = results.into_iter().map(|(_, result)| result).collect();

    let duration = start_time.elapsed();
    let success_count = results.iter().filter(|r| r.success).count();
    let fail_count = results.len() - success_count;

    log::info!(
        "run_batch_import_mixed: Complete in {:.1}s - {} succeeded, {} failed",
        duration.as_secs_f64(),
        success_count,
        fail_count
    );

    // Send completion notification
    let _ = progress_tx.send(ImportProgress::AllComplete { results });
}

/// Sanitize a filename by removing invalid characters
fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c => c,
        })
        .collect()
}

/// Get the default import folder path
/// Uses dirs::home_dir() for cross-platform compatibility (Windows, macOS, Linux)
pub fn default_import_folder() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Music")
        .join("mesh-collection")
        .join("import")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_stem_filename_vocals() {
        let result = parse_stem_filename("Artist - Track_(Vocals).wav");
        assert_eq!(result, Some(("Artist - Track".to_string(), StemType::Vocals)));
    }

    #[test]
    fn test_parse_stem_filename_drums() {
        let result = parse_stem_filename("1_01 Black Sun Empire - Feed the Machine_(Drums).wav");
        assert_eq!(
            result,
            Some((
                "1_01 Black Sun Empire - Feed the Machine".to_string(),
                StemType::Drums
            ))
        );
    }

    #[test]
    fn test_parse_stem_filename_bass() {
        let result = parse_stem_filename("Test_(Bass).wav");
        assert_eq!(result, Some(("Test".to_string(), StemType::Bass)));
    }

    #[test]
    fn test_parse_stem_filename_other() {
        let result = parse_stem_filename("Test_(Other).wav");
        assert_eq!(result, Some(("Test".to_string(), StemType::Other)));
    }

    #[test]
    fn test_parse_stem_filename_instrumental() {
        let result = parse_stem_filename("Test_(Instrumental).wav");
        assert_eq!(result, Some(("Test".to_string(), StemType::Other)));
    }

    #[test]
    fn test_parse_stem_filename_case_insensitive() {
        let result = parse_stem_filename("Test_(VOCALS).wav");
        assert_eq!(result, Some(("Test".to_string(), StemType::Vocals)));

        let result = parse_stem_filename("Test_(vocals).WAV");
        assert_eq!(result, Some(("Test".to_string(), StemType::Vocals)));
    }

    #[test]
    fn test_parse_stem_filename_invalid() {
        assert_eq!(parse_stem_filename("Test.wav"), None);
        assert_eq!(parse_stem_filename("Test_(Unknown).wav"), None);
        assert_eq!(parse_stem_filename("Test_Vocals.wav"), None);
        assert_eq!(parse_stem_filename("Test.mp3"), None);
    }

    fn stems_with(drums: f32, others: f32) -> StemBuffers {
        let mut b = StemBuffers::with_length(4);
        for i in 0..4 {
            b.drums.as_mut_slice()[i] = StereoSample::new(drums, -drums * 0.5);
            b.bass.as_mut_slice()[i] = StereoSample::new(others, others);
            b.vocals.as_mut_slice()[i] = StereoSample::new(others * 0.5, 0.0);
            b.other.as_mut_slice()[i] = StereoSample::new(0.0, -others);
        }
        b
    }

    #[test]
    fn drums_over_full_scale_turn_all_stems_down() {
        // Drums peak at +2 dB
        let over = 10f32.powf(2.0 / 20.0);
        let mut b = stems_with(over, 0.5);
        let gain = headroom_gain(stems_peak(&b));
        assert!((20.0 * gain.log10() + 2.0).abs() < 1e-4, "gain {} dB", 20.0 * gain.log10());

        apply_gain(&mut b, gain);
        assert!((stems_peak(&b) - 1.0).abs() < 1e-6);
        // Balance between stems unchanged
        let ratio = b.bass[0].left / b.drums[0].left;
        assert!((ratio - 0.5 / over).abs() < 1e-6);
        assert!((b.other[0].right + 0.5 * gain).abs() < 1e-6);
    }

    #[test]
    fn no_gain_when_below_full_scale() {
        let b = stems_with(0.99, 0.5);
        assert_eq!(headroom_gain(stems_peak(&b)), 1.0);
        assert_eq!(headroom_gain(1.0), 1.0);
    }

    #[test]
    fn negative_peaks_count() {
        let mut b = stems_with(0.1, 0.1);
        b.other.as_mut_slice()[2] = StereoSample::new(0.0, -1.5);
        assert!((stems_peak(&b) - 1.5).abs() < 1e-6);
    }

    #[test]
    fn test_stem_group_complete() {
        let mut group = StemGroup::new("Test".to_string());
        assert!(!group.is_complete());
        assert_eq!(group.stem_count(), 0);

        group.set_stem(StemType::Vocals, PathBuf::from("v.wav"));
        assert_eq!(group.stem_count(), 1);

        group.set_stem(StemType::Drums, PathBuf::from("d.wav"));
        group.set_stem(StemType::Bass, PathBuf::from("b.wav"));
        assert_eq!(group.stem_count(), 3);
        assert!(!group.is_complete());

        group.set_stem(StemType::Other, PathBuf::from("o.wav"));
        assert_eq!(group.stem_count(), 4);
        assert!(group.is_complete());
    }
}
