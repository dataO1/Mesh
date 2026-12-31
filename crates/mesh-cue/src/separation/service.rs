//! Separation service: the shared stage around every splitter
//!
//! For each track it downloads the splitter's model files if needed, decodes
//! the file to stereo at the splitter's rate, runs the splitter with models
//! that stay open for the whole batch, and checks the result.
//! Create one service per batch.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::config::SeparationConfig;
use super::decode::load_stereo;
use super::engine::probe_gpu;
use super::error::{Result, SeparationError};
use super::model::ModelManager;
use super::splitter::{automatic_splitter, splitter, ModelCache, SplitContext, Splitter, AUTO_SPLITTER};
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
    /// Models stay open between tracks of a batch
    models: ModelCache,
    /// "Automatic" only: the graphics card failed in this batch
    gpu_failed: bool,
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
            models: ModelCache::new(),
            gpu_failed: false,
        })
    }

    /// Get current configuration
    pub fn config(&self) -> &SeparationConfig {
        &self.config
    }

    fn is_automatic(&self) -> bool {
        self.config.splitter == AUTO_SPLITTER
    }

    /// The configured splitter. For "Automatic" this checks the graphics
    /// card, which takes a few seconds the first time.
    pub fn splitter(&self) -> Result<&'static dyn Splitter> {
        if self.is_automatic() {
            let gpu_works = self.config.use_gpu && !self.gpu_failed && probe_gpu().is_ok();
            return Ok(automatic_splitter(gpu_works));
        }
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
    /// another splitter. Only "Automatic" goes on with Normal, for the rest of
    /// the batch, if the graphics card turns out to be too small.
    pub fn separate(
        &mut self,
        input_path: impl AsRef<Path>,
        progress: Option<ServiceProgressCallback>,
        cancel: Option<&AtomicBool>,
    ) -> Result<StemData> {
        let splitter = self.splitter()?;
        let result = self.separate_with(splitter, input_path.as_ref(), progress.clone(), cancel);
        match result {
            Err(e) if self.is_automatic() && splitter.info().requires_gpu && e.is_gpu_failure() => {
                log::warn!("{e} Using Normal quality for this import instead.");
                self.gpu_failed = true;
                self.models.clear();
                self.separate_with(self.splitter()?, input_path.as_ref(), progress, cancel)
            }
            other => other,
        }
    }

    /// Separate with a given splitter (the shared stage around `split`)
    fn separate_with(
        &mut self,
        splitter: &dyn Splitter,
        input_path: &Path,
        progress: Option<ServiceProgressCallback>,
        cancel: Option<&AtomicBool>,
    ) -> Result<StemData> {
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
            use_gpu: self.config.use_gpu,
            models: &mut self.models,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::separation::splitter::{SplitterInfo, StereoAudio};

    /// A complete splitter in a few lines: returns the mix as drums. Adding
    /// it to the app would only take an entry in `splitters()`.
    struct Passthrough;

    const INFO: SplitterInfo = SplitterInfo {
        id: "test-passthrough",
        display_name: "Passthrough",
        tooltip: "Test only",
        sample_rate: 44100,
        requires_gpu: false,
        supports_shifts: false,
        model_files: &[],
    };

    impl Splitter for Passthrough {
        fn info(&self) -> &SplitterInfo {
            &INFO
        }
        fn split(&self, audio: &StereoAudio, ctx: &mut SplitContext) -> Result<StemData> {
            ctx.report(1.0);
            let silence = vec![0.0; audio.samples.len()];
            Ok(StemData {
                sample_rate: audio.sample_rate,
                channels: 2,
                drums: audio.samples.clone(),
                bass: silence.clone(),
                vocals: silence.clone(),
                other: silence,
            })
        }
    }

    #[test]
    fn a_new_splitter_runs_through_the_shared_stage() {
        // 48 kHz mono input: the shared stage folds it to stereo and
        // converts it to the splitter's 44.1 kHz
        let dir = std::env::temp_dir().join(format!("mesh-splitter-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("mono48.wav");
        let spec = hound::WavSpec { channels: 1, sample_rate: 48000, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for i in 0..48000 {
            writer.write_sample((i as f32 * 0.01).sin() * 0.5).unwrap();
        }
        writer.finalize().unwrap();

        let mut service = SeparationService::new().unwrap();
        let stems = service.separate_with(&Passthrough, &path, None, None).unwrap();
        std::fs::remove_dir_all(&dir).ok();

        assert_eq!(stems.sample_rate, 44100);
        assert_eq!(stems.samples_per_channel(), 44100);
        assert!(stems.drums.chunks_exact(2).all(|f| f[0] == f[1]));
        assert!(stems.vocals.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn automatic_uses_high_quality_only_with_a_working_graphics_card() {
        assert_eq!(automatic_splitter(true).info().id, "bs-roformer-sw");
        assert_eq!(automatic_splitter(false).info().id, "htdemucs");

        let id = |service: &SeparationService| service.splitter().unwrap().info().id;
        let mut service = SeparationService::new().unwrap();
        assert_eq!(id(&service) == "bs-roformer-sw", probe_gpu().is_ok());
        // The card turned out to be too small
        service.gpu_failed = true;
        assert_eq!(id(&service), "htdemucs");
        // Turned off in the settings
        let config = SeparationConfig { use_gpu: false, ..Default::default() };
        assert_eq!(id(&SeparationService::with_config(config).unwrap()), "htdemucs");
        // An explicit choice does not depend on any of this
        let config = SeparationConfig { splitter: "htdemucs".into(), ..Default::default() };
        assert_eq!(id(&SeparationService::with_config(config).unwrap()), "htdemucs");
    }

    #[test]
    fn wrong_length_from_a_splitter_is_rejected() {
        let input = StereoAudio { sample_rate: 44100, samples: vec![0.0; 20] };
        let stems = StemData {
            sample_rate: 44100,
            channels: 2,
            drums: vec![0.0; 18],
            bass: vec![0.0; 20],
            vocals: vec![0.0; 20],
            other: vec![0.0; 20],
        };
        assert!(check_stems(&stems, &input).is_err());
        let mut nan = stems.clone();
        nan.drums = vec![f32::NAN; 20];
        assert!(check_stems(&nan, &input).is_err());
    }
}
