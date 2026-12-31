//! Application messages for mesh-player
//!
//! All message types that can be dispatched in the mesh-player application.

use std::sync::Arc;
use mesh_widgets::MultibandEditorMessage;

use crate::config::{AppFont, FontSize, KeyScoringModel, SuggestionDimension, SuggestionKeyFilter, SuggestionTransitionReach, WaveformAbstraction, WaveformLayout};
use crate::history::SuggestionContext;
use crate::suggestions::SplitSuggestions;
use super::collection_browser::CollectionBrowserMessage;
use super::deck_view::DeckMessage;
use mesh_widgets::keyboard::KeyboardMessage;
use super::network::NetworkMessage;
use super::system_update::SystemUpdateMessage;
use super::midi_learn::MidiLearnMessage;
use super::mixer_view::MixerMessage;
use super::state::{LinkedStemLoadedMsg, PresetLoadedMsg, TrackLoadedMsg};
use mesh_core::usb::UsbMessage;

/// Messages for set recording
#[derive(Debug, Clone)]
pub enum RecordingMessage {
    /// Recording event received from recording thread
    Event(mesh_core::recording::RecordingEvent),
}

/// Settings-related messages
#[derive(Debug, Clone)]
pub enum SettingsMessage {
    /// Open settings modal
    Open,
    /// Close settings modal
    Close,
    /// Update draft loop length index
    UpdateLoopLength(usize),
    /// Update draft zoom bars
    UpdateZoomBars(u32),
    /// Update draft grid bars
    UpdateGridBars(u32),
    /// Update draft theme (by name from theme.yaml)
    UpdateTheme(String),
    /// Update draft theme by index (for MIDI navigation — index into available theme names)
    UpdateThemeIndex(usize),
    /// Update draft phase sync setting
    UpdatePhaseSync(bool),
    /// Update draft auto-cue setting
    UpdateAutoCue(bool),
    /// Update draft slicer buffer bars
    UpdateSlicerBufferBars(u32),
    /// Update draft auto-gain enabled
    UpdateAutoGainEnabled(bool),
    /// Update draft target LUFS index
    UpdateTargetLufs(usize),
    /// Update draft show local collection
    UpdateShowLocalCollection(bool),
    /// Update draft persistent browse (keep browser visible while browse mode active)
    UpdatePersistentBrowse(bool),
    /// Update draft key scoring model
    UpdateKeyScoringModel(KeyScoringModel),
    /// Update draft waveform layout orientation
    UpdateWaveformLayout(WaveformLayout),
    /// Update draft waveform abstraction level
    UpdateWaveformAbstraction(WaveformAbstraction),
    /// Update draft UI font (requires restart)
    UpdateFont(AppFont),
    /// Update draft font size preset
    UpdateFontSize(FontSize),
    /// Update master device index
    UpdateMasterPair(usize),
    /// Update cue device index
    UpdateCuePair(usize),
    /// Refresh available audio devices
    RefreshAudioDevices,
    /// Update prerelease channel toggle (include RC/beta in OTA checks)
    UpdatePrereleaseChannel(bool),
    /// Toggle playlist split in suggestions (15 playlist + 15 global vs 30 any)
    UpdateSuggestionPlaylistSplit(bool),
    /// Toggle browser analytics panel (energy arc + similarity graph)
    UpdateShowBrowserAnalytics(bool),
    /// Assign a dimension to a suggestion slot (slot index, dimension).
    /// Choosing a dimension another slot has swaps the two slots.
    UpdateSuggestionSlot(usize, SuggestionDimension),
    /// Update transition reach (Tight/Medium/Open)
    UpdateSuggestionTransitionReach(SuggestionTransitionReach),
    /// Update harmonic filter strictness (Strict/Relaxed/Off)
    UpdateSuggestionKeyFilter(SuggestionKeyFilter),
    /// Toggle stem complement scoring in suggestions
    UpdateSuggestionStemComplement(bool),
    /// Show power off confirmation dialog (embedded only)
    PowerOffConfirm,
    /// Cancel power off (dismiss dialog)
    PowerOffCancel,
    /// Execute power off (confirmed)
    PowerOffExecute,
    /// Show set recording confirmation dialog
    RecordingConfirm,
    /// Cancel set recording dialog
    RecordingCancel,
    /// Execute set recording start/stop (confirmed)
    RecordingExecute,
    /// Save settings to disk
    Save,
    /// Settings save completed
    SaveComplete(Result<(), String>),
}

/// Messages that can be sent to the application
#[derive(Debug, Clone)]
pub enum Message {
    /// Frame-synced tick for atomic state sync (playheads, loops, stems, volume)
    Tick,
    /// Timer-driven LED feedback evaluation (~30Hz)
    UpdateLeds,
    /// Background track load completed
    TrackLoaded(TrackLoadedMsg),
    /// Background linked stem load completed
    LinkedStemLoaded(LinkedStemLoadedMsg),
    /// Background preset load completed (MultibandHost built on loader thread)
    PresetLoaded(PresetLoadedMsg),
    /// Deck-specific message
    Deck(usize, DeckMessage),
    /// Mixer message
    Mixer(MixerMessage),
    /// Collection browser message
    CollectionBrowser(CollectionBrowserMessage),
    /// Set global BPM
    SetGlobalBpm(f64),
    /// Load track to deck (deck_idx, path, optional suggestion context)
    LoadTrack(usize, String, Option<SuggestionContext>),
    /// Seek on a deck (deck_idx, normalized position 0.0-1.0)
    DeckSeek(usize, f64),
    /// Set zoom level on a deck (deck_idx, zoom in bars)
    DeckSetZoom(usize, u32),

    /// Settings modal message
    Settings(SettingsMessage),

    /// MIDI learn mode message
    MidiLearn(MidiLearnMessage),

    /// Multiband editor message
    Multiband(MultibandEditorMessage),

    /// USB manager message received
    Usb(UsbMessage),

    /// Plugin GUI polling tick (for parameter learning)
    PluginGuiTick,

    /// Select a global FX preset (applied to all decks)
    SelectGlobalFxPreset(Option<String>),
    /// Toggle the global FX preset picker dropdown
    ToggleGlobalFxPicker,
    /// Scroll through global FX preset list (from MIDI encoder)
    ScrollGlobalFx(i32),

    /// Smart suggestions query completed
    /// (number of the query, result)
    SuggestionsReady(u64, Arc<Result<SplitSuggestions, String>>),

    /// The engine started or stopped a deck, by any control or at the track's end
    DeckPlayState(mesh_core::engine::PlayStateChange),

    /// A relevant seed condition changed (play/pause, volume threshold, track load).
    /// Starts a debounced timer — only one pending at a time.
    ScheduleSuggestionRefresh,
    /// Debounce timer expired — compute active seeds and retrigger if changed.
    CheckSuggestionSeeds,
    /// Suggestion slot debounce timer expired — query if generation still matches.
    CheckSlotDebounce(u64),
    /// Silence timer for a deck expired (deck, silence generation) — re-check the active seeds.
    CheckSeedSilence(usize, u64),

    /// Hide the browser overlay (click-away backdrop)
    HideBrowserOverlay,

    /// On-screen keyboard message
    Keyboard(KeyboardMessage),

    /// Network management message (WiFi/LAN)
    Network(NetworkMessage),

    /// System update message (OTA)
    SystemUpdate(SystemUpdateMessage),

    /// Set recording message
    Recording(RecordingMessage),

    /// Monitor size detected at startup (for auto-sizing)
    GotMonitorSize(Option<iced::Size>),

    /// Periodic resource stats refresh (CPU%, GPU%, RAM)
    RefreshResourceStats,

    /// Rebuild the similarity graph from all connected sources (local + USB)
    RebuildGraph,

    /// Background t-SNE + clustering completed — graph data ready for display
    GraphDataReady(Arc<GraphData>),

    /// Background graph build returned no result (e.g. <10 PCA tracks at startup).
    /// Used to reset the `graph_building` guard so a later RebuildGraph (e.g. when
    /// a USB source comes online with PCA data) can actually run instead of being
    /// dropped at the guard.
    GraphBuildEmpty,
}

/// Graph layout data computed in the background at startup.
#[derive(Debug)]
pub struct GraphData {
    pub positions: std::collections::HashMap<i64, (f32, f32)>,
    pub clusters: std::collections::HashMap<i64, i32>,
    pub confidence: std::collections::HashMap<i64, f32>,
    pub colors: std::collections::HashMap<i32, [f32; 3]>,
    pub track_meta: std::collections::HashMap<i64, mesh_core::graph_compute::TrackMeta>,
}
