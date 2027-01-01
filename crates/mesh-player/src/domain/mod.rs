//! Domain layer for mesh-player
//!
//! This module orchestrates all services and manages application state.
//! It provides a clean separation between:
//! - **UI Layer**: Display and user input only
//! - **Domain Layer**: Business logic, service orchestration, state management
//! - **Service Layer**: Low-level services (database, audio engine, USB)
//!
//! ## Key Responsibilities
//!
//! - Manages active storage source (local vs USB)
//! - Loads track metadata from the correct database
//! - Coordinates track loading with the TrackLoader
//! - Forwards commands to the audio engine
//! - Owns services: CommandSender, TrackLoader, UsbManager
//!
//! ## Usage
//!
//! ```ignore
//! // UI calls domain methods instead of accessing services directly
//! domain.load_track_to_deck(0, &path);
//! domain.set_active_storage(StorageSource::Usb { index: 0 });
//! domain.toggle_play(deck);
//! ```

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::Receiver;

use basedrop::Shared;
use mesh_core::audio_file::{LoadedTrack, StemBuffers, TrackMetadata};
use mesh_core::config::LoudnessConfig;
use mesh_core::db::DatabaseService;
use mesh_core::engine::{EngineCommand, LinkedStemData, PreparedTrack, SlicerPreset};
use mesh_core::loader::LinkedStemResultReceiver;
use mesh_core::types::{Stem, StereoBuffer};
use mesh_core::usb::{get_or_open_usb_database, UsbCommand, UsbManager, UsbMessage};
use mesh_widgets::{CueMarker, OverviewState, ZoomedState, CUE_COLORS};

use crate::audio::CommandSender;
use crate::loader::{TrackLoader, TrackLoadResultReceiver};

/// Data returned from skeleton creation for immediate UI application.
///
/// Contains everything the UI needs to display the track skeleton (beat markers,
/// cue markers, track info) while audio loads in the background.
pub struct SkeletonTrackData {
    pub prepared: PreparedTrack,
    pub overview_state: OverviewState,
    pub zoomed_state: ZoomedState,
    pub stems: Shared<StemBuffers>,
    pub duration_samples: usize,
    pub lufs: Option<f32>,
}

/// Type alias for USB message receiver
pub type UsbMessageReceiver = Arc<Mutex<Receiver<UsbMessage>>>;

/// Active storage source for track browsing and loading
#[derive(Clone)]
pub enum StorageSource {
    /// Local collection (default)
    Local,
    /// USB storage with its own database
    Usb {
        /// USB device index
        index: usize,
        /// Path to USB collection root
        path: PathBuf,
        /// Database service for this USB
        db: Arc<DatabaseService>,
    },
}

impl std::fmt::Debug for StorageSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Local => write!(f, "Local"),
            Self::Usb { index, path, .. } => {
                f.debug_struct("Usb")
                    .field("index", index)
                    .field("path", path)
                    .finish_non_exhaustive()
            }
        }
    }
}

impl Default for StorageSource {
    fn default() -> Self {
        Self::Local
    }
}

/// Domain layer that orchestrates all services
///
/// This struct manages the interaction between different services
/// and ensures the correct database is used for each operation.
pub struct MeshDomain {
    /// Local database service (always available)
    local_db: Arc<DatabaseService>,

    /// Currently active storage source
    active_storage: StorageSource,

    /// Local collection path
    local_collection_path: PathBuf,

    // =========================================================================
    // Services (moved from MeshApp)
    // =========================================================================

    /// Command sender for lock-free communication with audio engine
    /// Uses an SPSC ringbuffer - no mutex, no dropouts, guaranteed delivery
    command_sender: Option<CommandSender>,

    /// Background track loader (avoids blocking UI/audio during loads)
    track_loader: TrackLoader,

    /// USB manager for device detection and browsing
    usb_manager: UsbManager,

    /// Linked stem result receiver (engine owns the loader, we receive results)
    linked_stem_receiver: Option<LinkedStemResultReceiver>,

    // =========================================================================
    // Domain State (caches and computed values)
    // =========================================================================

    /// Stem buffers for waveform recomputation (Shared for RT-safe deallocation)
    deck_stems: [Option<Shared<StemBuffers>>; 4],

    /// Linked stem buffers per deck per stem [deck_idx][stem_idx]
    /// Used for zoomed waveform visualization of active linked stems
    deck_linked_stems: [[Option<Shared<StereoBuffer>>; 4]; 4],

    /// Track LUFS per deck (cached from TrackLoaded for LinkedStemLoaded)
    /// Used to avoid race conditions when passing host_lufs to LinkStem command
    track_lufs_per_deck: [Option<f32>; 4],

    /// Global BPM (cached for UI display; authoritative value is in audio engine)
    global_bpm: f64,
}

impl MeshDomain {
    /// Create a new domain layer with all services
    ///
    /// # Arguments
    /// * `local_db` - Database service for local collection
    /// * `local_collection_path` - Path to local collection root
    /// * `command_sender` - Lock-free command channel for engine control (None for offline mode)
    /// * `linked_stem_receiver` - Receiver for linked stem load results (engine owns the loader)
    /// * `sample_rate` - Audio system's sample rate for track loading
    /// * `initial_global_bpm` - Initial global BPM from config
    pub fn new(
        local_db: Arc<DatabaseService>,
        local_collection_path: PathBuf,
        command_sender: Option<CommandSender>,
        linked_stem_receiver: Option<LinkedStemResultReceiver>,
        sample_rate: u32,
        initial_global_bpm: f64,
        buffer_pool: Option<Arc<mesh_core::buffer_pool::StemBufferPool>>,
    ) -> Self {
        Self {
            local_db: local_db.clone(),
            active_storage: StorageSource::Local,
            local_collection_path,
            // Services
            command_sender,
            track_loader: TrackLoader::spawn(sample_rate, buffer_pool),
            usb_manager: UsbManager::spawn(Some(local_db)),
            linked_stem_receiver,
            // Domain state
            deck_stems: [None, None, None, None],
            deck_linked_stems: std::array::from_fn(|_| [None, None, None, None]),
            track_lufs_per_deck: [None, None, None, None],
            global_bpm: initial_global_bpm,
        }
    }

    // =========================================================================
    // Storage Management
    // =========================================================================

    /// Get the currently active storage source
    pub fn active_storage(&self) -> &StorageSource {
        &self.active_storage
    }

    /// Set the active storage source
    ///
    /// This determines which database is used for metadata lookups.
    pub fn set_active_storage(&mut self, source: StorageSource) {
        log::info!("Domain: Switching storage to {:?}", match &source {
            StorageSource::Local => "Local".to_string(),
            StorageSource::Usb { index, path, .. } => format!("USB {} at {:?}", index, path),
        });
        self.active_storage = source;
    }

    /// Switch to local storage
    pub fn switch_to_local(&mut self) {
        self.set_active_storage(StorageSource::Local);
    }

    /// Switch to USB storage
    ///
    /// Uses the centralized USB database cache - the database is typically already
    /// cached from UsbManager's preload when the device was mounted.
    pub fn switch_to_usb(&mut self, index: usize, usb_collection_path: &Path) -> Result<(), String> {
        // Skip if already pointing at the same USB stick
        if let StorageSource::Usb { path: ref current, .. } = self.active_storage {
            if current == usb_collection_path {
                return Ok(());
            }
        }

        // Get cached database or open if not cached yet
        let db = get_or_open_usb_database(usb_collection_path)
            .ok_or_else(|| format!("Failed to open USB database at {:?}", usb_collection_path))?;

        self.set_active_storage(StorageSource::Usb {
            index,
            path: usb_collection_path.to_path_buf(),
            db,
        });

        Ok(())
    }

    /// Get the active database service
    ///
    /// Returns the database for the currently active storage source.
    pub fn active_db(&self) -> &DatabaseService {
        match &self.active_storage {
            StorageSource::Local => &self.local_db,
            StorageSource::Usb { db, .. } => db,
        }
    }

    /// Get the active database as an Arc (for async closures)
    pub fn active_db_arc(&self) -> Arc<DatabaseService> {
        match &self.active_storage {
            StorageSource::Local => self.local_db.clone(),
            StorageSource::Usb { db, .. } => db.clone(),
        }
    }

    /// Get the local database service
    pub fn local_db(&self) -> &DatabaseService {
        &self.local_db
    }

    /// Get local DB as an Arc (for async closures)
    pub fn local_db_arc(&self) -> Arc<DatabaseService> {
        self.local_db.clone()
    }

    /// Get the local collection path
    pub fn local_collection_path(&self) -> &Path {
        &self.local_collection_path
    }

    /// Get the active collection path
    pub fn active_collection_path(&self) -> &Path {
        match &self.active_storage {
            StorageSource::Local => &self.local_collection_path,
            StorageSource::Usb { path, .. } => path,
        }
    }

    // =========================================================================
    // Track Metadata
    // =========================================================================

    /// Load track metadata from the correct database for any path.
    ///
    /// Delegates to [`mesh_core::audio_file::resolve_track_metadata`], the
    /// single source of truth for path-aware DB resolution. Handles local
    /// paths, USB paths, cross-source suggestions, and multiple USB sticks
    /// transparently.
    ///
    /// Returns `None` only when metadata resolves to a default (no DB record).
    pub fn load_track_metadata(&self, path: &str) -> Option<TrackMetadata> {
        let p = std::path::Path::new(path);
        let metadata = mesh_core::audio_file::resolve_track_metadata(p, &self.local_db);
        // Return None when the resolver fell back to defaults (no BPM means
        // no DB record was found — real imported tracks always have BPM).
        if metadata.bpm.is_none() {
            None
        } else {
            Some(metadata)
        }
    }

    /// Load track metadata, falling back to defaults if not found
    pub fn load_track_metadata_or_default(&self, path: &str) -> TrackMetadata {
        let p = std::path::Path::new(path);
        mesh_core::audio_file::resolve_track_metadata(p, &self.local_db)
    }

    // =========================================================================
    // Storage Detection
    // =========================================================================

    /// Check if a path belongs to a USB storage
    pub fn is_usb_path(&self, path: &Path) -> bool {
        // USB paths typically start with /run/media or similar
        // This is a heuristic - UsbManager has more precise detection
        if let Some(path_str) = path.to_str() {
            path_str.starts_with("/run/media/")
                || path_str.starts_with("/media/")
                || path_str.starts_with("/mnt/")
        } else {
            false
        }
    }

    /// Check if currently browsing USB storage
    pub fn is_browsing_usb(&self) -> bool {
        matches!(self.active_storage, StorageSource::Usb { .. })
    }

    // =========================================================================
    // Service Accessors
    // =========================================================================

    /// Check if audio engine is connected
    pub fn is_audio_connected(&self) -> bool {
        self.command_sender.is_some()
    }

    /// Send a command to the audio engine with retry on queue-full
    ///
    /// Returns true if the command was sent, false if the engine is not connected
    /// or the command was dropped after exhausting retries.
    pub fn send_command(&mut self, command: EngineCommand) -> bool {
        if let Some(ref mut sender) = self.command_sender {
            Self::send_with_retry(sender, command)
        } else {
            false
        }
    }

    /// Send a command via a CommandSender with retry-on-full logic
    ///
    /// When the ring buffer is full (e.g. during a burst of
    /// settings), this retries with brief sleeps to let the audio
    /// thread drain the queue. The UI thread can tolerate a few milliseconds of
    /// delay; silently dropping commands cannot be tolerated.
    fn send_with_retry(sender: &mut CommandSender, command: EngineCommand) -> bool {
        match sender.send(command) {
            Ok(()) => true,
            Err(mut cmd) => {
                for _ in 0..50 {
                    std::thread::sleep(std::time::Duration::from_micros(100));
                    match sender.send(cmd) {
                        Ok(()) => return true,
                        Err(returned) => cmd = returned,
                    }
                }
                log::warn!("[COMMAND] Dropped engine command after 50 retries (queue full for >5ms)");
                false
            }
        }
    }

    /// Get the track loader's result receiver for subscriptions
    pub fn track_loader_result_receiver(&self) -> TrackLoadResultReceiver {
        self.track_loader.result_receiver()
    }

    /// Get the USB manager's message receiver for subscriptions
    pub fn usb_message_receiver(&self) -> UsbMessageReceiver {
        self.usb_manager.message_receiver()
    }

    /// Pause or resume USB device monitoring
    pub fn set_usb_monitor_paused(&self, paused: bool) {
        self.usb_manager.set_monitor_paused(paused);
    }

    /// Get the linked stem result receiver for subscriptions
    ///
    /// Returns None if audio engine is not connected (offline mode).
    pub fn linked_stem_result_receiver(&self) -> Option<&LinkedStemResultReceiver> {
        self.linked_stem_receiver.as_ref()
    }

    /// Send a command to the USB manager
    pub fn send_usb_command(&self, command: UsbCommand) -> Result<(), String> {
        self.usb_manager
            .send(command)
            .map_err(|e| format!("Failed to send USB command: {}", e))
    }

    // =========================================================================
    // Domain State Accessors
    // =========================================================================

    /// Get current global BPM
    pub fn global_bpm(&self) -> f64 {
        self.global_bpm
    }

    /// Set global BPM (updates cache, doesn't send to engine - caller handles that)
    pub fn set_global_bpm(&mut self, bpm: f64) {
        self.global_bpm = bpm;
    }

    /// Get deck stem buffers for waveform rendering
    pub fn deck_stems(&self) -> &[Option<Shared<StemBuffers>>; 4] {
        &self.deck_stems
    }

    /// Set deck stems (called when track is loaded)
    pub fn set_deck_stems(&mut self, deck: usize, stems: Option<Shared<StemBuffers>>) {
        if deck < 4 {
            self.deck_stems[deck] = stems;
        }
    }

    /// Get linked stem buffer for a specific deck and stem
    pub fn deck_linked_stem(&self, deck: usize, stem: usize) -> Option<&Shared<StereoBuffer>> {
        self.deck_linked_stems.get(deck)?.get(stem)?.as_ref()
    }

    /// Set linked stem buffer (called when linked stem is loaded)
    pub fn set_deck_linked_stem(&mut self, deck: usize, stem: usize, buffer: Option<Shared<StereoBuffer>>) {
        if deck < 4 && stem < 4 {
            self.deck_linked_stems[deck][stem] = buffer;
        }
    }

    /// Get track LUFS for a deck
    pub fn track_lufs(&self, deck: usize) -> Option<f32> {
        self.track_lufs_per_deck.get(deck).copied().flatten()
    }

    /// Set track LUFS (called when track is loaded)
    pub fn set_track_lufs(&mut self, deck: usize, lufs: Option<f32>) {
        if deck < 4 {
            self.track_lufs_per_deck[deck] = lufs;
        }
    }

    // =========================================================================
    // Track Loading (delegates to TrackLoader)
    // =========================================================================

    /// Request loading a track (non-blocking) — legacy path, bypasses skeleton.
    ///
    /// Uses the active database to load metadata, then sends to background loader.
    pub fn request_track_load(&mut self, deck_idx: usize, path: PathBuf, quality_level: u8, screen_width: u32) -> Result<(), String> {
        let metadata = self.load_track_metadata_or_default(path.to_str().unwrap_or_default());
        self.track_loader
            .load(deck_idx, path, metadata, quality_level, screen_width)
            .map_err(|e| format!("Failed to request track load: {}", e))
    }

    /// Create a skeleton track and start background audio loading.
    ///
    /// Returns instant skeleton data (empty stems, correct metadata) for immediate
    /// UI/engine application. The background loader will send PriorityReady and
    /// Complete results via the subscription channel.
    pub fn create_skeleton_and_load(
        &mut self,
        deck_idx: usize,
        path: PathBuf,
        quality_level: u8,
        screen_width: u32,
    ) -> Result<SkeletonTrackData, String> {
        let metadata = self.load_track_metadata_or_default(path.to_str().unwrap_or_default());
        let sample_rate = self.track_loader.sample_rate();
        let duration_seconds = metadata.duration_seconds.unwrap_or(0.0);
        let duration_samples = (duration_seconds * sample_rate as f64) as usize;

        // Skeleton stems: length 0, zero allocation
        let skeleton_stems = Shared::new(
            &mesh_core::engine::gc::gc_handle(),
            StemBuffers::with_length(0),
        );

        let lufs = metadata.lufs;
        let bpm = metadata.bpm.unwrap_or(120.0);

        // Build skeleton LoadedTrack with empty stems
        let skeleton_track = LoadedTrack {
            path: path.clone(),
            stems: skeleton_stems.clone(),
            metadata: metadata.clone(),
            duration_samples,
            duration_seconds,
        };
        let prepared = PreparedTrack::prepare(skeleton_track);

        // Build skeleton overview: beat markers + cue markers at correct positions
        let overview_state = OverviewState::from_metadata(&metadata, duration_samples as u64);

        // Build skeleton zoomed state
        let cue_markers: Vec<CueMarker> = metadata
            .cue_points
            .iter()
            .map(|cue| {
                let position = if duration_samples > 0 {
                    cue.sample_position as f64 / duration_samples as f64
                } else {
                    0.0
                };
                CueMarker {
                    position,
                    label: cue.label.clone(),
                    color: CUE_COLORS[(cue.index as usize) % 8],
                    index: cue.index,
                }
            })
            .collect();

        let mut zoomed_state = ZoomedState::from_metadata(
            bpm,
            metadata.beat_grid.beats.clone(),
            cue_markers,
        );
        zoomed_state.set_duration(duration_samples as u64);
        zoomed_state.set_drop_marker(metadata.drop_marker);

        // Send audio load request to background loader
        self.track_loader
            .load(deck_idx, path, metadata, quality_level, screen_width)
            .map_err(|e| format!("Failed to request track load: {}", e))?;

        Ok(SkeletonTrackData {
            prepared,
            overview_state,
            zoomed_state,
            stems: skeleton_stems,
            duration_samples,
            lufs,
        })
    }

    /// Upgrade stems on a loaded deck without resetting playback position.
    ///
    /// Used when streaming audio arrives (PriorityReady or Complete from loader).
    /// Updates both the domain's stem cache and the engine via UpgradeStems command.
    pub fn upgrade_loaded_stems(
        &mut self,
        deck: usize,
        stems: Shared<StemBuffers>,
        duration_samples: usize,
    ) {
        self.set_deck_stems(deck, Some(stems.clone()));
        self.send_command(EngineCommand::UpgradeStems {
            deck,
            stems,
            duration_samples,
        });
    }

    /// Update track loader's sample rate (if audio system rate changes)
    pub fn set_track_loader_sample_rate(&self, sample_rate: u32) {
        self.track_loader.set_sample_rate(sample_rate);
    }

    // =========================================================================
    // Deck Control - Playback
    // =========================================================================

    /// Toggle play/pause on a deck
    pub fn toggle_play(&mut self, deck: usize) {
        self.send_command(EngineCommand::TogglePlay { deck });
    }

    /// Start playback on a deck
    pub fn play(&mut self, deck: usize) {
        self.send_command(EngineCommand::Play { deck });
    }

    /// Pause playback on a deck
    pub fn pause(&mut self, deck: usize) {
        self.send_command(EngineCommand::Pause { deck });
    }

    /// Seek to a specific sample position
    pub fn seek(&mut self, deck: usize, position: usize) {
        self.send_command(EngineCommand::Seek { deck, position });
    }

    // =========================================================================
    // Deck Control - CDJ-Style Cueing
    // =========================================================================

    /// CDJ-style cue button press
    pub fn cue_press(&mut self, deck: usize) {
        self.send_command(EngineCommand::CuePress { deck });
    }

    /// CDJ-style cue button release
    pub fn cue_release(&mut self, deck: usize) {
        self.send_command(EngineCommand::CueRelease { deck });
    }

    /// Set cue point at current position
    pub fn set_cue_point(&mut self, deck: usize) {
        self.send_command(EngineCommand::SetCuePoint { deck });
    }

    // =========================================================================
    // Deck Control - Hot Cues
    // =========================================================================

    /// Hot cue button press (set/jump depending on state)
    pub fn hot_cue_press(&mut self, deck: usize, slot: usize) {
        self.send_command(EngineCommand::HotCuePress { deck, slot });
    }

    /// Hot cue button release
    pub fn hot_cue_release(&mut self, deck: usize) {
        self.send_command(EngineCommand::HotCueRelease { deck });
    }

    /// Clear a hot cue slot
    pub fn clear_hot_cue(&mut self, deck: usize, slot: usize) {
        self.send_command(EngineCommand::ClearHotCue { deck, slot });
    }

    // =========================================================================
    // Deck Control - Loop
    // =========================================================================

    /// Toggle loop on/off
    pub fn toggle_loop(&mut self, deck: usize) {
        self.send_command(EngineCommand::ToggleLoop { deck });
    }

    /// Adjust loop length (direction: positive = longer, negative = shorter)
    pub fn adjust_loop_length(&mut self, deck: usize, direction: i32) {
        self.send_command(EngineCommand::AdjustLoopLength { deck, direction });
    }

    /// Set loop length by index (0-6 maps to 0.25, 0.5, 1, 2, 4, 8, 16 beats)
    pub fn set_loop_length_index(&mut self, deck: usize, index: usize) {
        self.send_command(EngineCommand::SetLoopLengthIndex { deck, index });
    }

    /// Toggle slip mode
    pub fn toggle_slip(&mut self, deck: usize) {
        self.send_command(EngineCommand::ToggleSlip { deck });
    }

    // =========================================================================
    // Deck Control - Beat Jump
    // =========================================================================

    /// Jump forward by beat_jump_size beats
    pub fn beat_jump_forward(&mut self, deck: usize) {
        self.send_command(EngineCommand::BeatJumpForward { deck });
    }

    /// Jump backward by beat_jump_size beats
    pub fn beat_jump_backward(&mut self, deck: usize) {
        self.send_command(EngineCommand::BeatJumpBackward { deck });
    }

    // =========================================================================
    // Deck Control - Stem Control
    // =========================================================================

    /// Toggle mute for a stem
    pub fn toggle_stem_mute(&mut self, deck: usize, stem: Stem) {
        self.send_command(EngineCommand::ToggleStemMute { deck, stem });
    }

    /// Toggle solo for a stem
    pub fn toggle_stem_solo(&mut self, deck: usize, stem: Stem) {
        self.send_command(EngineCommand::ToggleStemSolo { deck, stem });
    }

    // =========================================================================
    // Deck Control - Key Matching
    // =========================================================================

    /// Enable/disable automatic key matching for a deck
    pub fn set_key_match_enabled(&mut self, deck: usize, enabled: bool) {
        self.send_command(EngineCommand::SetKeyMatchEnabled { deck, enabled });
    }

    // =========================================================================
    // Deck Control - Slicer
    // =========================================================================

    /// Enable/disable slicer for a stem on a deck
    pub fn set_slicer_enabled(&mut self, deck: usize, stem: Stem, enabled: bool) {
        self.send_command(EngineCommand::SetSlicerEnabled { deck, stem, enabled });
    }

    /// Unified slicer button action from UI
    pub fn slicer_button_action(&mut self, deck: usize, stem: Stem, button_idx: usize, shift_held: bool) {
        self.send_command(EngineCommand::SlicerButtonAction {
            deck,
            stem,
            button_idx,
            shift_held,
        });
    }

    /// Reset slicer queue to default order
    pub fn slicer_reset_queue(&mut self, deck: usize, stem: Stem) {
        self.send_command(EngineCommand::SlicerResetQueue { deck, stem });
    }

    // =========================================================================
    // Deck Control - Linked Stems
    // =========================================================================

    /// Toggle linked stem playback (mute/unmute)
    pub fn toggle_linked_stem(&mut self, deck: usize, stem: Stem) {
        self.send_command(EngineCommand::ToggleLinkedStem { deck, stem });
    }

    // =========================================================================
    // Mixer Controls
    // =========================================================================

    /// Set channel volume (0.0 - 1.0)
    pub fn set_volume(&mut self, deck: usize, volume: f32) {
        self.send_command(EngineCommand::SetVolume { deck, volume });
    }

    /// Enable/disable cue listen (headphone monitoring) for a deck
    pub fn set_cue_listen(&mut self, deck: usize, enabled: bool) {
        self.send_command(EngineCommand::SetCueListen { deck, enabled });
    }

    /// Set high EQ (-1.0 to 1.0, 0.0 = neutral)
    pub fn set_eq_hi(&mut self, deck: usize, value: f32) {
        self.send_command(EngineCommand::SetEqHi { deck, value });
    }

    /// Set mid EQ (-1.0 to 1.0, 0.0 = neutral)
    pub fn set_eq_mid(&mut self, deck: usize, value: f32) {
        self.send_command(EngineCommand::SetEqMid { deck, value });
    }

    /// Set low EQ (-1.0 to 1.0, 0.0 = neutral)
    pub fn set_eq_lo(&mut self, deck: usize, value: f32) {
        self.send_command(EngineCommand::SetEqLo { deck, value });
    }

    /// Set filter position (-1.0 to 1.0, 0.0 = bypass)
    pub fn set_filter(&mut self, deck: usize, value: f32) {
        self.send_command(EngineCommand::SetFilter { deck, value });
    }

    /// Set master output volume (0.0 - 1.0)
    pub fn set_master_volume(&mut self, volume: f32) {
        self.send_command(EngineCommand::SetMasterVolume { volume });
    }

    /// Set cue/master mix for headphone output (0.0 = cue only, 1.0 = master only)
    pub fn set_cue_mix(&mut self, mix: f32) {
        self.send_command(EngineCommand::SetCueMix { mix });
    }

    /// Set cue/headphone output volume (0.0 - 1.0)
    pub fn set_cue_volume(&mut self, volume: f32) {
        self.send_command(EngineCommand::SetCueVolume { volume });
    }

    /// Enable or disable auto-cue (routes low-volume decks to headphone output)
    pub fn set_auto_cue(&mut self, enabled: bool) {
        self.send_command(EngineCommand::SetAutoCue { enabled });
    }

    // =========================================================================
    // Global Controls
    // =========================================================================

    /// Set global BPM and send to audio engine
    pub fn set_global_bpm_with_engine(&mut self, bpm: f64) {
        self.global_bpm = bpm;
        self.send_command(EngineCommand::SetGlobalBpm(bpm));
    }

    // =========================================================================
    // Track Loading (to Audio Engine)
    // =========================================================================

    /// Apply a loaded track to a deck - handles all domain state updates
    ///
    /// This method encapsulates all domain-side logic when a track is loaded:
    /// 1. Stores stem buffers for waveform recomputation
    /// 2. Caches track LUFS for linked stem gain matching
    /// 3. Clears any linked stems from the previous track
    /// 4. Sends the prepared track to the audio engine
    ///
    /// The UI should call this after receiving TrackLoaded, then update its
    /// own display state (waveforms, deck views, etc.) separately.
    pub fn apply_loaded_track(
        &mut self,
        deck: usize,
        stems: Shared<StemBuffers>,
        track_lufs: Option<f32>,
        prepared: PreparedTrack,
    ) {
        // Store stem buffers for potential waveform recomputation
        self.set_deck_stems(deck, Some(stems));

        // Cache track LUFS for use in LinkedStemLoaded (avoids race conditions)
        self.set_track_lufs(deck, track_lufs);

        // Clear linked stems from previous track
        for stem_idx in 0..4 {
            self.set_deck_linked_stem(deck, stem_idx, None);
        }

        // Send prepared track to audio engine
        self.load_track_to_engine(deck, prepared);
    }

    /// Send a prepared track to the audio engine (low-level)
    ///
    /// Prefer using `apply_loaded_track()` which handles all domain state.
    /// This method is for cases where you need direct engine control.
    fn load_track_to_engine(&mut self, deck: usize, prepared: PreparedTrack) {
        self.send_command(EngineCommand::LoadTrack {
            deck,
            track: Box::new(prepared),
        });
    }

    // =========================================================================
    // Linked Stem Loading
    // =========================================================================

    /// Send linked stem data to the audio engine
    ///
    /// Called after the engine has loaded and aligned the linked stem.
    /// The LinkedStemData is boxed because it contains audio buffers.
    pub fn link_stem(&mut self, deck: usize, stem: Stem, linked_data: LinkedStemData, host_lufs: Option<f32>) {
        self.send_command(EngineCommand::LinkStem {
            deck,
            stem,
            linked_stem: Box::new(linked_data),
            host_lufs,
        });
    }

    /// Request loading a linked stem (processed by audio engine)
    ///
    /// The engine handles BPM-matching, alignment, and time-stretching.
    pub fn load_linked_stem(
        &mut self,
        deck: usize,
        stem_idx: usize,
        path: PathBuf,
        host_bpm: f64,
        host_drop_marker: u64,
        host_duration: u64,
        quality_level: u8,
    ) -> bool {
        self.send_command(EngineCommand::LoadLinkedStem(Box::new(
            mesh_core::engine::LoadLinkedStemRequest {
                deck,
                stem_idx,
                path,
                host_bpm,
                host_drop_marker,
                host_duration,
                quality_level,
            },
        )))
    }

    /// Set screen width on the engine (for BPM-aware peak resolution)
    pub fn set_screen_width(&mut self, width: u32) {
        self.send_command(EngineCommand::SetScreenWidth(width));
    }

    // =========================================================================
    // Settings / Configuration Commands
    // =========================================================================

    /// Enable/disable phase sync for beat matching
    pub fn set_phase_sync(&mut self, enabled: bool) {
        self.send_command(EngineCommand::SetPhaseSync(enabled));
    }

    /// Set loudness configuration (triggers recalculation for all decks)
    pub fn set_loudness_config(&mut self, config: LoudnessConfig) {
        self.send_command(EngineCommand::SetLoudnessConfig(config));
    }

    /// Set slicer buffer bars for a specific deck and stem
    pub fn set_slicer_buffer_bars(&mut self, deck: usize, stem: Stem, bars: u32) {
        self.send_command(EngineCommand::SetSlicerBufferBars { deck, stem, bars });
    }

    /// Apply slicer buffer bars to all decks and stems
    pub fn apply_slicer_buffer_bars_all(&mut self, bars: u32) {
        let stems = [Stem::Vocals, Stem::Drums, Stem::Bass, Stem::Other];
        for deck in 0..4 {
            for &stem in &stems {
                self.set_slicer_buffer_bars(deck, stem, bars);
            }
        }
    }

    /// Set slicer presets for all decks
    ///
    /// Presets are loaded from shared config and define per-stem patterns.
    pub fn set_slicer_presets(&mut self, presets: [SlicerPreset; 8]) {
        self.send_command(EngineCommand::SetSlicerPresets {
            presets: Box::new(presets),
        });
    }

    // =========================================================================
    // Engine Initialization
    // =========================================================================

    /// Initialize audio engine with configuration
    ///
    /// Called once after the domain is created to send initial settings
    /// to the audio engine. This includes BPM, phase sync, slicer presets,
    /// slicer buffer bars, and loudness config.
    pub fn initialize_engine(
        &mut self,
        global_bpm: f64,
        phase_sync: bool,
        slicer_presets: [SlicerPreset; 8],
        slicer_buffer_bars: u32,
        loudness_config: LoudnessConfig,
        screen_width: u32,
    ) {
        // Set initial global BPM (also updates domain state)
        self.set_global_bpm_with_engine(global_bpm);

        // Set initial phase sync
        self.set_phase_sync(phase_sync);

        // Set slicer presets
        self.set_slicer_presets(slicer_presets);

        // Set slicer buffer bars for all decks and stems
        self.apply_slicer_buffer_bars_all(slicer_buffer_bars);

        // Set loudness config
        self.set_loudness_config(loudness_config);

        // Set screen width for BPM-aware peak resolution
        self.set_screen_width(screen_width);
    }
}
