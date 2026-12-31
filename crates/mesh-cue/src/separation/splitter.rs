//! Splitter interface and registry
//!
//! A splitter turns stereo audio into Mesh's four stems. Shared code
//! (decoding, rate conversion, model download, open models, progress, result
//! checks) lives in the service, the calculation in the engine (engine.rs).
//! Everything specific to one model (overlap, stem mapping, fixes) lives in
//! its splitter file.
//!
//! Adding a splitter: one new file implementing [`Splitter`], plus one entry
//! in [`splitters`].

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use super::engine::{probe_gpu, Device, Model, Passes, Stems};
use super::error::{Result, SeparationError};
use super::stems::StemData;

/// How a splitter uses the graphics card
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuPolicy {
    /// The graphics card if one works, otherwise the processor
    Prefer,
    /// Graphics card only, never a silent fallback
    Require,
}

/// A model file a splitter needs, downloaded on first use
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelFile {
    /// File name in the model cache
    pub name: &'static str,
    /// Download URL
    pub url: &'static str,
    /// Exact size in bytes, checked after download when given
    pub size: Option<u64>,
    /// SHA-256 (lowercase hex), checked after download when given
    pub sha256: Option<&'static str>,
    /// Files of earlier versions that this one takes the place of. They are
    /// deleted from the model cache once it is there.
    pub replaces: &'static [&'static str],
}

/// Static description of a splitter
#[derive(Debug, Clone, Copy)]
pub struct SplitterInfo {
    /// Stable id, saved in the config
    pub id: &'static str,
    /// Name shown in the settings ("Normal", "High quality")
    pub display_name: &'static str,
    /// Tooltip and description in the settings
    pub tooltip: &'static str,
    /// Sample rate the splitter wants its input in
    pub sample_rate: u32,
    /// Needs a working GPU (no CPU fallback)
    pub requires_gpu: bool,
    /// Uses the Shift Augmentation setting
    pub supports_shifts: bool,
    /// Model files, in the order `SplitContext::separate` indexes them
    pub model_files: &'static [ModelFile],
}

impl SplitterInfo {
    /// Total download size, when every file's size is known
    pub fn download_size(&self) -> Option<u64> {
        self.model_files.iter().map(|f| f.size).sum()
    }
}

/// Stereo audio handed to a splitter: interleaved L/R at `sample_rate`
#[derive(Debug, Clone)]
pub struct StereoAudio {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

impl StereoAudio {
    /// Number of stereo frames
    pub fn frames(&self) -> usize {
        self.samples.len() / 2
    }
}

/// A stem separation model
///
/// `split` returns drums, bass, vocals and other in float, at the rate and
/// length of the audio it received, not clipped and not normalised.
pub trait Splitter: Send + Sync {
    fn info(&self) -> &SplitterInfo;
    fn split(&self, audio: &StereoAudio, ctx: &mut SplitContext) -> Result<StemData>;
}

/// Models kept open for a whole batch, by file
pub(crate) type ModelCache = HashMap<PathBuf, Model>;

/// Progress callback (0.0 to 1.0)
pub type ProgressFn = dyn Fn(f32) + Send + Sync;

/// What the service gives a splitter for one track
pub struct SplitContext<'a> {
    /// Local paths of `info().model_files`, in the same order
    pub model_paths: &'a [PathBuf],
    /// Shift Augmentation setting (1 = off), for splitters that support it
    pub shifts: u8,
    /// Progress within this split (0.0 to 1.0)
    pub progress: Option<&'a ProgressFn>,
    /// Set when the user cancels the import
    pub cancel: Option<&'a AtomicBool>,
    /// Whether the settings allow the graphics card
    pub use_gpu: bool,
    pub(crate) models: &'a mut ModelCache,
}

impl<'a> SplitContext<'a> {
    /// Run model file `index` over a track. The model is opened on first use
    /// and stays open for the rest of the batch.
    ///
    /// With `GpuPolicy::Prefer`, a graphics card that fails or runs out of
    /// memory is not used again in this batch, the processor takes over.
    pub fn separate(&mut self, index: usize, policy: GpuPolicy, passes: Passes, audio: &StereoAudio) -> Result<Stems> {
        let paths = self.model_paths;
        let path = paths
            .get(index)
            .ok_or_else(|| SeparationError::ModelNotFound(format!("model file #{index} is not configured")))?;

        let mut device = match policy {
            GpuPolicy::Require => {
                probe_gpu().map_err(SeparationError::GpuUnavailable)?;
                Device::Best
            }
            GpuPolicy::Prefer if self.use_gpu && probe_gpu().is_ok() => Device::Best,
            GpuPolicy::Prefer => Device::Cpu,
        };
        loop {
            let result = self.run_on(device, path, passes, audio);
            match result {
                Err(e @ (SeparationError::GpuUnavailable(_) | SeparationError::GpuOutOfMemory(_)))
                    if policy == GpuPolicy::Prefer && device == Device::Best =>
                {
                    log::warn!("{e} Using the processor instead.");
                    device = Device::Cpu;
                }
                other => return other,
            }
        }
    }

    fn run_on(&mut self, device: Device, path: &PathBuf, passes: Passes, audio: &StereoAudio) -> Result<Stems> {
        // After a fallback the open model runs on the processor and is kept
        if !self.models.contains_key(path) {
            let model = Model::open(path, device)?;
            self.models.insert(path.clone(), model);
        }
        let model = self.models.get_mut(path).expect("inserted above");
        let result = model.separate(audio, passes, self.progress, self.cancel);
        // An engine error can leave the device unusable, so open it again next time
        if !matches!(result, Ok(_) | Err(SeparationError::Cancelled)) {
            self.models.remove(path);
        }
        result
    }

    /// Report progress (0.0 to 1.0)
    pub fn report(&self, progress: f32) {
        if let Some(cb) = self.progress {
            cb(progress);
        }
    }

    /// Error out if the user cancelled
    pub fn check_cancel(&self) -> Result<()> {
        if self.cancel.map_or(false, |c| c.load(Ordering::Relaxed)) {
            Err(SeparationError::Cancelled)
        } else {
            Ok(())
        }
    }
}

/// Id of the splitter that runs on every computer ("Normal")
pub const DEFAULT_SPLITTER: &str = "htdemucs";

/// Setting for the best splitter this computer can run ("Automatic")
pub const AUTO_SPLITTER: &str = "auto";

/// What "Automatic" stands for: High quality with a working graphics card,
/// otherwise Normal
pub fn automatic_splitter(gpu_works: bool) -> &'static dyn Splitter {
    if gpu_works { &super::roformer::BS_ROFORMER_SW } else { &super::htdemucs::HTDEMUCS }
}

/// All splitters, in the order the settings show them
pub fn splitters() -> &'static [&'static dyn Splitter] {
    static ALL: [&dyn Splitter; 2] = [&super::htdemucs::HTDEMUCS, &super::roformer::BS_ROFORMER_SW];
    &ALL
}

/// The splitter with this id
pub fn splitter(id: &str) -> Option<&'static dyn Splitter> {
    splitters().iter().copied().find(|s| s.info().id == id)
}
