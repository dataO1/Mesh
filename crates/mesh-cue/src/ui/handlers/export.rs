//! USB export message handlers
//!
//! Handles: OpenExport, CloseExport, SelectExportDevice, ToggleExportPlaylist,
//! ToggleExportPlaylistExpand, ToggleExportConfig, BuildSyncPlan, StartExport,
//! CancelExport, EjectExportDevice, UsbMessage, DismissExportResults

use iced::Task;
use mesh_core::usb::{UsbMessage as UsbMsg, ExportableConfig, ExportableAudioConfig, ExportableDisplayConfig, ExportableSlicerConfig};
use super::super::app::MeshCueApp;
use super::super::message::Message;
use super::super::state::ExportPhase;
use crate::analysis::{AnalysisType, MetadataOptions};
use mesh_core::playlist::{NodeId, NodeKind};

impl MeshCueApp {
    /// Handle OpenExport message
    pub fn handle_open_export(&mut self) -> Task<Message> {
        log::info!("Opening USB export modal");
        self.export_state.is_open = true;
        // Resume USB device monitoring (was paused while modal was closed)
        self.domain.set_usb_monitor_paused(false);
        // Don't reset if export is in progress — re-opening should show current progress
        if !self.export_state.phase.is_exporting() {
            self.export_state.reset();
            // Request fresh device list from UsbManager
            self.domain.refresh_usb_devices();
        }
        Task::none()
    }

    /// Handle CloseExport message
    pub fn handle_close_export(&mut self) -> Task<Message> {
        // Just close the modal - don't cancel export in progress
        self.export_state.is_open = false;
        // Pause USB device monitoring to stop unnecessary polling
        self.domain.set_usb_monitor_paused(true);
        Task::none()
    }

    /// Handle SelectExportDevice message
    pub fn handle_select_export_device(&mut self, idx: usize) -> Task<Message> {
        self.export_state.selected_device = Some(idx);
        // Invalidate cached sync plan when device changes
        self.export_state.discard_sync_plan();
        // Pre-fill label with current device label
        if let Some(device) = self.export_state.devices.get(idx) {
            self.export_state.device_label = device.label.clone();
        }
        // If the device isn't mounted yet, request mount
        if let Some(device) = self.export_state.devices.get(idx) {
            if device.mount_point.is_none() {
                self.export_state.phase = ExportPhase::Mounting {
                    device_label: device.label.clone(),
                };
                self.domain.mount_usb_device(device.device_path.clone());
            } else {
                // Device already mounted — scan USB playlists first so we can
                // auto-select the ones already present on the stick
                self.domain.scan_usb_playlists(device.device_path.clone());
            }
        }
        Task::none()
    }

    /// Handle ToggleExportPlaylist message
    pub fn handle_toggle_export_playlist(&mut self, id: NodeId) -> Task<Message> {
        // Use recursive toggle to select/deselect all children
        self.export_state.toggle_playlist_recursive(id, &self.collection.tree_nodes);
        // Invalidate cached sync plan and trigger recomputation
        self.export_state.discard_sync_plan();
        self.trigger_sync_plan_computation();
        Task::none()
    }

    /// Handle ToggleExportPlaylistExpand message
    pub fn handle_toggle_export_playlist_expand(&mut self, id: NodeId) -> Task<Message> {
        self.export_state.toggle_playlist_expanded(id);
        Task::none()
    }

    /// Handle ToggleExportConfig message
    pub fn handle_toggle_export_config(&mut self) -> Task<Message> {
        self.export_state.export_config = !self.export_state.export_config;
        Task::none()
    }

    /// Handle BuildSyncPlan message
    pub fn handle_build_sync_plan(&mut self) -> Task<Message> {
        // Legacy handler - sync plan is now computed automatically
        // This triggers a manual recomputation if needed
        self.trigger_sync_plan_computation();
        Task::none()
    }

    /// Handle StartExport message
    pub fn handle_start_export(&mut self) -> Task<Message> {
        log::info!("Starting USB export");
        // Already checked by the button, but a second click may be on its way
        if !self.export_state.can_start_export() {
            return Task::none();
        }
        let tracks_missing_lufs =
            self.export_state.sync_plan.as_ref().map(|p| p.tracks_missing_lufs.clone()).unwrap_or_default();
        if tracks_missing_lufs.is_empty() {
            self.start_planned_export();
            return Task::none();
        }

        // Need to analyze LUFS first before export
        log::info!("[LUFS] {} tracks missing LUFS, starting analysis before export", tracks_missing_lufs.len());
        if self.reanalysis_state.is_running || self.domain.is_reanalyzing() {
            self.export_state.phase = ExportPhase::Error(
                "Some tracks need a loudness analysis first, but another analysis is running. \
                 Start the export again when it is finished.".to_string(),
            );
            return Task::none();
        }

        let total = tracks_missing_lufs.len();
        let lufs_only = MetadataOptions { name_artist: false, loudness: true, key: false, tags: false };
        if let Err(e) = self.domain.start_reanalysis(tracks_missing_lufs, AnalysisType::Metadata, Some(lufs_only)) {
            self.export_state.phase = ExportPhase::Error(format!("The loudness analysis did not start: {e:?}"));
            return Task::none();
        }
        self.reanalysis_state.is_running = true;
        self.reanalysis_state.analysis_type = Some(AnalysisType::Metadata);
        self.reanalysis_state.total_tracks = total;
        self.reanalysis_state.completed_tracks = 0;
        self.reanalysis_state.succeeded = 0;
        self.reanalysis_state.failed = 0;
        self.reanalysis_state.current_track = None;
        // The export starts after the analysis
        self.export_state.pending_lufs_analysis = true;
        Task::none()
    }

    /// Start the export of the current plan
    fn start_planned_export(&mut self) {
        let (Some(device), Some(plan)) = (self.export_state.selected_device(), &self.export_state.sync_plan) else {
            self.export_state.phase =
                ExportPhase::Error("The stick or the selection has changed, please start the export again.".to_string());
            return;
        };
        let device_path = device.device_path.clone();
        let label = Some(self.export_state.device_label.trim().to_string())
            .filter(|label| !label.is_empty() && *label != device.label);
        let plan = plan.clone();
        // Transition UI immediately so the user sees progress and can't double-click
        self.export_state.phase = ExportPhase::Exporting {
            current_track: String::new(),
            tracks_complete: 0,
            bytes_complete: 0,
            total_tracks: plan.tracks_to_copy.len(),
            total_bytes: plan.total_bytes,
            start_time: std::time::Instant::now(),
        };
        let config = self.build_export_config();
        // Pause audio backend to avoid crackling during export I/O
        if let Some(ref handle) = self.audio_handle {
            handle.pause();
        }
        self.domain.start_usb_export(device_path, plan, self.export_state.export_config, config, label);
    }

    /// Handle CancelExport message
    pub fn handle_cancel_export(&mut self) -> Task<Message> {
        log::info!("Cancelling USB export");
        // The export answers with ExportCancelled once it has stopped, or with
        // its result if it was faster
        if self.export_state.phase.is_exporting() && !matches!(self.export_state.phase, ExportPhase::Finalizing) {
            self.domain.cancel_usb_export();
            self.export_state.phase = ExportPhase::Cancelling;
        }
        Task::none()
    }

    /// Handle EjectExportDevice message
    pub fn handle_eject_export_device(&mut self) -> Task<Message> {
        if self.export_state.phase.is_exporting() {
            return Task::none();
        }
        if let Some(device) = self.export_state.selected_device() {
            self.domain.unmount_usb_device(device.device_path.clone());
            self.export_state.phase = ExportPhase::Ejecting;
        }
        Task::none()
    }

    /// Handle UsbMessage message
    pub fn handle_usb_message(&mut self, usb_msg: UsbMsg) -> Task<Message> {
        match usb_msg {
            UsbMsg::DevicesRefreshed(devices) => {
                self.export_state.devices = devices;
                // Auto-select first device if none selected and devices available
                if self.export_state.selected_device.is_none()
                    && !self.export_state.devices.is_empty()
                {
                    self.export_state.selected_device = Some(0);
                }
            }
            UsbMsg::DeviceConnected(device) => {
                log::info!("USB device connected: {}", device.label);
                self.export_state.devices.push(device);
            }
            UsbMsg::DeviceDisconnected { device_path } => {
                log::info!("USB device disconnected: {:?}", device_path);
                self.export_state.remove_device(&device_path);
            }
            UsbMsg::UnmountComplete { device_path, result } => {
                let device = self.export_state.devices.iter().find(|d| d.device_path == device_path);
                // The monitor may have noticed first that the stick is gone
                let device_label = device.map_or_else(|| "the stick".to_string(), |d| d.label.clone());
                self.export_state.phase = match result {
                    Ok(()) => {
                        self.export_state.remove_device(&device_path);
                        ExportPhase::Ejected { device_label }
                    }
                    Err(e) => ExportPhase::Error(e.to_string()),
                };
                // The answer is important even if the window was closed meanwhile
                self.export_state.is_open = true;
            }
            UsbMsg::MountComplete { result } => {
                match result {
                    Ok(dev) => {
                        log::info!("Device mounted at {:?}", dev.mount_point);
                        let device_path = dev.device_path.clone();
                        // Update device in list
                        if let Some(existing) = self.export_state.devices.iter_mut()
                            .find(|d| d.device_path == device_path)
                        {
                            *existing = dev;
                        }
                        // Stay in SelectDevice phase; scan USB playlists first so we
                        // can auto-select those already present on the stick
                        self.export_state.phase = ExportPhase::SelectDevice;
                        self.domain.scan_usb_playlists(device_path);
                    }
                    Err(e) => {
                        log::error!("Mount failed: {}", e);
                        self.export_state.phase = ExportPhase::Error(e.to_string());
                    }
                }
            }
            UsbMsg::SyncPlanProgress { files_scanned: _, total_files: _ } => {
                // Sync plan computation in progress (background, don't change phase)
            }
            UsbMsg::SyncPlanReady(plan) => self.export_state.sync_plan_finished(Ok(plan)),
            UsbMsg::SyncPlanFailed(e) => {
                log::error!("Could not compare the stick with the collection: {}", e);
                self.export_state.sync_plan_finished(Err(e.to_string()));
            }
            // Cancelling: only the end of the export matters now
            UsbMsg::ExportStarted { .. } | UsbMsg::ExportUpdatingDatabase { .. }
                if matches!(self.export_state.phase, ExportPhase::Cancelling) => {}
            UsbMsg::ExportStarted { total_tracks, total_bytes } => {
                self.export_state.phase = ExportPhase::Exporting {
                    current_track: String::new(),
                    tracks_complete: 0,
                    bytes_complete: 0,
                    total_tracks,
                    total_bytes,
                    start_time: std::time::Instant::now(),
                };
            }
            UsbMsg::ExportTrackStarted { filename, track_index: _ } => {
                // Update current track being exported
                if let ExportPhase::Exporting { current_track, .. } = &mut self.export_state.phase {
                    *current_track = filename;
                }
            }
            UsbMsg::ExportTrackComplete {
                filename: _,
                track_index: _, // Ignored - parallel processing means tracks complete out of order
                total_tracks,
                bytes_complete,
                total_bytes,
            } => {
                // Increment completion count (don't use track_index - that's array position, not completion order)
                if let ExportPhase::Exporting { tracks_complete, start_time, .. } = &self.export_state.phase {
                    let new_count = tracks_complete + 1;
                    let start = *start_time;
                    self.export_state.phase = ExportPhase::Exporting {
                        current_track: String::new(), // Will be updated by next TrackStarted
                        tracks_complete: new_count,
                        bytes_complete,
                        total_tracks,
                        total_bytes,
                        start_time: start,
                    };
                }
            }
            UsbMsg::ExportTrackFailed { filename, track_index: _, error } => {
                log::warn!("Track export failed: {} - {}", filename, error);
                // Don't change phase - let export continue with other tracks
            }
            UsbMsg::ExportUpdatingDatabase { completed, total } => {
                match &self.export_state.phase {
                    ExportPhase::UpdatingDatabase { start_time, .. } => {
                        let start = *start_time;
                        self.export_state.phase = ExportPhase::UpdatingDatabase {
                            completed,
                            total,
                            start_time: start,
                        };
                    }
                    _ => {
                        // First message — enter the phase
                        self.export_state.phase = ExportPhase::UpdatingDatabase {
                            completed,
                            total,
                            start_time: std::time::Instant::now(),
                        };
                    }
                }
            }
            UsbMsg::ExportFinalizing => {
                self.export_state.phase = ExportPhase::Finalizing;
            }
            UsbMsg::ExportComplete { duration, tracks_exported, tracks_updated, failed_files } => {
                self.export_state.phase = ExportPhase::Complete {
                    duration,
                    tracks_exported,
                    tracks_updated,
                    failed_files,
                };
                self.export_state.show_results = true;
                // Re-open modal to show completion results (even if user closed it during export)
                self.export_state.is_open = true;
                // Resume audio backend (was paused at export start)
                if let Some(ref handle) = self.audio_handle {
                    handle.play();
                }
            }
            UsbMsg::ExportError(err) => {
                self.export_state.phase = ExportPhase::Error(err.to_string());
                // Re-open modal to show error (even if user closed it during export)
                self.export_state.is_open = true;
                // Resume audio backend (was paused at export start)
                if let Some(ref handle) = self.audio_handle {
                    handle.play();
                }
            }
            UsbMsg::ExportPresetsCopied => {
                // Don't transition phase — effects and settings are already copied.
                // Staying in Exporting ensures subsequent TrackStarted/TrackComplete
                // messages can update progress correctly.
                log::info!("Effects and settings copied to USB");
            }
            UsbMsg::ExportCancelled => {
                self.export_state.phase = ExportPhase::SelectDevice;
                // Some tracks may be on the stick already
                self.trigger_sync_plan_computation();
                // Resume audio backend (was paused at export start)
                if let Some(ref handle) = self.audio_handle {
                    handle.play();
                }
            }
            UsbMsg::PlaylistScanComplete { tree_nodes, .. } => {
                // Auto-select local playlists that already exist on the USB stick,
                // but only when the user hasn't made any manual selection yet.
                //
                // NodeId format differences:
                //   Local:  "playlists/Name" or "playlists/Parent/Child"  (plural prefix, / separator)
                //   USB:    "playlist:Name"  or "playlist:Parent:Child"   (singular prefix, : separator)
                if self.export_state.selected_playlists.is_empty() {
                    // Build a set of USB playlist qualified names by stripping the "playlist:"
                    // prefix and replacing ":" with "/" to match the local qualified-name format.
                    let usb_names: std::collections::HashSet<String> = tree_nodes
                        .iter()
                        .filter(|(_, node)| node.kind == NodeKind::Playlist)
                        .filter_map(|(id, _)| {
                            id.as_str()
                                .strip_prefix("playlist:")
                                .map(|s| s.replace(':', "/"))
                        })
                        .collect();

                    self.export_state.select_playlists_on_stick(&usb_names, &self.collection.tree_nodes);
                }
                self.trigger_sync_plan_computation();
            }
            _ => {
                // Handle other messages as needed
            }
        }
        Task::none()
    }

    /// Handle DismissExportResults message
    pub fn handle_dismiss_export_results(&mut self) -> Task<Message> {
        self.export_state.phase = ExportPhase::SelectDevice;
        self.export_state.show_results = false;
        self.export_state.is_open = false;
        Task::none()
    }

    /// Trigger USB export after LUFS analysis completes
    ///
    /// Called from reanalysis completion handler when pending_lufs_analysis is set
    pub fn trigger_usb_export_after_lufs(&mut self) {
        self.start_planned_export();
    }

    /// Trigger background sync plan computation for USB export
    ///
    /// This is called automatically when device or playlist selection changes.
    /// The sync plan is computed in the background and stored in export_state.sync_plan.
    pub fn trigger_sync_plan_computation(&mut self) {
        // Only compute if we have a device selected and playlists selected
        if self.export_state.selected_playlists.is_empty() {
            self.export_state.discard_sync_plan();
            return;
        }

        if let Some(idx) = self.export_state.selected_device {
            if let Some(device) = self.export_state.devices.get(idx) {
                // Only compute if device is mounted
                if device.mount_point.is_some() {
                    let playlists: Vec<NodeId> = self.export_state.selected_playlists.iter().cloned().collect();
                    let device_path = device.device_path.clone();
                    self.export_state.sync_plan_requested();
                    self.domain.build_usb_sync_plan(device_path, playlists);
                }
            }
        }
    }

    /// Build ExportableConfig from mesh-cue's Config
    fn build_export_config(&self) -> Option<ExportableConfig> {
        if self.export_state.export_config {
            Some(ExportableConfig {
                audio: ExportableAudioConfig {
                    global_bpm: self.domain.config().display.global_bpm,
                    phase_sync: true, // Default to true for mesh-cue
                    loudness: self.domain.config().analysis.loudness.clone(),
                },
                display: ExportableDisplayConfig {
                    default_loop_length_index: self.domain.config().display.default_loop_length_index_in_current_array(),
                    default_zoom_bars: self.domain.config().display.zoom_bars,
                    grid_bars: self.domain.config().display.grid_bars,
                    stem_color_palette: "natural".to_string(),
                },
                slicer: ExportableSlicerConfig {
                    buffer_bars: self.domain.config().slicer.validated_buffer_bars(),
                    presets: Vec::new(), // Presets handled separately
                },
            })
        } else {
            None
        }
    }
}
