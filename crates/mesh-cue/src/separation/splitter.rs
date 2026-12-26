//! Splitter interface and registry
//!
//! A splitter turns stereo audio into Mesh's four stems. Shared code
//! (decoding, rate conversion, model download, sessions, progress, result
//! checks) lives in the service. Everything specific to one model (chunking,
//! spectra, tensor layout, stem order, model-specific fixes) lives in its
//! splitter file.
//!
//! Adding a splitter: one new file implementing [`Splitter`], plus one entry
//! in [`splitters`].

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use ort::session::Session;

use super::error::{Result, SeparationError};
use super::session::{open_session, GpuPolicy};
use super::stems::StemData;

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
    /// Model files, in the order `SplitContext::session` indexes them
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

/// ONNX sessions kept open for a whole batch, keyed by model path
pub type SessionCache = HashMap<PathBuf, (Session, &'static str)>;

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
    pub(crate) sessions: &'a mut SessionCache,
}

impl<'a> SplitContext<'a> {
    /// The session for model file `index`, opened on first use and kept open
    /// for the rest of the batch
    pub fn session(&mut self, index: usize, policy: GpuPolicy) -> Result<&mut Session> {
        let path = self.model_paths.get(index).ok_or_else(|| {
            SeparationError::ModelNotFound(format!("model file #{} is not configured", index))
        })?;
        if !self.sessions.contains_key(path) {
            let opened = open_session(path, policy)?;
            self.sessions.insert(path.clone(), opened);
        }
        let (session, provider) = self.sessions.get_mut(path).expect("inserted above");
        log::debug!("Using {} session for {:?}", provider, path);
        Ok(session)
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

/// Id of the default splitter ("Normal")
pub const DEFAULT_SPLITTER: &str = "htdemucs";

/// All splitters, in the order the settings show them
pub fn splitters() -> &'static [&'static dyn Splitter] {
    static ALL: [&dyn Splitter; 2] = [&super::htdemucs::HTDEMUCS, &super::roformer::BS_ROFORMER_SW];
    &ALL
}

/// The splitter with this id
pub fn splitter(id: &str) -> Option<&'static dyn Splitter> {
    splitters().iter().copied().find(|s| s.info().id == id)
}
