//! Audio stem separation
//!
//! Splits mixed audio into Mesh's four stems (vocals, drums, bass, other).
//!
//! ```text
//! SeparationService (one per batch)
//!   decode → stereo → splitter's rate     (decode.rs)
//!   model download + checks               (model.rs)
//!   open models
//!   result checks
//!        │
//!        ▼
//! Splitter (splitter.rs registry)
//!   htdemucs.rs   Normal
//!   roformer.rs   High quality (GPU only)
//!        │
//!        ▼
//! Engine (engine.rs): stems.cpp, graphics card or processor, GPU check
//! ```
//!
//! A splitter returns float stems at the rate and length of its input. The
//! import converts them to 48 kHz and applies headroom gain.

mod config;
mod decode;
mod engine;
mod error;
mod htdemucs;
mod model;
mod postprocess;
mod roformer;
mod service;
mod splitter;
mod stems;

pub use config::{resolve_splitter_id, SeparationConfig};
pub use engine::{gpu_status, probe_gpu};
pub use error::SeparationError;
pub use model::ModelManager;
pub use service::{SeparationProgress, SeparationService, SeparationStage};
pub use splitter::{
    automatic_splitter, splitter, splitters, ModelFile, SplitContext, Splitter, SplitterInfo, StereoAudio,
    AUTO_SPLITTER, DEFAULT_SPLITTER,
};
pub use stems::StemData;
