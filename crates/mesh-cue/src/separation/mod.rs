//! Audio stem separation
//!
//! Splits mixed audio into Mesh's four stems (vocals, drums, bass, other).
//!
//! ```text
//! SeparationService (one per batch)
//!   decode → stereo → splitter's rate     (decode.rs)
//!   model download + checks               (model.rs)
//!   ONNX sessions, GPU policy, GPU probe  (session.rs)
//!   result checks
//!        │
//!        ▼
//! Splitter (splitter.rs registry)
//!   htdemucs.rs   Normal
//!   roformer.rs   High quality (GPU only)
//! ```
//!
//! A splitter returns float stems at the rate and length of its input. The
//! import converts them to 48 kHz and applies headroom gain.

mod config;
mod decode;
mod error;
mod htdemucs;
mod model;
mod postprocess;
mod roformer;
mod service;
mod session;
mod splitter;
mod stems;

pub use config::{resolve_splitter_id, BackendType, SeparationConfig};
pub use error::SeparationError;
pub use model::ModelManager;
pub use service::{SeparationProgress, SeparationService, SeparationStage};
pub use session::{gpu_provider_name, gpu_status, probe_gpu};
pub use splitter::{splitter, splitters, ModelFile, SplitContext, Splitter, SplitterInfo, StereoAudio, DEFAULT_SPLITTER};
pub use stems::StemData;
