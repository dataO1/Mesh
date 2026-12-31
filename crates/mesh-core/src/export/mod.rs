//! Export to a USB stick
//!
//! ```text
//! mesh-cue ── UsbCommand ──► UsbManager ── ExportRequest ──► export thread (service.rs)
//!    ▲                           │                              │
//!    └────── UsbMessage ─────────┴────── ExportProgress ────────┘
//! ```
//!
//! What has to be done is worked out before, see `usb::sync`.

mod message;
mod service;

pub use message::ExportProgress;
pub use service::{start_export, ExportRequest};
