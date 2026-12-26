//! Separation service: the shared stage around every splitter
//!
//! For each track it downloads the splitter's model files if needed, decodes
//! the file to stereo at the splitter's rate, runs the splitter with a
//! session that stays open for the whole batch, and checks the result.
//! Create one service per batch.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::config::SeparationConfig;
use super::decode::load_stereo;
use super::error::{Result, SeparationError};
use super::model::ModelManager;
use super::session::probe_gpu;
use super::splitter::{splitter, SessionCache, SplitContext, Splitter};
use super::stems::StemData;

/// Progress stage during separation
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeparationStage {
    /// Downloading model (if needed)
    DownloadingModel,
    /// Decoding audio and loading the model
    LoadingModel,
    /// Processing audio
    Separating,
    /// Finished
    Complete,
}

/// Combined progress info
#[derive(Debug, Clone)]
pub struct SeparationProgress {
    /// Current stage
    pub stage: SeparationStage,
    /// Progress within current stage (0.0 to 1.0)
    pub progress: f32,
    /// Human-readable status message
    pub message: String,
}

impl SeparationProgress {
    fn new(stage: SeparationStage, progress: f32, message: impl Into<String>) -> Self {
        Self {
            stage,
            progress,
            message: message.into(),
        }
    }
}

/// Callback for overall separation progress (uses Arc for cloneability)
pub type ServiceProgressCallback = Arc<dyn Fn(SeparationProgress) + Send + Sync>;

/// Main service for audio stem separation
pub struct SeparationService {
    model_manager: ModelManager,
    config: SeparationConfig,
    /// Sessions stay open between tracks of a batch
    sessions: SessionCache,
}

impl SeparationService {
    /// Create a new separation service with default config
    pub fn new() -> Result<Self> {
        Self::with_config(SeparationConfig::default())
    }

    /// Create a separation service with custom config
    pub fn with_config(mut config: SeparationConfig) -> Result<Self> {
        config.validate();
        Ok(Self {
            model_manager: ModelManager::new()?,
            config,
            sessions: SessionCache::new(),
        })
    }

    /// Get current configuration
    pub fn config(&self) -> &SeparationConfig {
        &self.config
    }

    /// The configured splitter
    pub fn splitter(&self) -> Result<&'static dyn Splitter> {
        splitter(&self.config.splitter).ok_or_else(|| {
            SeparationError::InvalidConfig(format!("unknown splitter \"{}\"", self.config.splitter))
        })
    }

    /// Check if the configured splitter's model files are downloaded
    pub fn is_model_ready(&self) -> bool {
        self.splitter()
            .map(|s| self.model_manager.is_available(s.info().model_files))
            .unwrap_or(false)
    }

    /// Separate an audio file into stems
    ///
    /// Returns the four stems in float at the splitter's rate. A splitter that
    /// requires a GPU fails without one, it never falls back to the CPU or to
    /// another splitter.
    pub fn separate(
        &mut self,
        input_path: impl AsRef<Path>,
        progress: Option<ServiceProgressCallback>,
        cancel: Option<&AtomicBool>,
    ) -> Result<StemData> {
        let input_path = input_path.as_ref();
        let splitter = self.splitter()?;
        let info = splitter.info();
        let report = |stage, p, msg: String| {
            if let Some(cb) = &progress {
                cb(SeparationProgress::new(stage, p, msg));
            }
        };

        if !input_path.exists() {
            return Err(SeparationError::AudioReadError {
                path: input_path.to_path_buf(),
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "Input file not found"),
            });
        }

        if info.requires_gpu {
            probe_gpu().map_err(SeparationError::GpuUnavailable)?;
        }

        // Model files (downloaded on first use)
        if !self.model_manager.is_available(info.model_files) {
            report(
                SeparationStage::DownloadingModel,
                0.0,
                format!("Downloading {} model...", info.display_name),
            );
        }
        let download_progress = progress.clone().map(|cb| {
            Box::new(move |p: f32| {
                cb(SeparationProgress::new(
                    SeparationStage::DownloadingModel,
                    p,
                    format!("Downloading model... {:.0}%", p * 100.0),
                ));
            }) as super::model::DownloadProgress
        });
        let model_paths = self.model_manager.ensure(info.model_files, download_progress)?;

        // Shared input stage: decode, stereo, splitter's rate
        report(SeparationStage::LoadingModel, 0.0, "Loading audio...".to_string());
        let audio = load_stereo(input_path, info.sample_rate)?;

        report(SeparationStage::Separating, 0.0, "Separating audio into stems...".to_string());
        let split_progress = progress.clone().map(|cb| {
            move |p: f32| {
                cb(SeparationProgress::new(
                    SeparationStage::Separating,
                    p,
                    format!("Separating... {:.0}%", p * 100.0),
                ));
            }
        });
        let mut ctx = SplitContext {
            model_paths: &model_paths,
            shifts: if info.supports_shifts { self.config.shifts } else { 1 },
            progress: split_progress.as_ref().map(|f| f as &super::splitter::ProgressFn),
            cancel,
            sessions: &mut self.sessions,
        };
        log::info!("Separating {:?} with {} ({})", input_path, info.display_name, info.id);
        let stems = splitter.split(&audio, &mut ctx)?;

        check_stems(&stems, &audio)?;

        report(SeparationStage::Complete, 1.0, "Separation complete".to_string());
        Ok(stems)
    }
}

/// Check a splitter's result: four stereo stems at the input's rate and
/// length, without NaN or infinity
fn check_stems(stems: &StemData, input: &super::splitter::StereoAudio) -> Result<()> {
    let fail = |reason: String| Err(SeparationError::SeparationFailed(reason));
    if stems.channels != 2 {
        return fail(format!("splitter returned {} channels, expected 2", stems.channels));
    }
    if stems.sample_rate != input.sample_rate {
        return fail(format!(
            "splitter returned {} Hz for {} Hz input",
            stems.sample_rate, input.sample_rate
        ));
    }
    for (name, stem) in [
        ("vocals", &stems.vocals),
        ("drums", &stems.drums),
        ("bass", &stems.bass),
        ("other", &stems.other),
    ] {
        if stem.len() != input.samples.len() {
            return fail(format!(
                "{} stem has {} samples, input has {}",
                name,
                stem.len(),
                input.samples.len()
            ));
        }
        if let Some(i) = stem.iter().position(|s| !s.is_finite()) {
            return fail(format!("{} stem has an invalid value at sample {}", name, i));
        }
    }
    Ok(())
}
