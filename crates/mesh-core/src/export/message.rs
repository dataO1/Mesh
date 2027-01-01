//! Export progress messages
//!
//! These messages are sent from worker threads to the UI via mpsc channel.
//! Each message represents a step in the export lifecycle:
//!
//! Started → PresetsCopied → TrackStarted → TrackComplete/TrackFailed → ... →
//! UpdatingDatabase → Finalizing → Complete, or Cancelled/Failed at any point

use crate::usb::UsbError;
use std::time::Duration;

/// Progress messages for USB export
///
/// Ends with exactly one `Complete`, `Cancelled` or `Failed`.
#[derive(Debug, Clone)]
pub enum ExportProgress {
    /// Export started
    Started {
        /// Number of track files to copy
        total_tracks: usize,
        /// Total bytes to copy (sum of all track file sizes)
        total_bytes: u64,
    },

    /// A track export started (WAV copy beginning)
    TrackStarted {
        /// Filename of the track being exported
        filename: String,
        /// Index in the export queue (0-based)
        track_index: usize,
    },

    /// A track file is on the stick
    TrackComplete {
        /// Filename that was exported
        filename: String,
        /// Index in the export queue (0-based)
        track_index: usize,
        /// Total tracks in the export
        total_tracks: usize,
        /// Cumulative bytes exported so far
        bytes_complete: u64,
        /// Total bytes to export
        total_bytes: u64,
    },

    /// A track failed to export
    TrackFailed {
        /// Filename that failed
        filename: String,
        /// Index in the export queue (0-based)
        track_index: usize,
        /// Error description
        error: String,
    },

    /// Everything is on the stick, it can be removed
    Complete {
        /// Total export duration
        duration: Duration,
        /// Number of tracks copied
        tracks_exported: usize,
        /// Number of tracks that only got new metadata
        tracks_updated: usize,
        /// What did not work, with error messages
        failed_files: Vec<(String, String)>,
    },

    /// Export was cancelled by user
    Cancelled,

    /// The export stopped. Unless flushing at the very end failed, the stick
    /// still has its old database.
    Failed(UsbError),

    /// Unified database update phase (metadata sync + playlists + deletions)
    ///
    /// Covers all DB operations against the local staging DB:
    /// new track metadata, metadata-only updates, playlist ops, track deletions.
    UpdatingDatabase {
        /// Number of discrete operations completed so far
        completed: usize,
        /// Total number of operations
        total: usize,
    },

    /// Preset files copied to USB
    PresetsCopied,

    /// Writing the database to the stick and waiting until everything is there.
    /// Can no longer be cancelled.
    Finalizing,
}

impl ExportProgress {
    /// Get a human-readable description of this progress message
    pub fn description(&self) -> String {
        match self {
            Self::Started { total_tracks, .. } => {
                format!("Starting export of {} tracks", total_tracks)
            }
            Self::TrackStarted { filename, .. } => {
                format!("Exporting: {}", filename)
            }
            Self::TrackComplete {
                track_index,
                total_tracks,
                ..
            } => {
                format!("Exported {}/{}", track_index + 1, total_tracks)
            }
            Self::TrackFailed { filename, error, .. } => {
                format!("Failed: {} - {}", filename, error)
            }
            Self::Complete {
                duration,
                tracks_exported,
                tracks_updated,
                failed_files,
            } => format!(
                "Export complete: {} tracks copied, {} updated, {} failed in {:.1}s",
                tracks_exported,
                tracks_updated,
                failed_files.len(),
                duration.as_secs_f64()
            ),
            Self::Failed(e) => format!("Export failed: {}", e),
            Self::Finalizing => "Writing the database to the stick".to_string(),
            Self::Cancelled => "Export cancelled".to_string(),
            Self::UpdatingDatabase { completed, total } => {
                format!("Updating database: {}/{}", completed, total)
            }
            Self::PresetsCopied => "Effects and settings copied".to_string(),
        }
    }

    /// Check if this is a the last message
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Complete { .. } | Self::Cancelled | Self::Failed(_))
    }

    /// Get the progress percentage (0.0 to 1.0)
    pub fn progress_fraction(&self) -> Option<f32> {
        match self {
            Self::TrackComplete {
                track_index,
                total_tracks,
                ..
            } => Some((*track_index + 1) as f32 / *total_tracks as f32),
            Self::UpdatingDatabase { completed, total } => {
                if *total > 0 {
                    Some(*completed as f32 / *total as f32)
                } else {
                    Some(0.0)
                }
            }
            Self::Complete { .. } => Some(1.0),
            Self::Started { .. } => Some(0.0),
            Self::PresetsCopied => Some(1.0),
            _ => None,
        }
    }
}
