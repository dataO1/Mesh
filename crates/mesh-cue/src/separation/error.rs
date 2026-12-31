//! Separation error types

use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during audio separation
#[derive(Error, Debug)]
pub enum SeparationError {
    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Model download failed: {0}")]
    ModelDownloadFailed(String),

    #[error("Failed to read audio file: {path}")]
    AudioReadError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Unsupported audio format: {0}")]
    UnsupportedFormat(String),

    #[error("Separation failed: {0}")]
    SeparationFailed(String),

    #[error("Separation could not start: {0}")]
    BackendInitFailed(String),

    #[error("The graphics card (GPU) could not be used: {0}. Try separation quality Normal in Settings.")]
    GpuUnavailable(String),

    #[error("The graphics card (GPU) ran out of memory: {0}. Close other programs that use the GPU, or use separation quality Normal in Settings.")]
    GpuOutOfMemory(String),

    #[error("Cancelled")]
    Cancelled,

    #[error("Failed to write stem file: {path}")]
    StemWriteError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

pub type Result<T> = std::result::Result<T, SeparationError>;

impl SeparationError {
    /// The graphics card is the problem, not the track
    pub fn is_gpu_failure(&self) -> bool {
        matches!(self, Self::GpuUnavailable(_) | Self::GpuOutOfMemory(_))
    }
}
