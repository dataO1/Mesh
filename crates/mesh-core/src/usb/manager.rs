//! USB Manager - Background thread for all USB operations
//!
//! This module provides a non-blocking interface to USB operations.
//! All heavy work (device detection, mounting, file copying, hashing)
//! is performed in background threads.
//!
//! # Architecture
//!
//! ```text
//! UI Thread
//!     │
//!     │ UsbCommand (mpsc channel)
//!     ▼
//! Manager Thread
//!     ├── udev monitor (device events)
//!     ├── mount operations
//!     └── rayon pool (hashing, copying)
//!            │
//!            │ UsbMessage (mpsc channel)
//!            ▼
//!        UI Thread (via subscription)
//! ```

use super::detection::{enumerate_devices, monitor_devices_with_paused, DeviceEvent};
use super::mount::{init_collection_structure, refresh_device_info, set_filesystem_label};
use super::storage::{CachedTrackMetadata, UsbStorage};
use super::sync::{
    build_sync_plan, scan_local_collection, scan_usb_collection,
    CollectionState, SyncPlan,
};
use crate::db::DatabaseService;
use crate::export::{start_export, ExportProgress, ExportRequest};
use super::{ExportableConfig, UsbDevice, UsbError};
use crate::playlist::NodeId;

// Re-export for convenience
pub use super::message::{UsbCommand, UsbMessage};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Manages USB operations in a background thread
///
/// Create with `UsbManager::spawn()` and communicate via channels.
pub struct UsbManager {
    /// Send commands to the manager thread
    command_tx: Sender<UsbCommand>,
    /// Receive messages from the manager thread (wrapped for subscription use)
    message_rx: Arc<Mutex<Receiver<UsbMessage>>>,
    /// Handle to the manager thread (for shutdown)
    _thread_handle: JoinHandle<()>,
    /// Handle to the udev monitor thread
    _monitor_handle: JoinHandle<()>,
    /// Shared database service (optional - sync operations require it)
    /// Stored to keep Arc alive - actual usage is via clone passed to manager thread
    #[allow(dead_code)]
    db_service: Option<Arc<DatabaseService>>,
    /// When true, the monitor thread skips device enumeration polling
    monitor_paused: Arc<AtomicBool>,
    /// Set while a running or waiting export should stop
    cancel_export: Arc<AtomicBool>,
}

impl UsbManager {
    /// Spawn the USB manager background thread
    ///
    /// # Arguments
    /// * `db_service` - Optional shared database service for sync operations.
    ///                  If None, sync/export operations will fail gracefully.
    ///
    /// Returns a manager instance with channels for communication.
    pub fn spawn(db_service: Option<Arc<DatabaseService>>) -> Self {
        let (command_tx, command_rx) = channel::<UsbCommand>();
        let (message_tx, message_rx) = channel::<UsbMessage>();

        // Clone message_tx for the udev monitor thread
        let monitor_message_tx = message_tx.clone();

        // Pause flag: when true, monitor thread skips enumeration
        let monitor_paused = Arc::new(AtomicBool::new(true));
        let monitor_paused_clone = Arc::clone(&monitor_paused);

        let cancel_export = Arc::new(AtomicBool::new(false));
        let thread_cancel_export = Arc::clone(&cancel_export);

        // Clone db_service for the manager thread
        let thread_db_service = db_service.clone();

        // Spawn the main manager thread
        let thread_handle = thread::Builder::new()
            .name("usb-manager".to_string())
            .spawn(move || {
                manager_thread_main(command_rx, message_tx, thread_db_service, thread_cancel_export);
            })
            .expect("Failed to spawn USB manager thread");

        // Spawn the udev monitor thread
        let monitor_handle = thread::Builder::new()
            .name("usb-monitor".to_string())
            .spawn(move || {
                udev_monitor_thread(monitor_message_tx, monitor_paused_clone);
            })
            .expect("Failed to spawn USB monitor thread");

        Self {
            command_tx,
            message_rx: Arc::new(Mutex::new(message_rx)),
            _thread_handle: thread_handle,
            _monitor_handle: monitor_handle,
            db_service,
            monitor_paused,
            cancel_export,
        }
    }

    /// Send a command to the manager (non-blocking)
    pub fn send(&self, cmd: UsbCommand) -> Result<(), std::sync::mpsc::SendError<UsbCommand>> {
        // The manager thread is busy during an export and would see the command
        // only afterwards
        match cmd {
            UsbCommand::StartExport { .. } => self.cancel_export.store(false, Ordering::SeqCst),
            UsbCommand::CancelExport => self.cancel_export.store(true, Ordering::SeqCst),
            _ => {}
        }
        self.command_tx.send(cmd)
    }

    /// Try to receive a message (non-blocking)
    pub fn try_recv(&self) -> Option<UsbMessage> {
        self.message_rx.lock().ok().and_then(|rx| rx.try_recv().ok())
    }

    /// Get the message receiver for use with iced subscriptions
    ///
    /// Returns an Arc<Mutex<Receiver>> that can be passed to `mpsc_subscription`.
    /// This enables event-driven message handling in iced apps.
    pub fn message_receiver(&self) -> Arc<Mutex<Receiver<UsbMessage>>> {
        Arc::clone(&self.message_rx)
    }

    /// Request a device list refresh
    pub fn refresh_devices(&self) {
        let _ = self.send(UsbCommand::RefreshDevices);
    }

    /// Request mounting a device
    pub fn mount(&self, device_path: PathBuf) {
        let _ = self.send(UsbCommand::Mount { device_path });
    }

    /// Request unmounting a device
    pub fn unmount(&self, device_path: PathBuf) {
        let _ = self.send(UsbCommand::Unmount { device_path });
    }

    /// Shutdown the manager
    pub fn shutdown(&self) {
        let _ = self.send(UsbCommand::Shutdown);
    }

    /// Pause or resume USB device monitoring
    ///
    /// When paused, the monitor thread stops polling for device changes,
    /// eliminating unnecessary sysfs/D-Bus reads when the export modal is closed.
    pub fn set_monitor_paused(&self, paused: bool) {
        self.monitor_paused.store(paused, Ordering::Relaxed);
        log::debug!("USB monitor {}", if paused { "paused" } else { "resumed" });
    }
}

/// Main manager thread function
fn manager_thread_main(
    command_rx: Receiver<UsbCommand>,
    message_tx: Sender<UsbMessage>,
    db_service: Option<Arc<DatabaseService>>,
    cancel_export: Arc<AtomicBool>,
) {
    log::info!("USB manager thread started");

    // Track known devices
    let mut devices: HashMap<PathBuf, UsbDevice> = HashMap::new();

    // Initial device enumeration
    if let Ok(initial_devices) = enumerate_devices() {
        for device in initial_devices {
            devices.insert(device.device_path.clone(), device);
        }
        let device_list: Vec<UsbDevice> = devices.values().cloned().collect();
        let _ = message_tx.send(UsbMessage::DevicesRefreshed(device_list));
    }

    loop {
        // Wait for commands with timeout (allows periodic tasks)
        match command_rx.recv_timeout(Duration::from_millis(100)) {
            Ok(command) => {
                match command {
                    UsbCommand::RefreshDevices => {
                        handle_refresh_devices(&mut devices, &message_tx);
                    }

                    UsbCommand::Mount { device_path } => {
                        handle_mount(&mut devices, &device_path, &message_tx);
                    }

                    UsbCommand::Unmount { device_path } => {
                        handle_unmount(&mut devices, &device_path, &message_tx);
                    }

                    UsbCommand::ScanPlaylists { device_path } => {
                        handle_scan_playlists(&devices, &device_path, &message_tx);
                    }

                    UsbCommand::BuildSyncPlan {
                        device_path,
                        playlists,
                    } => {
                        handle_build_sync_plan(
                            &devices,
                            &device_path,
                            &playlists,
                            db_service.as_ref(),
                            &message_tx,
                        );
                    }

                    UsbCommand::StartExport {
                        device_path,
                        plan,
                        include_config,
                        config,
                        device_label,
                    } => {
                        handle_start_export(
                            &devices,
                            &device_path,
                            plan,
                            include_config,
                            config,
                            device_label,
                            &message_tx,
                            db_service.as_ref(),
                            &cancel_export,
                        );
                    }

                    UsbCommand::PreloadMetadata { device_path } => {
                        // Find the device and get mount point
                        if let Some(device) = devices.get(&device_path) {
                            if let Some(mount_point) = &device.mount_point {
                                let tracks_dir = mount_point.join("mesh-collection").join("tracks");
                                let tx = message_tx.clone();
                                let dp = device_path.clone();

                                // Spawn background thread for preloading
                                thread::spawn(move || {
                                    handle_preload_metadata(tracks_dir, dp, tx);
                                });
                            }
                        }
                    }

                    UsbCommand::CancelExport => {
                        // `send` has already told the export, which answers
                        // itself. It is over by the time this arrives here.
                    }

                    UsbCommand::Shutdown => {
                        log::info!("USB manager shutting down");
                        let _ = message_tx.send(UsbMessage::Shutdown);
                        break;
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Periodic tasks can go here (e.g., refresh device info)
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                log::info!("USB manager command channel disconnected");
                break;
            }
        }
    }

    log::info!("USB manager thread exiting");
}

/// Handle device refresh command
fn handle_refresh_devices(
    devices: &mut HashMap<PathBuf, UsbDevice>,
    message_tx: &Sender<UsbMessage>,
) {
    match enumerate_devices() {
        Ok(new_devices) => {
            devices.clear();
            for device in new_devices {
                devices.insert(device.device_path.clone(), device);
            }
            let device_list: Vec<UsbDevice> = devices.values().cloned().collect();
            let _ = message_tx.send(UsbMessage::DevicesRefreshed(device_list));
        }
        Err(e) => {
            log::error!("Failed to enumerate devices: {}", e);
        }
    }
}

/// Handle mount command
///
/// On cross-platform, we rely on OS auto-mount. This just refreshes device info
/// to check if the device is currently mounted.
fn handle_mount(
    devices: &mut HashMap<PathBuf, UsbDevice>,
    device_path: &PathBuf,
    message_tx: &Sender<UsbMessage>,
) {
    let _ = message_tx.send(UsbMessage::MountStarted {
        device_path: device_path.clone(),
    });

    let device = match devices.get(device_path) {
        Some(d) => d.clone(),
        None => {
            let _ = message_tx.send(UsbMessage::MountComplete {
                result: Err(UsbError::DeviceNotFound(device_path.display().to_string())),
            });
            return;
        }
    };

    // Refresh device info - if OS has auto-mounted, we'll see it
    let refreshed = refresh_device_info(&device);
    if refreshed.mount_point.is_some() {
        devices.insert(device_path.clone(), refreshed.clone());
        let _ = message_tx.send(UsbMessage::MountComplete {
            result: Ok(refreshed),
        });
    } else {
        let _ = message_tx.send(UsbMessage::MountComplete {
            result: Err(UsbError::MountFailed(
                "Device not mounted. Please ensure the device is connected and mounted by your operating system.".to_string()
            )),
        });
    }
}

/// Handle unmount command
///
/// Afterwards the stick can be unplugged. If that fails, it stays in the list.
fn handle_unmount(
    devices: &mut HashMap<PathBuf, UsbDevice>,
    device_path: &PathBuf,
    message_tx: &Sender<UsbMessage>,
) {
    let result = match devices.get(device_path) {
        None => Err(UsbError::DeviceNotFound(device_path.display().to_string())),
        Some(device) => {
            // An open database keeps the stick busy
            if let Some(root) = device.collection_root() {
                super::cache::clear_usb_database(&root);
            }
            super::eject::eject(device.mount_point.as_ref().unwrap_or(device_path))
        }
    };
    if result.is_ok() {
        devices.remove(device_path);
    }
    let _ = message_tx.send(UsbMessage::UnmountComplete { device_path: device_path.clone(), result });
}

/// Handle playlist scan command
fn handle_scan_playlists(
    devices: &HashMap<PathBuf, UsbDevice>,
    device_path: &PathBuf,
    message_tx: &Sender<UsbMessage>,
) {
    let _ = message_tx.send(UsbMessage::PlaylistScanStarted {
        device_path: device_path.clone(),
    });

    let device = match devices.get(device_path) {
        Some(d) => d.clone(),
        None => {
            log::error!("Device not found for playlist scan: {}", device_path.display());
            return;
        }
    };

    // Create storage and scan
    match UsbStorage::for_browsing(device) {
        Ok(storage) => {
            let tree_nodes = storage.all_nodes().clone();
            let config = storage.load_config();
            let _ = message_tx.send(UsbMessage::PlaylistScanComplete {
                device_path: device_path.clone(),
                tree_nodes,
                config,
            });
        }
        Err(e) => {
            log::error!("Failed to scan playlists: {}", e);
        }
    }
}

/// Handle sync plan building
///
/// Scans both local and USB collections, then computes the minimal diff.
/// Uses parallel hashing for performance.
fn handle_build_sync_plan(
    devices: &HashMap<PathBuf, UsbDevice>,
    device_path: &PathBuf,
    playlists: &[NodeId],
    db_service: Option<&Arc<DatabaseService>>,
    message_tx: &Sender<UsbMessage>,
) {
    let _ = message_tx.send(UsbMessage::SyncPlanStarted);

    let device = match devices.get(device_path) {
        Some(d) => d.clone(),
        None => {
            let _ = message_tx.send(UsbMessage::SyncPlanFailed(UsbError::DeviceNotFound(
                device_path.display().to_string(),
            )));
            return;
        }
    };

    // Ensure we have a database service
    let db_service = match db_service {
        Some(s) => s,
        None => {
            let _ = message_tx.send(UsbMessage::SyncPlanFailed(UsbError::IoError(
                "Database service not available for sync".to_string()
            )));
            return;
        }
    };

    // Extract playlist names from NodeIds (e.g., "playlists/My Set" -> "My Set")
    let playlist_names: Vec<String> = playlists
        .iter()
        .filter_map(|id| {
            if id.is_in_playlists() {
                Some(
                    id.as_str()
                        .strip_prefix("playlists/")
                        .unwrap_or(id.as_str())
                        .to_string(),
                )
            } else {
                None
            }
        })
        .collect();

    // Progress callback for local scanning
    let tx_local = message_tx.clone();
    let local_progress: super::sync::ProgressCallback =
        Box::new(move |current: usize, total: usize| {
            let _ = tx_local.send(UsbMessage::SyncPlanProgress {
                files_scanned: current,
                total_files: total,
            });
        });

    // Scan local collection from database (reads playlist membership from DB)
    let local_state = match scan_local_collection(db_service, &playlist_names, Some(local_progress)) {
        Ok(state) => state,
        Err(e) => {
            let _ = message_tx.send(UsbMessage::SyncPlanFailed(UsbError::IoError(e.to_string())));
            return;
        }
    };

    // Scan USB collection if it exists
    let usb_state = if let Some(usb_root) = device.collection_root() {
        if usb_root.exists() {
            // Progress callback for USB scanning
            let tx_usb = message_tx.clone();
            let usb_progress: super::sync::ProgressCallback =
                Box::new(move |current: usize, total: usize| {
                    let _ = tx_usb.send(UsbMessage::SyncPlanProgress {
                        files_scanned: current,
                        total_files: total,
                    });
                });

            match scan_usb_collection(&usb_root, Some(usb_progress)) {
                Ok(state) => state,
                Err(e) => {
                    // Not the same as empty: that would copy everything again
                    let _ = message_tx.send(UsbMessage::SyncPlanFailed(e));
                    return;
                }
            }
        } else {
            CollectionState { database_unusable: true, ..Default::default() }
        }
    } else {
        let _ = message_tx.send(UsbMessage::SyncPlanFailed(UsbError::MountFailed("Device not mounted".to_string())));
        return;
    };

    // Build the sync plan by comparing states
    let plan = build_sync_plan(&local_state, &usb_state);
    let _ = message_tx.send(UsbMessage::SyncPlanReady(plan));
}

/// Handle export start
///
/// Runs until the export is over. Sends exactly one of `ExportComplete`,
/// `ExportError` and `ExportCancelled`.
#[allow(clippy::too_many_arguments)]
fn handle_start_export(
    devices: &HashMap<PathBuf, UsbDevice>,
    device_path: &PathBuf,
    plan: SyncPlan,
    include_config: bool,
    config: Option<ExportableConfig>,
    device_label: Option<String>,
    message_tx: &Sender<UsbMessage>,
    local_db: Option<&Arc<DatabaseService>>,
    cancel: &Arc<AtomicBool>,
) {
    let result = devices
        .get(device_path)
        .ok_or_else(|| UsbError::DeviceNotFound(device_path.display().to_string()))
        .and_then(|device| {
            // What is known about the device may be old
            let device = refresh_device_info(device);
            if device.mount_point.is_none() {
                return Err(UsbError::DeviceDisconnected);
            }
            let local_db = local_db
                .ok_or_else(|| UsbError::IoError("Database service not available for export".to_string()))?;
            let usb_root = init_collection_structure(&device)?;
            if let Some(label) = device_label.filter(|label| !label.is_empty()) {
                set_label(&device, &label);
            }
            Ok(ExportRequest {
                plan,
                local_db: Arc::clone(local_db),
                usb_root,
                config: config.filter(|_| include_config),
                available_bytes: Some(device.available_bytes),
            })
        });
    match result {
        Ok(request) => forward_progress(start_export(request, Arc::clone(cancel)), message_tx),
        Err(e) => {
            let _ = message_tx.send(UsbMessage::ExportError(e));
        }
    }
}

/// Rename the stick. Not important enough to stop an export.
fn set_label(device: &UsbDevice, label: &str) {
    let Some(mount_point) = &device.mount_point else { return };
    match set_filesystem_label(mount_point, label, device.filesystem) {
        Ok(()) => log::info!("[export] Set filesystem label to '{}'", label),
        Err(e) => log::warn!("[export] Failed to set filesystem label: {}", e),
    }
}

/// Pass the progress of an export on to the UI, until it is over
fn forward_progress(progress_rx: Receiver<ExportProgress>, message_tx: &Sender<UsbMessage>) {
    for progress in progress_rx {
        let last = progress.is_terminal();
        let message = match progress {
            ExportProgress::Started { total_tracks, total_bytes } => {
                UsbMessage::ExportStarted { total_tracks, total_bytes }
            }
            ExportProgress::TrackStarted { filename, track_index } => {
                UsbMessage::ExportTrackStarted { filename, track_index }
            }
            ExportProgress::TrackComplete { filename, track_index, total_tracks, bytes_complete, total_bytes } => {
                UsbMessage::ExportTrackComplete { filename, track_index, total_tracks, bytes_complete, total_bytes }
            }
            ExportProgress::TrackFailed { filename, track_index, error } => {
                UsbMessage::ExportTrackFailed { filename, track_index, error }
            }
            ExportProgress::Complete { duration, tracks_exported, tracks_updated, failed_files } => {
                UsbMessage::ExportComplete { duration, tracks_exported, tracks_updated, failed_files }
            }
            ExportProgress::Cancelled => UsbMessage::ExportCancelled,
            ExportProgress::Failed(e) => UsbMessage::ExportError(e),
            ExportProgress::UpdatingDatabase { completed, total } => {
                UsbMessage::ExportUpdatingDatabase { completed, total }
            }
            ExportProgress::PresetsCopied => UsbMessage::ExportPresetsCopied,
            ExportProgress::Finalizing => UsbMessage::ExportFinalizing,
        };
        // Even if nobody listens any more, the export has to be waited for
        let _ = message_tx.send(message);
        if last {
            return;
        }
    }
    let _ = message_tx.send(UsbMessage::ExportError(UsbError::IoError(
        "The export stopped without a result, see the log".to_string(),
    )));
}

/// Handle preload metadata command (runs in background thread)
fn handle_preload_metadata(tracks_dir: PathBuf, device_path: PathBuf, tx: Sender<UsbMessage>) {
    use crate::db::{TrackQuery, CuePointQuery};
    use super::cache::get_or_open_usb_database;

    log::info!(
        "Preloading track metadata from {}",
        tracks_dir.display()
    );

    // Read metadata from USB's mesh.db (WAV files no longer contain metadata)
    let collection_root = device_path.join("mesh-collection");
    let mut metadata = HashMap::new();

    // Get or open database from centralized cache
    let db_service = match get_or_open_usb_database(&collection_root) {
        Some(db) => db,
        None => {
            log::warn!("Failed to open USB database at {:?}", collection_root);
            let _ = tx.send(UsbMessage::MetadataPreloaded {
                device_path,
                metadata,
            });
            return;
        }
    };

    // Get all tracks from USB database
    if let Ok(tracks) = TrackQuery::get_all(db_service.db()) {
        let total = tracks.len();

        for (i, track) in tracks.iter().enumerate() {
            // Extract filename from path
            let filename = std::path::Path::new(&track.path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            // Get cue point count for this track
            let cue_count = CuePointQuery::get_for_track(db_service.db(), track.id)
                .map(|cues| cues.len() as u8)
                .unwrap_or(0);

            let cached = CachedTrackMetadata {
                artist: track.artist.clone(),
                bpm: track.bpm,
                key: track.key.clone(),
                duration_seconds: Some(track.duration_seconds),
                cue_count,
                lufs: track.lufs,
            };
            metadata.insert(filename.to_string(), cached);

            // Send progress every 10 tracks (avoid flooding messages)
            if i % 10 == 0 || i == total - 1 {
                let _ = tx.send(UsbMessage::MetadataPreloadProgress {
                    device_path: device_path.clone(),
                    loaded: i + 1,
                    total,
                });
            }
        }

        log::info!(
            "Preloaded metadata for {} tracks from USB database",
            metadata.len()
        );
    } else {
        log::warn!("Failed to read tracks from USB database");
    }

    log::info!(
        "Preloaded metadata for {} tracks from {}",
        metadata.len(),
        device_path.display()
    );

    // Send completion message with all metadata
    let _ = tx.send(UsbMessage::MetadataPreloaded {
        device_path,
        metadata,
    });
}

/// udev monitor thread function
fn udev_monitor_thread(message_tx: Sender<UsbMessage>, paused: Arc<AtomicBool>) {
    log::info!("USB udev monitor thread started (paused by default)");

    let result = monitor_devices_with_paused(Duration::from_secs(2), &paused, &mut |event| {
        match event {
            DeviceEvent::Added(device) => {
                let _ = message_tx.send(UsbMessage::DeviceConnected(device));
            }
            DeviceEvent::Removed(path) => {
                let _ = message_tx.send(UsbMessage::DeviceDisconnected { device_path: path });
            }
        }
    });

    if let Err(e) = result {
        log::error!("udev monitor error: {}", e);
    }

    log::info!("USB udev monitor thread exiting");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manager_spawn() {
        // Just test that we can spawn without panicking
        // Actual functionality requires USB hardware
        // Pass None for db_service - sync operations won't work but basic USB ops will
        let _manager = UsbManager::spawn(None);
        // Manager will be dropped and threads will be detached
    }

    #[test]
    fn cancel_reaches_a_running_export_at_once() {
        let manager = UsbManager::spawn(None);
        let cancelled = || manager.cancel_export.load(Ordering::SeqCst);
        manager.send(UsbCommand::CancelExport).unwrap();
        assert!(cancelled());
        let start = UsbCommand::StartExport {
            device_path: "/nowhere".into(),
            plan: SyncPlan::default(),
            include_config: false,
            config: None,
            device_label: None,
        };
        manager.send(start).unwrap();
        assert!(!cancelled(), "a new export is not cancelled by an old click");
    }

    #[test]
    fn ejecting_what_is_no_stick_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().to_path_buf();
        let device = UsbDevice {
            device_path: path.clone(),
            label: "stick".into(),
            mount_point: Some(path.clone()),
            filesystem: crate::usb::FilesystemType::ExFat,
            capacity_bytes: 0,
            available_bytes: 0,
            has_mesh_collection: false,
        };
        let mut devices = HashMap::new();
        let eject = |devices: &mut HashMap<_, _>| {
            let (tx, rx) = channel();
            handle_unmount(devices, &path, &tx);
            rx.recv().unwrap()
        };
        let message = eject(&mut devices);
        assert!(matches!(message, UsbMessage::UnmountComplete { result: Err(UsbError::DeviceNotFound(_)), .. }), "{message:?}");
        devices.insert(path.clone(), device);
        let message = eject(&mut devices);
        assert!(matches!(message, UsbMessage::UnmountComplete { result: Err(UsbError::UnmountFailed(_)), .. }), "{message:?}");
        assert!(devices.contains_key(&path), "it can be tried again");
    }

    fn export_to(devices: &HashMap<PathBuf, UsbDevice>, path: &str) -> Vec<UsbMessage> {
        let (tx, rx) = channel();
        handle_start_export(devices, &path.into(), SyncPlan::default(), false, None, None, &tx, None, &Default::default());
        drop(tx);
        rx.iter().collect()
    }

    #[test]
    fn a_missing_stick_is_an_error() {
        let messages = export_to(&HashMap::new(), "/nowhere");
        assert!(matches!(messages[..], [UsbMessage::ExportError(UsbError::DeviceNotFound(_))]), "{messages:?}");

        // Known from before, but pulled since
        let device = UsbDevice {
            device_path: "/nowhere".into(),
            label: "stick".into(),
            mount_point: Some("/nowhere".into()),
            filesystem: super::super::FilesystemType::ExFat,
            capacity_bytes: 0,
            available_bytes: u64::MAX,
            has_mesh_collection: true,
        };
        let messages = export_to(&HashMap::from([("/nowhere".into(), device)]), "/nowhere");
        assert!(matches!(messages[..], [UsbMessage::ExportError(UsbError::DeviceDisconnected)]), "{messages:?}");
    }

    #[test]
    fn an_export_that_dies_is_an_error() {
        let (progress, progress_rx) = channel();
        let (tx, rx) = channel();
        progress.send(ExportProgress::PresetsCopied).unwrap();
        drop(progress);
        forward_progress(progress_rx, &tx);
        drop(tx);
        let messages: Vec<_> = rx.iter().collect();
        assert!(matches!(messages[..], [UsbMessage::ExportPresetsCopied, UsbMessage::ExportError(_)]), "{messages:?}");
    }

    #[test]
    fn a_failed_export_is_not_reported_as_complete() {
        for (last, is_error) in [
            (ExportProgress::Failed(UsbError::DeviceDisconnected), true),
            (ExportProgress::Cancelled, false),
        ] {
            let (progress, progress_rx) = channel();
            let (tx, rx) = channel();
            progress.send(last).unwrap();
            forward_progress(progress_rx, &tx);
            drop(tx);
            let messages: Vec<_> = rx.iter().collect();
            assert_eq!(messages.len(), 1);
            assert_eq!(messages[0].is_error(), is_error);
            assert!(!matches!(messages[0], UsbMessage::ExportComplete { .. }));
        }
    }
}
