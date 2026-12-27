//! Deck - Individual track player with stems and multiband effects

use std::sync::atomic::{AtomicBool, AtomicI8, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use crate::audio_file::{LoadedTrack, StemBuffers};
use basedrop::Shared;
use crate::effect::{Effect, MultibandHost};
use crate::types::{
    DeckId, PlayState, Stem, StereoBuffer, TransportPosition,
    NUM_STEMS, SAMPLE_RATE,
};

use super::fx_chain::FxChain;
use super::head_filler::{FilledHead, HeadFiller, Moment};
use super::playback::{rise, Playback, Speed};
use super::timeline::{LinkedSource, Timeline};
use super::{LinkedStemAtomics, StemLink, MAX_BUFFER_SIZE};

/// Process-wide epoch for timestamp-based playhead interpolation.
/// Both audio thread and UI thread measure time relative to this instant,
/// enabling accurate cross-thread interpolation without shared Instant values.
/// Instant::now() uses clock_gettime(CLOCK_MONOTONIC) on Linux — vDSO, RT-safe.
pub static PROCESS_EPOCH: std::sync::LazyLock<std::time::Instant> =
    std::sync::LazyLock::new(std::time::Instant::now);

/// Number of hot cue slots per deck
pub const HOT_CUE_SLOTS: usize = 8;

/// Duration of stem mute/unmute fade in samples (50ms at 48kHz = 2400 samples).
/// Short enough to feel snappy, long enough to avoid transient clicks.
const STEM_FADE_SAMPLES: f32 = SAMPLE_RATE as f32 * 0.050;
/// Per-sample gain step for the stem mute fade (≈ 0.000417 at 48kHz/50ms).
const STEM_FADE_STEP: f32 = 1.0 / STEM_FADE_SAMPLES;

/// Fade at the start and end of a scratch (5 ms)
const SCRATCH_FADE: usize = 240;

/// Loop lengths available in beats (1/8 beat to 64 bars = 256 beats)
pub const LOOP_LENGTHS: [f64; 12] = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0];

/// A hot cue point stored in a slot
#[derive(Debug, Clone)]
pub struct HotCue {
    /// Sample position in the track
    pub position: usize,
    /// Label for display
    pub label: String,
    /// Color as hex string (e.g., "#FF5500")
    pub color: Option<String>,
}

/// Pre-computed deck state for fast track application
///
/// This struct holds all the state that needs to be computed when loading a track.
/// By preparing this in a background thread, the actual mutex-holding operation
/// becomes a fast pointer swap instead of expensive string cloning and parsing.
///
/// ## Real-Time Safety
///
/// The expensive operations (string cloning for cue labels, metadata parsing)
/// happen when calling `PreparedTrack::prepare()` in the background thread.
/// The `Deck::apply_prepared_track()` method only does assignments and atomic
/// stores, reducing mutex hold time from 10-50ms to <1ms.
pub struct PreparedTrack {
    /// The loaded track with audio data
    pub track: LoadedTrack,
    /// Pre-computed hot cues (string cloning already done)
    pub hot_cues: [Option<HotCue>; HOT_CUE_SLOTS],
    /// First beat position for initial cue point
    pub first_beat: usize,
}

impl PreparedTrack {
    /// Prepare track state for fast application
    ///
    /// Call this from a background thread. All expensive operations
    /// (string cloning, metadata parsing) happen here, not while
    /// holding the engine mutex.
    pub fn prepare(track: LoadedTrack) -> Self {
        // Import cue points from track metadata (string cloning happens here)
        let hot_cues: [Option<HotCue>; HOT_CUE_SLOTS] = std::array::from_fn(|i| {
            track.metadata.cue_points.get(i).map(|cue| HotCue {
                position: cue.sample_position as usize,
                label: cue.label.clone(),
                color: cue.color.clone(),
            })
        });

        // Extract first beat position
        let first_beat = track
            .metadata
            .beat_grid
            .first_beat_sample
            .map(|b| b as usize)
            .unwrap_or(0);

        Self {
            track,
            hot_cues,
            first_beat,
        }
    }
}

/// Loop state
#[derive(Debug, Clone, Default)]
pub struct LoopState {
    /// Whether the loop is active
    pub active: bool,
    /// Loop start position in samples
    pub start: usize,
    /// Loop end position in samples
    pub end: usize,
    /// Current loop length index into LOOP_LENGTHS
    pub length_index: usize,
}

/// Lock-free playback state for UI access
///
/// This struct contains atomic fields that can be read by the UI thread
/// without acquiring a mutex lock. The audio thread writes to these atomics
/// whenever the corresponding state changes.
///
/// All operations use `Ordering::Relaxed` since we only need visibility,
/// not synchronization with other memory operations.
pub struct DeckAtomics {
    /// Current playhead position in samples
    pub position: AtomicU64,
    /// Playback state: 0=Stopped, 1=Playing, 2=Cueing
    pub state: AtomicU8,
    /// Cue point position in samples
    pub cue_point: AtomicU64,
    /// Whether loop is active
    pub loop_active: AtomicBool,
    /// Loop start position in samples
    pub loop_start: AtomicU64,
    /// Loop end position in samples
    pub loop_end: AtomicU64,
    /// Loop length index into LOOP_LENGTHS (0 = 1/8 beat .. 11 = 256 beats)
    pub loop_length_index: AtomicU8,
    /// Whether this deck is the master (longest playing, others sync to it)
    pub is_master: AtomicBool,
    /// Whether key matching is enabled for this deck
    pub key_match_enabled: AtomicBool,
    /// Current transpose in semitones (-12 to +12)
    pub current_transpose: AtomicI8,
    /// Whether keys are compatible (no transpose needed even with key match on)
    pub keys_compatible: AtomicBool,
    /// LUFS-based gain compensation (f32 stored as bits)
    /// 1.0 = unity gain, calculated from target_lufs - track_lufs
    pub lufs_gain: AtomicU32,
    /// LUFS gain in dB for UI display (f32 stored as bits, NaN = no gain / unity)
    /// Precomputed on set_lufs_gain() so the UI thread never calls log10
    lufs_gain_db: AtomicU32,
    /// Track's measured LUFS (f32 stored as bits, NaN = unknown)
    /// Used by UI to compute visual-only gain scaling independently of audio target
    track_lufs: AtomicU32,
    /// Timestamp of last position update (nanos since PROCESS_EPOCH)
    /// Used by UI for smooth playhead interpolation between audio callbacks.
    /// clock_gettime(CLOCK_MONOTONIC) is vDSO on Linux — RT-safe, ~20ns.
    pub position_timestamp_ns: AtomicU64,
    /// Current playback rate (f32 stored as bits, 1.0 = normal speed)
    /// Accounts for time-stretching, pitch shifting, etc.
    pub playback_rate: AtomicU32,
}

impl DeckAtomics {
    /// Create new atomic state with defaults
    pub fn new() -> Self {
        Self {
            position: AtomicU64::new(0),
            state: AtomicU8::new(0), // Stopped
            cue_point: AtomicU64::new(0),
            loop_active: AtomicBool::new(false),
            loop_start: AtomicU64::new(0),
            loop_end: AtomicU64::new(0),
            loop_length_index: AtomicU8::new(7), // Default to 16 beats (index 7)
            is_master: AtomicBool::new(false),
            key_match_enabled: AtomicBool::new(false),
            current_transpose: AtomicI8::new(0),
            keys_compatible: AtomicBool::new(true),
            lufs_gain: AtomicU32::new(1.0_f32.to_bits()), // Unity gain by default
            lufs_gain_db: AtomicU32::new(f32::NAN.to_bits()), // No gain display
            track_lufs: AtomicU32::new(f32::NAN.to_bits()), // Unknown
            position_timestamp_ns: AtomicU64::new(0),
            playback_rate: AtomicU32::new(1.0_f32.to_bits()), // Normal speed
        }
    }

    /// Get current position (lock-free)
    #[inline]
    pub fn position(&self) -> u64 {
        self.position.load(Ordering::Relaxed)
    }

    /// Get position timestamp in nanoseconds since PROCESS_EPOCH (lock-free)
    #[inline]
    pub fn position_timestamp_ns(&self) -> u64 {
        self.position_timestamp_ns.load(Ordering::Relaxed)
    }

    /// Get current playback rate (lock-free)
    #[inline]
    pub fn playback_rate(&self) -> f32 {
        f32::from_bits(self.playback_rate.load(Ordering::Relaxed))
    }

    /// Check if playing (lock-free)
    #[inline]
    pub fn is_playing(&self) -> bool {
        self.state.load(Ordering::Relaxed) == 1
    }

    /// Check if cueing (lock-free)
    #[inline]
    pub fn is_cueing(&self) -> bool {
        self.state.load(Ordering::Relaxed) == 2
    }

    /// Get play state as enum (lock-free)
    #[inline]
    pub fn play_state(&self) -> PlayState {
        match self.state.load(Ordering::Relaxed) {
            1 => PlayState::Playing,
            2 => PlayState::Cueing,
            _ => PlayState::Stopped,
        }
    }

    /// Get cue point position (lock-free)
    #[inline]
    pub fn cue_point(&self) -> u64 {
        self.cue_point.load(Ordering::Relaxed)
    }

    /// Check if loop is active (lock-free)
    #[inline]
    pub fn loop_active(&self) -> bool {
        self.loop_active.load(Ordering::Relaxed)
    }

    /// Get loop start position (lock-free)
    #[inline]
    pub fn loop_start(&self) -> u64 {
        self.loop_start.load(Ordering::Relaxed)
    }

    /// Get loop end position (lock-free)
    #[inline]
    pub fn loop_end(&self) -> u64 {
        self.loop_end.load(Ordering::Relaxed)
    }

    /// Get loop length index (lock-free)
    /// Returns 0-6 mapping to 0.25, 0.5, 1, 2, 4, 8, 16 beats
    #[inline]
    pub fn loop_length_index(&self) -> u8 {
        self.loop_length_index.load(Ordering::Relaxed)
    }

    /// Check if this deck is the master (lock-free)
    #[inline]
    pub fn is_master(&self) -> bool {
        self.is_master.load(Ordering::Relaxed)
    }

    /// Get LUFS-based gain compensation (lock-free)
    ///
    /// Returns the linear gain multiplier for loudness normalization.
    /// 1.0 = unity, >1.0 = boost quiet tracks, <1.0 = cut loud tracks
    #[inline]
    pub fn lufs_gain(&self) -> f32 {
        f32::from_bits(self.lufs_gain.load(Ordering::Relaxed))
    }

    /// Set LUFS-based gain compensation (called from audio thread)
    ///
    /// Also precomputes the dB value for UI display so the UI thread
    /// never needs to call log10.
    #[inline]
    pub fn set_lufs_gain(&self, gain: f32) {
        self.lufs_gain.store(gain.to_bits(), Ordering::Relaxed);
        let db = if (gain - 1.0).abs() < 0.001 {
            f32::NAN // Unity — UI interprets NaN as "no gain display"
        } else {
            20.0 * gain.log10()
        };
        self.lufs_gain_db.store(db.to_bits(), Ordering::Relaxed);
    }

    /// Get precomputed LUFS gain in dB for UI display (lock-free)
    ///
    /// Returns None if gain is unity (no compensation). The dB value is
    /// computed once in set_lufs_gain() rather than on every UI tick.
    #[inline]
    pub fn lufs_gain_db(&self) -> Option<f32> {
        let db = f32::from_bits(self.lufs_gain_db.load(Ordering::Relaxed));
        if db.is_nan() { None } else { Some(db) }
    }

    /// Get the track's measured LUFS (lock-free)
    ///
    /// Returns None if no LUFS data is available (track not analyzed).
    #[inline]
    pub fn track_lufs(&self) -> Option<f32> {
        let lufs = f32::from_bits(self.track_lufs.load(Ordering::Relaxed));
        if lufs.is_nan() { None } else { Some(lufs) }
    }

    /// Store the track's measured LUFS for UI access
    #[inline]
    pub fn set_track_lufs(&self, lufs: Option<f32>) {
        let bits = lufs.unwrap_or(f32::NAN).to_bits();
        self.track_lufs.store(bits, Ordering::Relaxed);
    }
}

impl Default for DeckAtomics {
    fn default() -> Self {
        Self::new()
    }
}

impl LoopState {
    /// Get the current loop length in beats
    pub fn length_beats(&self) -> f64 {
        LOOP_LENGTHS[self.length_index]
    }

    /// Increase loop length (shift right in LOOP_LENGTHS)
    pub fn increase_length(&mut self) {
        if self.length_index < LOOP_LENGTHS.len() - 1 {
            self.length_index += 1;
        }
    }

    /// Decrease loop length (shift left in LOOP_LENGTHS)
    pub fn decrease_length(&mut self) {
        if self.length_index > 0 {
            self.length_index -= 1;
        }
    }

    /// Get length in samples for the given samples per beat
    pub fn length_samples(&self, samples_per_beat: f64) -> usize {
        (LOOP_LENGTHS[self.length_index] * samples_per_beat) as usize
    }
}

/// Per-stem state including mute/solo and multiband effect container
///
/// Each stem has a MultibandHost that is always present (defaults to single-band
/// passthrough mode). Effects are added INTO the bands of the multiband container,
/// not alongside it.
pub struct StemState {
    /// Effects of this stem. They play out when the input stops.
    fx: FxChain,
    /// Whether this stem is muted (the *intent* — changes instantly on toggle)
    pub muted: bool,
    /// Whether this stem is soloed
    pub soloed: bool,
    /// Current fade gain on the input of the effects (0.0 = silent, 1.0 = full).
    /// Echoes and reverbs of a muted stem play out.
    ///
    /// Updated per-sample in the process loop toward the target derived from
    /// `muted` and solo state. Never set directly from outside — callers just
    /// toggle `muted` and the engine fades smoothly over `STEM_FADE_SAMPLES`.
    pub fade_gain: f32,
}

impl Default for StemState {
    fn default() -> Self {
        Self::new()
    }
}

impl StemState {
    /// Create a new stem state with default buffer size
    pub fn new() -> Self {
        Self {
            // Use MAX_BUFFER_SIZE for consistency with deck stem buffers
            fx: FxChain::new(super::MAX_BUFFER_SIZE),
            muted: false,
            soloed: false,
            fade_gain: 1.0, // Start fully audible
        }
    }

    /// The effect container of this stem. Defaults to one band without effects.
    pub fn multiband(&self) -> &MultibandHost {
        self.fx.host()
    }

    /// Whether the effects still sound without input
    pub fn is_ringing(&self) -> bool {
        self.fx.is_ringing()
    }

    /// Fade to `target` (mute/solo) and run the effects.
    ///
    /// `playing` is false when the deck puts out nothing at all.
    pub(crate) fn process(&mut self, buffer: &mut StereoBuffer, target: f32, playing: bool) {
        if !playing {
            // Nothing to fade, be ready for the next start
            self.fade_gain = target;
        }
        let has_input = playing && (self.fade_gain > 0.0 || target > 0.0);
        if playing && !has_input {
            buffer.fill_silence();
        } else if self.fade_gain != target {
            let step = if target > self.fade_gain { STEM_FADE_STEP } else { -STEM_FADE_STEP };
            let mut gain = self.fade_gain;
            for sample in buffer.iter_mut() {
                gain = if (target - gain).abs() <= STEM_FADE_STEP { target } else { gain + step };
                *sample = sample.scale(gain);
            }
            self.fade_gain = gain;
        }
        self.fx.process(buffer, has_input);
    }
}

/// One stem of one deck, ready for its effects
pub(crate) struct StemJob<'a> {
    pub state: &'a mut StemState,
    pub buffer: &'a mut StereoBuffer,
    pub target: f32,
    pub playing: bool,
}

/// A single deck in the DJ player
///
/// Manages track loading, playback, effect chains, and hot cues.
/// Each deck has 4 stems (Vocals, Drums, Bass, Other), each with its own
/// effect chain and mute/solo controls.
pub struct Deck {
    /// Deck identifier (0-3)
    id: DeckId,
    /// Currently loaded track (None if empty)
    track: Option<LoadedTrack>,
    /// Position that is heard now, in track samples
    position: usize,
    /// Current playback state
    state: PlayState,
    /// Temporary cue point (for CDJ-style cueing)
    cue_point: usize,
    /// Hot cue slots
    hot_cues: [Option<HotCue>; HOT_CUE_SLOTS],
    /// Loop state
    loop_state: LoopState,
    /// Per-stem state (effect chains, mute/solo)
    stems: [StemState; NUM_STEMS],
    /// Scratch/jog adjustment in samples (for pitch bending)
    scratch_offset: f64,
    /// Whether shift is held (for alternate button functions)
    shift_held: bool,
    /// Time stretch ratio (target_bpm / track_bpm)
    /// > 1.0 = speedup (play faster), < 1.0 = slowdown, 1.0 = no stretch
    stretch_ratio: f64,
    /// Position to return to after hot cue preview (None = not previewing)
    hot_cue_preview_return: Option<usize>,
    /// Beat slip mode enabled (loop exit returns to where playhead would have been)
    slip_enabled: bool,
    /// Slip position: where the playhead would be if not looping (updated during loop)
    slip_position: Option<usize>,
    /// Lock-free state for UI access (position, play state, loop state)
    /// The UI can read these atomics without acquiring the engine mutex
    atomics: Arc<DeckAtomics>,
    /// Pre-allocated buffers for parallel stem processing (real-time safe)
    /// Capacity is MAX_BUFFER_SIZE to handle any audio buffer size
    stem_buffers: [StereoBuffer; NUM_STEMS],
    /// Heads, stretchers and crossfades
    playback: Playback,
    /// Whether the deck puts out track audio in the current buffer
    playing_audio: bool,
    /// Key match enabled - when true, deck transposes to match master key
    key_match_enabled: bool,
    /// Current transposition in semitones (0 if disabled or compatible)
    current_transpose: i8,
    /// Track's parsed musical key (None if not detected or unavailable)
    track_key: Option<crate::music::MusicalKey>,
    /// Per-stem slicer states (initially only Drums is used, but modular for future)
    slicer_states: [super::slicer::SlicerState; NUM_STEMS],
    /// Per-stem link state for hot-swappable stems from other tracks
    ///
    /// Each stem slot can optionally have a linked stem from another track.
    /// When linked, the stem can be toggled between original and linked.
    stem_links: [StemLink; NUM_STEMS],
    /// Lock-free state for linked stems (for UI access without mutex)
    linked_stem_atomics: Arc<LinkedStemAtomics>,
    /// Drop marker position for this track (for linked stem alignment)
    drop_marker: Option<u64>,
    /// LUFS-based loudness compensation gain (linear multiplier)
    ///
    /// Calculated from track's measured LUFS and configured target LUFS.
    /// 1.0 = unity (no compensation), <1.0 = cut, >1.0 = boost.
    /// Applied after the effects, when the stems are summed.
    lufs_gain: f32,

    /// Host track's measured LUFS (from WAV file bext chunk)
    /// Used to calculate gain correction for linked stems
    host_lufs: Option<f32>,

    /// Scratch state (vinyl-style scrubbing with interpolation)
    scratch: super::scratch::ScratchState,
    /// Play state before scratch started (to restore on scratch end)
    scratch_previous_state: PlayState,
    /// Frames since the scratch started (fade in)
    scratch_frames: usize,
    /// After a scratch: position, speed and frames of its fade-out so far
    scratch_tail: Option<(f64, f64, usize)>,
}

impl Deck {
    /// Create a new empty deck
    pub fn new(id: DeckId) -> Self {
        Self {
            id,
            track: None,
            position: 0,
            state: PlayState::Stopped,
            cue_point: 0,
            hot_cues: std::array::from_fn(|_| None),
            loop_state: LoopState::default(),
            stems: std::array::from_fn(|_| StemState::new()),
            scratch_offset: 0.0,
            shift_held: false,
            stretch_ratio: 1.0, // No stretching by default
            hot_cue_preview_return: None,
            slip_enabled: true,
            slip_position: None,
            atomics: Arc::new(DeckAtomics::new()),
            stem_buffers: std::array::from_fn(|_| StereoBuffer::silence(MAX_BUFFER_SIZE)),
            playback: Playback::new(id.0),
            playing_audio: false,
            key_match_enabled: false,
            current_transpose: 0,
            track_key: None,
            slicer_states: std::array::from_fn(|_| super::slicer::SlicerState::new()),
            stem_links: std::array::from_fn(|_| StemLink::new()),
            linked_stem_atomics: Arc::new(LinkedStemAtomics::new()),
            drop_marker: None,
            lufs_gain: 1.0, // Unity gain (no compensation)
            host_lufs: None,
            scratch: super::scratch::ScratchState::new(),
            scratch_previous_state: PlayState::Stopped,
            scratch_frames: 0,
            scratch_tail: None,
        }
    }

    /// Get a reference to the lock-free atomic state
    ///
    /// The UI can clone this Arc and read position/state without acquiring
    /// the engine mutex, eliminating lock contention during playback.
    pub fn atomics(&self) -> Arc<DeckAtomics> {
        Arc::clone(&self.atomics)
    }

    /// Get a reference to the linked stem atomic state
    ///
    /// The UI can clone this Arc and read linked stem state without
    /// acquiring the engine mutex.
    pub fn linked_stem_atomics(&self) -> Arc<LinkedStemAtomics> {
        Arc::clone(&self.linked_stem_atomics)
    }

    /// Write play state to atomics (internal helper)
    #[inline]
    fn sync_state_atomic(&self) {
        let state_val = match self.state {
            PlayState::Stopped => 0,
            PlayState::Playing => 1,
            PlayState::Cueing => 2,
        };
        self.atomics.state.store(state_val, Ordering::Relaxed);
    }

    /// Write position, timestamp, and playback rate to atomics.
    /// The timestamp enables the UI to interpolate smoothly between
    /// audio callback boundaries (typically every 5-21ms).
    #[inline]
    fn sync_position_atomic(&self) {
        self.atomics.position.store(self.position as u64, Ordering::Relaxed);
        let now_ns = PROCESS_EPOCH.elapsed().as_nanos() as u64;
        self.atomics.position_timestamp_ns.store(now_ns, Ordering::Relaxed);
        // Zero rate during scratch so UI interpolation doesn't add forward drift
        let rate = if self.scratch.active { 0.0_f32 } else { self.stretch_ratio as f32 };
        self.atomics.playback_rate.store(rate.to_bits(), Ordering::Relaxed);
    }

    /// Write loop state to atomics (internal helper)
    #[inline]
    fn sync_loop_atomic(&self) {
        self.atomics.loop_active.store(self.loop_state.active, Ordering::Relaxed);
        self.atomics.loop_start.store(self.loop_state.start as u64, Ordering::Relaxed);
        self.atomics.loop_end.store(self.loop_state.end as u64, Ordering::Relaxed);
        self.atomics.loop_length_index.store(self.loop_state.length_index as u8, Ordering::Relaxed);
    }

    /// Set the default loop length index
    ///
    /// Call this after creating a new Deck to apply the user's preferred
    /// default loop length from config.
    ///
    /// # Arguments
    /// * `index` - Index into LOOP_LENGTHS (0-6, corresponding to 0.25, 0.5, 1, 2, 4, 8, 16 beats)
    pub fn set_loop_length_index(&mut self, index: usize) {
        self.loop_state.length_index = index.min(LOOP_LENGTHS.len() - 1);
        self.sync_loop_atomic(); // Sync for UI access
    }

    /// Get the current loop length index
    pub fn loop_length_index(&self) -> usize {
        self.loop_state.length_index
    }

    /// Write cue point to atomics (internal helper)
    #[inline]
    fn sync_cue_atomic(&self) {
        self.atomics.cue_point.store(self.cue_point as u64, Ordering::Relaxed);
    }

    /// Write key match state to atomics (internal helper)
    #[inline]
    fn sync_key_match_atomic(&self) {
        self.atomics.key_match_enabled.store(self.key_match_enabled, Ordering::Relaxed);
        self.atomics.current_transpose.store(self.current_transpose, Ordering::Relaxed);
        // Keys are compatible if transpose is 0
        self.atomics.keys_compatible.store(self.current_transpose == 0, Ordering::Relaxed);
    }

    /// Get the deck ID
    pub fn id(&self) -> DeckId {
        self.id
    }

    /// Apply a pre-prepared track for minimal mutex hold time
    ///
    /// This method only performs pointer moves and atomic stores - no allocations
    /// or string cloning. Call `PreparedTrack::prepare()` in a background thread
    /// first, then use this method while holding the engine mutex.
    ///
    /// ## Real-Time Safety
    ///
    /// Mutex hold time: <1ms (vs 10-50ms for `load_track()`)
    /// Operations: Only assignments and atomic stores
    /// Allocations: None
    ///
    /// The effects are not reset: echoes of the old track play out.
    pub fn apply_prepared_track(&mut self, prepared: PreparedTrack) {
        // Preserve the user's loop length preference
        let length_index = self.loop_state.length_index;

        // What still sounds of the old track fades out. Its effects play out.
        self.playback.clear();
        self.scratch.end();
        self.scratch_tail = None;

        // All these are moves/copies, no allocations
        self.track = Some(prepared.track);
        self.position = prepared.first_beat;
        self.state = PlayState::Stopped;
        self.cue_point = prepared.first_beat;
        self.hot_cues = prepared.hot_cues;
        self.loop_state = LoopState {
            length_index,
            ..LoopState::default()
        };
        self.scratch_offset = 0.0;
        self.hot_cue_preview_return = None;

        // Update slicer grid alignment and reset queue for new track
        let first_beat = prepared.first_beat;
        let samples_per_beat = self.samples_per_beat();
        for slicer in &mut self.slicer_states {
            slicer.set_grid(first_beat, samples_per_beat);
            slicer.reset_queue();
        }

        // Load drop marker from track metadata (for linked stem alignment)
        self.drop_marker = self.track.as_ref().and_then(|t| t.metadata.drop_marker);

        // Clear any existing linked stems when loading a new track
        for (i, link) in self.stem_links.iter_mut().enumerate() {
            link.clear();
            self.linked_stem_atomics.sync_from_stem_link(i, link);
        }
        if let Some(dm) = self.drop_marker {
            self.linked_stem_atomics.set_host_drop_marker(dm);
        }

        // Reset transient playback state (mutes, solos, slicers, key match)
        // Preserves slip mode and loop length
        self.reset_playback_state();

        // Sync atomics for lock-free UI reads (fast atomic stores)
        self.sync_position_atomic();
        self.sync_state_atomic();
        self.sync_cue_atomic();
        self.sync_loop_atomic();
    }

    /// Reset playback state for a new track
    ///
    /// Resets transient playback state that shouldn't persist between tracks:
    /// - Stem mute/solo states (all unmuted, none soloed)
    /// - Slicer enabled states (all disabled)
    /// - Key matching (disabled, transpose reset)
    ///
    /// Preserves user preferences:
    /// - Slip mode (on/off)
    /// - Loop length index
    fn reset_playback_state(&mut self) {
        // Reset stem mute/solo states
        for stem in &mut self.stems {
            stem.muted = false;
            stem.soloed = false;
        }

        // Disable all slicers
        for slicer in &mut self.slicer_states {
            slicer.set_enabled(false, None);
        }

        // Reset key matching
        self.key_match_enabled = false;
        self.current_transpose = 0;
        self.track_key = None;
        self.atomics.key_match_enabled.store(false, Ordering::Relaxed);
        self.atomics.current_transpose.store(0, Ordering::Relaxed);

        // Clear slip position (but preserve slip_enabled)
        self.slip_position = None;
    }

    /// Unload the current track
    pub fn unload_track(&mut self) {
        self.playback.clear();
        self.scratch.end();
        self.scratch_tail = None;
        self.track = None;
        self.position = 0;
        self.state = PlayState::Stopped;
        self.cue_point = 0;
        self.hot_cues = std::array::from_fn(|_| None);
        self.loop_state = LoopState::default();
        self.hot_cue_preview_return = None;

        // Clear drop marker and linked stems
        self.drop_marker = None;
        for (i, link) in self.stem_links.iter_mut().enumerate() {
            link.clear();
            self.linked_stem_atomics.sync_from_stem_link(i, link);
        }
        self.linked_stem_atomics.set_host_drop_marker(0);

        // Sync atomics for lock-free UI reads
        self.sync_position_atomic();
        self.sync_state_atomic();
        self.sync_cue_atomic();
        self.sync_loop_atomic();
    }

    /// Upgrade stems on a loaded track without resetting playback position.
    ///
    /// Used for streaming loading: the skeleton track loads instantly with
    /// empty stems, then priority regions and finally full audio arrive
    /// via this method. Navigation (beat jump, hot cue, seek) uses
    /// `duration_samples` from metadata, while audio reads use `stem.len()`.
    pub fn upgrade_stems(&mut self, new_stems: Shared<StemBuffers>, new_duration: usize) {
        if let Some(track) = &mut self.track {
            track.stems = new_stems;
            track.duration_samples = new_duration;
            track.duration_seconds = new_duration as f64 / SAMPLE_RATE as f64;
            // A waiting deck has read the parts that were not loaded yet
            if !self.playback.is_sounding() {
                self.playback.content_changed();
            }
        }
    }

    /// Check if a track is loaded
    pub fn has_track(&self) -> bool {
        self.track.is_some()
    }

    /// Get a reference to the loaded track
    pub fn track(&self) -> Option<&LoadedTrack> {
        self.track.as_ref()
    }

    /// Get the current playback state
    pub fn state(&self) -> PlayState {
        self.state
    }

    /// Get the current position in samples
    pub fn position(&self) -> u64 {
        self.position as u64
    }

    /// Get the current transport position with beat/bar info
    pub fn transport_position(&self) -> TransportPosition {
        if let Some(track) = &self.track {
            let beat = track
                .beat_at_sample(self.position as u64)
                .map(|b| b as f64)
                .unwrap_or(0.0);
            let bar = beat / 4.0; // Assuming 4/4 time
            TransportPosition::new(self.position, beat, bar)
        } else {
            TransportPosition::default()
        }
    }

    /// Get the samples per beat for the loaded track
    pub fn samples_per_beat(&self) -> f64 {
        self.track
            .as_ref()
            .map(|t| t.samples_per_beat())
            .unwrap_or(SAMPLE_RATE as f64 * 60.0 / 120.0) // Default 120 BPM
    }

    /// Snap a sample position to the nearest beat in the grid
    pub fn snap_to_beat(&self, position: usize) -> usize {
        if let Some(track) = &self.track {
            let beats = &track.metadata.beat_grid.beats;
            beats
                .iter()
                .min_by_key(|&&b| (b as i64 - position as i64).unsigned_abs())
                .map(|&b| b as usize)
                .unwrap_or(position)
        } else {
            position
        }
    }

    /// Snap a sample position to the nearest subdivision of the beat grid.
    ///
    /// `subdivisions_per_beat` controls the grid resolution:
    /// - 1 = snap to beats (same as snap_to_beat)
    /// - 2 = snap to half-beats (1/2 beat grid)
    /// - 4 = snap to quarter-beats (1/4 beat grid)
    /// - 8 = snap to eighth-beats (1/8 beat grid)
    ///
    /// Finds the two adjacent beats surrounding `position`, subdivides that
    /// interval, and snaps to the nearest subdivision point.
    fn snap_to_subdivision(&self, position: usize, subdivisions_per_beat: u32) -> usize {
        if subdivisions_per_beat <= 1 {
            return self.snap_to_beat(position);
        }
        if let Some(track) = &self.track {
            let beats = &track.metadata.beat_grid.beats;
            if beats.len() < 2 {
                return self.snap_to_beat(position);
            }

            // Find the beat at or just before position
            let pos = position as u64;
            let beat_idx = match beats.binary_search(&pos) {
                Ok(i) => i,        // Exactly on a beat
                Err(0) => 0,       // Before first beat — use first interval
                Err(i) if i >= beats.len() => beats.len() - 2, // Past last beat
                Err(i) => i - 1,   // Between beats[i-1] and beats[i]
            };

            let next_idx = (beat_idx + 1).min(beats.len() - 1);
            let beat_start = beats[beat_idx] as f64;
            let beat_end = beats[next_idx] as f64;
            let beat_len = beat_end - beat_start;

            if beat_len <= 0.0 {
                return position;
            }

            // Subdivide and find nearest
            let sub_len = beat_len / subdivisions_per_beat as f64;
            let offset = position as f64 - beat_start;
            let sub_index = (offset / sub_len).round() as i64;
            let snapped = beat_start + sub_index as f64 * sub_len;
            snapped.round() as usize
        } else {
            position
        }
    }

    /// Get the number of subdivisions per beat for the current loop length.
    /// Returns 1 for loops >= 1 beat (snap to whole beats).
    fn loop_subdivisions(&self) -> u32 {
        let beats = self.loop_state.length_beats();
        if beats >= 1.0 {
            1
        } else {
            // 0.5 → 2, 0.25 → 4, 0.125 → 8
            (1.0 / beats).round() as u32
        }
    }

    /// Update the beat grid (call after UI nudge operations)
    ///
    /// This syncs the deck's internal beat grid with UI changes,
    /// ensuring beat jump operations use the updated grid.
    pub fn set_beat_grid(&mut self, beats: Vec<u64>) {
        if let Some(ref mut track) = self.track {
            track.metadata.beat_grid.first_beat_sample = beats.first().copied();
            track.metadata.beat_grid.beats = beats;
        }
        if let Some(track) = &self.track {
            let first_beat = track.metadata.beat_grid.first_beat_sample.unwrap_or(0) as usize;
            let samples_per_beat = track.samples_per_beat();
            for slicer in &mut self.slicer_states {
                slicer.set_grid(first_beat, samples_per_beat);
            }
            self.slicer_changed();
        }
    }

    /// Set the position. Every jump goes through here: the playback prepares
    /// the new place and crossfades to it.
    fn jump(&mut self, position: usize) {
        if position != self.position {
            self.position = position;
            self.playback.moved();
        }
        self.sync_position_atomic();
    }

    /// The sliced audio is different from now on
    fn slicer_changed(&mut self) {
        self.playback.content_changed();
    }

    /// The deck starts together with another deck and must stay in time with
    /// it, also while the start is being prepared.
    pub fn keep_time(&mut self) {
        self.playback.keep_time();
    }

    // --- Playback controls ---

    /// Start/resume playback
    pub fn play(&mut self) {
        if self.track.is_some() {
            if self.state == PlayState::Stopped {
                self.playback.starting();
            }
            self.state = PlayState::Playing;
            self.sync_state_atomic();
        }
    }

    /// Pause playback
    pub fn pause(&mut self) {
        self.state = PlayState::Stopped;
        self.sync_state_atomic();
    }

    /// Toggle play/pause
    pub fn toggle_play(&mut self) {
        match self.state {
            PlayState::Playing => self.pause(),
            PlayState::Stopped | PlayState::Cueing => {
                // Clear preview return when committing to play - this ensures
                // releasing a hot cue button won't stop playback once play is pressed
                self.clear_preview_return();
                self.play();
            }
        }
    }

    /// CDJ-style cue button press
    ///
    /// If stopped: set cue point to current position and start previewing
    /// If playing: jump to cue point and stop
    /// If cueing: do nothing (release will handle it)
    pub fn cue_press(&mut self) {
        if self.track.is_none() {
            return;
        }

        match self.state {
            PlayState::Playing => {
                // Jump to cue point and stop
                self.jump(self.cue_point);
                self.state = PlayState::Stopped;
                self.sync_state_atomic();
            }
            PlayState::Stopped => {
                // Set cue to current position and start previewing
                self.playback.starting();
                self.cue_point = self.position;
                self.state = PlayState::Cueing;
                self.sync_cue_atomic();
                self.sync_state_atomic();
            }
            PlayState::Cueing => {
                // Already cueing, do nothing (release will stop)
            }
        }
    }

    /// CDJ-style cue button release
    pub fn cue_release(&mut self) {
        if self.state == PlayState::Cueing {
            // Return to cue point and stop
            self.jump(self.cue_point);
            self.state = PlayState::Stopped;
            self.sync_state_atomic();
        }
    }

    /// Set the cue point at the current position (snapped to nearest beat)
    pub fn set_cue_point(&mut self) {
        self.cue_point = self.snap_to_beat(self.position);
        self.sync_cue_atomic();
    }

    /// Set cue point at specific position without snapping
    ///
    /// Used when the caller has already snapped to a beat grid
    /// (e.g., when the UI has a more up-to-date beat grid than the Deck)
    pub fn set_cue_point_position(&mut self, position: usize) {
        self.cue_point = position;
        self.sync_cue_atomic();
    }

    /// Get the current cue point position
    pub fn cue_point(&self) -> usize {
        self.cue_point
    }

    /// Jump to a specific sample position
    pub fn seek(&mut self, position: usize) {
        if let Some(track) = &self.track {
            self.jump(position.min(track.duration_samples.saturating_sub(1)));
        }
    }

    // --- Scratch mode (vinyl-style scrubbing) ---

    /// Enter scratch mode - like touching a vinyl record
    ///
    /// Saves current play state and enters a mode where:
    /// - Audio playback speed is derived from position velocity (delta per frame)
    /// - When stationary (no mouse movement), output is silence
    /// - When moving, audio plays at speed proportional to movement
    /// - On exit, previous play state is restored
    pub fn scratch_start(&mut self) {
        if self.track.is_none() {
            return;
        }
        self.scratch_previous_state = self.state;
        self.scratch.start(self.position);
        self.scratch_frames = 0;
        self.scratch_tail = None;
        // Enter a playing-like state so audio callback runs
        self.state = PlayState::Playing;
        self.sync_state_atomic();
    }

    /// Update scratch position - like moving a vinyl record
    ///
    /// Sets the target position for scratch. The scratch system uses
    /// smoothing and velocity calculation internally to create vinyl-like audio.
    pub fn scratch_move(&mut self, position: usize) {
        if !self.scratch.active || self.track.is_none() {
            return;
        }
        if let Some(track) = &self.track {
            let clamped = position.min(track.duration_samples.saturating_sub(1));
            // Update scratch target position (smoothing happens in process())
            self.scratch.move_to(clamped);
            // Also update deck position for UI display
            self.position = clamped;
            self.sync_position_atomic();
        }
    }

    /// Exit scratch mode - like releasing a vinyl record
    ///
    /// Restores the play state from before scratch started:
    /// - If was playing, resumes playing from current position
    /// - If was stopped, stays stopped at current position
    pub fn scratch_end(&mut self) {
        if !self.scratch.active {
            return;
        }
        let (position, speed) = self.scratch.movement();
        self.scratch_tail = (speed != 0.0).then_some((position, speed, 0));
        self.scratch.end();
        self.state = self.scratch_previous_state;
        self.playback.moved();
        self.sync_state_atomic();
    }

    /// Check if scratch mode is active
    pub fn is_scratching(&self) -> bool {
        self.scratch.active
    }

    /// Set scratch interpolation method
    pub fn set_scratch_interpolation(&mut self, method: super::scratch::InterpolationMethod) {
        self.scratch.set_interpolation(method);
    }

    /// Get the current beat jump size in beats (equals loop length)
    ///
    /// Beat jump is now unified with loop length - they always match.
    /// Minimum of 1 beat for fractional loop lengths.
    pub fn beat_jump_size(&self) -> i32 {
        // Use loop length as beat jump size, minimum 1 beat
        self.loop_state.length_beats().max(1.0) as i32
    }

    /// Get the current time stretch ratio
    pub fn stretch_ratio(&self) -> f64 {
        self.stretch_ratio
    }

    /// Set the time stretch ratio
    ///
    /// - ratio > 1.0: speedup (play faster to match higher target BPM)
    /// - ratio < 1.0: slowdown (play slower to match lower target BPM)
    /// - ratio = 1.0: no stretching (play at native tempo)
    ///
    /// Clamped to 0.5..2.0 range (half speed to double speed)
    pub fn set_stretch_ratio(&mut self, ratio: f64) {
        self.stretch_ratio = ratio.clamp(0.5, 2.0);
    }

    /// Check if key matching is enabled for this deck
    pub fn key_match_enabled(&self) -> bool {
        self.key_match_enabled
    }

    /// Enable or disable key matching for this deck
    pub fn set_key_match_enabled(&mut self, enabled: bool) {
        self.key_match_enabled = enabled;
        self.sync_key_match_atomic();
    }

    /// Get the current transposition in semitones
    pub fn current_transpose(&self) -> i8 {
        self.current_transpose
    }

    /// Set the current transposition (called by engine during key match calculation)
    pub fn set_current_transpose(&mut self, semitones: i8) {
        self.current_transpose = semitones;
        self.sync_key_match_atomic();
    }

    /// Get the track's musical key
    pub fn track_key(&self) -> Option<crate::music::MusicalKey> {
        self.track_key
    }

    /// Set the track's musical key (parsed from metadata)
    pub fn set_track_key(&mut self, key: Option<crate::music::MusicalKey>) {
        self.track_key = key;
    }

    // --- Loudness Compensation ---

    /// Get the current LUFS gain compensation (linear multiplier)
    pub fn lufs_gain(&self) -> f32 {
        self.lufs_gain
    }

    /// Get the track's measured LUFS (from metadata)
    ///
    /// Returns the track's integrated loudness in LUFS. Used to calculate
    /// gain compensation and for recalculating when target LUFS changes.
    pub fn track_lufs(&self) -> Option<f32> {
        self.host_lufs
    }

    /// Set the LUFS gain compensation (linear multiplier)
    ///
    /// This is calculated from: `10^((target_lufs - track_lufs) / 20)`
    /// - 1.0 = unity (no compensation)
    /// - >1.0 = boost (track quieter than target)
    /// - <1.0 = cut (track louder than target)
    ///
    /// Also stores the host LUFS and recalculates all linked stem gains.
    pub fn set_lufs_gain(&mut self, gain: f32, host_lufs: Option<f32>) {
        self.lufs_gain = gain;
        self.host_lufs = host_lufs;

        // Update atomics for UI access
        self.atomics.set_lufs_gain(gain);
        self.atomics.set_track_lufs(host_lufs);


        // Recalculate all linked stem gains based on new host LUFS
        for link in &mut self.stem_links {
            link.update_gain(host_lufs);
        }
    }

    // --- Slicer ---

    /// Get the slicer atomics for a specific stem (for UI access)
    pub fn slicer_atomics(&self, stem: Stem) -> std::sync::Arc<super::slicer::SlicerAtomics> {
        self.slicer_states[stem as usize].atomics()
    }

    /// Check if slicer is enabled for a stem
    pub fn slicer_enabled(&self, stem: Stem) -> bool {
        self.slicer_states[stem as usize].is_enabled()
    }

    /// Enable or disable slicer for a stem
    pub fn set_slicer_enabled(&mut self, stem: Stem, enabled: bool) {
        let playing_at = (self.state != PlayState::Stopped).then_some(self.position);
        let slicer = &mut self.slicer_states[stem as usize];
        if slicer.is_enabled() == enabled {
            return;
        }
        slicer.set_enabled(enabled, playing_at);
        // A loop that ends before the next beat never gets there
        if self.loop_state.active && slicer.active_from() >= self.loop_state.end {
            slicer.activate_now();
        }
        self.slicer_changed();
    }

    /// Handle shift+button for slice assignment on a single stem
    ///
    /// Assigns a slice to the current timing slot and triggers one-shot preview.
    pub fn slicer_handle_shift_button(
        &mut self,
        stem: Stem,
        button_idx: usize,
        current_pos: usize,
    ) {
        self.slicer_states[stem as usize].trigger_pad(current_pos, button_idx);
        self.slicer_changed();
    }

    /// Load a step sequence onto a stem's slicer
    ///
    /// Replaces the entire sequence for this stem. Called by engine when
    /// loading per-stem presets.
    pub fn slicer_load_sequence(&mut self, stem_idx: usize, sequence: super::slicer::StepSequence) {
        if stem_idx < self.slicer_states.len() {
            self.slicer_states[stem_idx].load_sequence(sequence);
            self.slicer_changed();
        }
    }

    /// Reset the slicer queue to default order
    pub fn slicer_reset_queue(&mut self, stem: Stem) {
        self.slicer_states[stem as usize].reset_queue();
        self.slicer_changed();
    }

    /// Set the slicer buffer size in bars
    pub fn set_slicer_buffer_bars(&mut self, stem: Stem, bars: u32) {
        self.slicer_states[stem as usize].set_buffer_bars(bars);
        self.slicer_changed();
    }

    /// Beat jump forward by beat_jump_size beats.
    ///
    /// Computes the grid distance between the nearest beat and the target beat,
    /// then adds that distance to the current position. This preserves the
    /// sub-beat phase offset so synced decks stay aligned.
    pub fn beat_jump_forward(&mut self) {
        if let Some(track) = &self.track {
            let beats = &track.metadata.beat_grid.beats;
            let jump_size = self.beat_jump_size() as usize;
            let current_idx = Self::nearest_beat_index(beats, self.position);
            let target_idx = (current_idx + jump_size).min(beats.len().saturating_sub(1));
            if let (Some(&current_beat), Some(&target_beat)) = (beats.get(current_idx), beats.get(target_idx)) {
                let grid_distance = (target_beat as usize).saturating_sub(current_beat as usize);
                let old_position = self.position;
                let last = track.duration_samples.saturating_sub(1);
                self.jump(old_position.saturating_add(grid_distance).min(last));

                // If loop is active, move the loop by the same grid distance
                if self.loop_state.active {
                    let jump_distance = self.position.saturating_sub(old_position);
                    let new_start = self.loop_state.start.saturating_add(jump_distance);
                    let new_end = self.loop_state.end.saturating_add(jump_distance);
                    self.loop_state.start = self.snap_to_beat(new_start);
                    self.loop_state.end = self.snap_to_beat(new_end);
                    self.playback.moved();
                    self.sync_loop_atomic();
                }
            }
        }
    }

    /// Beat jump backward by beat_jump_size beats.
    ///
    /// Same offset-preserving approach as forward: computes grid distance
    /// and subtracts it from the current position.
    pub fn beat_jump_backward(&mut self) {
        if let Some(track) = &self.track {
            let beats = &track.metadata.beat_grid.beats;
            let jump_size = self.beat_jump_size() as usize;
            let current_idx = Self::nearest_beat_index(beats, self.position);
            let target_idx = current_idx.saturating_sub(jump_size);
            if let (Some(&current_beat), Some(&target_beat)) = (beats.get(current_idx), beats.get(target_idx)) {
                let grid_distance = (current_beat as usize).saturating_sub(target_beat as usize);
                let old_position = self.position;
                self.jump(old_position.saturating_sub(grid_distance));

                // If loop is active, move the loop by the same grid distance (backward)
                if self.loop_state.active {
                    let jump_distance = old_position.saturating_sub(self.position);
                    let new_start = self.loop_state.start.saturating_sub(jump_distance);
                    let new_end = self.loop_state.end.saturating_sub(jump_distance);
                    self.loop_state.start = self.snap_to_beat(new_start);
                    self.loop_state.end = self.snap_to_beat(new_end);
                    self.playback.moved();
                    self.sync_loop_atomic();
                }
            }
        }
    }

    /// Find the index of the nearest beat to a given sample position (binary search).
    ///
    /// Beat grids are sorted ascending, so we use `partition_point` (O(log n))
    /// rather than a linear scan. Returns the index of whichever beat (left or right
    /// of the insertion point) is closest in absolute distance.
    fn nearest_beat_index(beats: &[u64], position: usize) -> usize {
        if beats.is_empty() {
            return 0;
        }
        let pos = position as u64;
        // partition_point returns the first index where beats[i] >= pos
        let right = beats.partition_point(|&b| b < pos);
        if right == 0 {
            return 0;
        }
        if right >= beats.len() {
            return beats.len() - 1;
        }
        // Compare distance to beat on the left vs beat on the right
        let dist_left = pos - beats[right - 1];
        let dist_right = beats[right] - pos;
        if dist_left <= dist_right {
            right - 1
        } else {
            right
        }
    }

    // --- Hot cues ---

    /// Handle hot cue button press (CDJ-style with preview)
    ///
    /// - Empty slot: set hot cue at current position (snapped to beat)
    /// - With shift: delete hot cue
    /// - When playing: jump to hot cue and keep playing
    /// - When stopped: preview mode (play from cue, release returns to original position)
    pub fn hot_cue_press(&mut self, slot: usize) {
        if slot >= HOT_CUE_SLOTS || self.track.is_none() {
            return;
        }

        if self.shift_held {
            // Delete hot cue
            self.hot_cues[slot] = None;
            return;
        }

        if let Some(cue) = &self.hot_cues[slot] {
            let pos = cue.position;
            match self.state {
                PlayState::Playing => {
                    // Already playing - jump to hot cue
                    // Phase sync is handled at the engine level
                    self.jump(pos);
                }
                PlayState::Stopped | PlayState::Cueing => {
                    // Preview mode - set main cue point to hot cue, play from cue
                    // On release, returns to the hot cue position (not the original position)
                    self.cue_point = pos;
                    self.hot_cue_preview_return = Some(pos);
                    if self.state == PlayState::Stopped {
                        self.playback.starting();
                    }
                    self.jump(pos);
                    self.state = PlayState::Cueing;
                    self.sync_cue_atomic();
                    self.sync_state_atomic();
                }
            }
        } else {
            // Empty slot - set cue (snapped to beat)
            self.set_hot_cue(slot);
        }
    }

    /// Handle hot cue button release
    ///
    /// If previewing, return to the original position and stop.
    pub fn hot_cue_release(&mut self) {
        if let Some(return_pos) = self.hot_cue_preview_return.take() {
            self.jump(return_pos);
            self.state = PlayState::Stopped;
            self.sync_state_atomic();
        }
    }

    /// Clear the hot cue preview return position
    ///
    /// Call this when transitioning to Play during a preview to prevent
    /// the release handler from jumping back to the cue position.
    pub fn clear_preview_return(&mut self) {
        self.hot_cue_preview_return = None;
    }

    /// Get a hot cue by slot index
    pub fn hot_cue(&self, slot: usize) -> Option<&HotCue> {
        self.hot_cues.get(slot).and_then(|c| c.as_ref())
    }

    /// Set shift state (for alternate button functions)
    pub fn set_shift(&mut self, held: bool) {
        self.shift_held = held;
    }

    // --- Slip mode controls ---

    /// Toggle slip mode on/off
    pub fn toggle_slip(&mut self) {
        self.slip_enabled = !self.slip_enabled;
        // Clear slip position when disabling
        if !self.slip_enabled {
            self.slip_position = None;
        }
    }

    /// Set slip mode enabled state
    pub fn set_slip_enabled(&mut self, enabled: bool) {
        self.slip_enabled = enabled;
        if !enabled {
            self.slip_position = None;
        }
    }

    /// Check if slip mode is enabled
    pub fn slip_enabled(&self) -> bool {
        self.slip_enabled
    }

    // --- Loop controls ---

    /// Toggle loop on/off
    ///
    /// When slip mode is enabled:
    /// - Entering loop: captures current position as slip position
    /// - Exiting loop: jumps to where playhead would have been (slip position)
    pub fn toggle_loop(&mut self) {
        if self.track.is_none() {
            return;
        }

        if self.loop_state.active {
            // Exiting loop
            self.loop_state.active = false;
            // If slip mode is enabled, return to slip position
            if self.slip_enabled {
                if let Some(slip_pos) = self.slip_position.take() {
                    self.jump(slip_pos);
                }
            }
        } else {
            // Entering loop
            // If slip mode is enabled, capture current position
            if self.slip_enabled {
                self.slip_position = Some(self.position);
            }
            // Snap loop start and end to the appropriate grid subdivision.
            // Full-beat loops snap to whole beats; sub-beat loops (1/2, 1/4, 1/8)
            // snap to fractional subdivisions of the beat grid so they stay phase-locked.
            let subs = self.loop_subdivisions();
            let start = self.snap_to_subdivision(self.position, subs);
            let length = self.loop_state.length_samples(self.samples_per_beat());
            let raw_end = start + length;
            let end = self.snap_to_subdivision(raw_end, subs);

            self.loop_state.start = start;
            self.loop_state.end = end;
            self.loop_state.active = true;
        }
        self.playback.moved();
        self.sync_loop_atomic();
    }

    /// Get the loop state
    pub fn loop_state(&self) -> &LoopState {
        &self.loop_state
    }

    /// Adjust loop length (positive = longer, negative = shorter)
    pub fn adjust_loop_length(&mut self, direction: i32) {
        if direction > 0 {
            self.loop_state.increase_length();
        } else if direction < 0 {
            self.loop_state.decrease_length();
        }

        // Update loop bounds if loop is active, snapping to grid subdivision
        if self.loop_state.active {
            let subs = self.loop_subdivisions();
            // Re-snap start too — when going from 1-beat to 1/2-beat, the start
            // is already on a beat boundary which is also a valid subdivision
            let start = self.snap_to_subdivision(self.loop_state.start, subs);
            let length = self.loop_state.length_samples(self.samples_per_beat());
            let raw_end = start + length;
            let end = self.snap_to_subdivision(raw_end, subs);
            self.loop_state.start = start;
            self.loop_state.end = end;
            self.playback.moved();
        }

        // Always sync loop length index for UI (even when loop not active)
        self.sync_loop_atomic();
    }

    // --- Stem controls ---

    /// Get a reference to a stem's state
    pub fn stem(&self, stem: Stem) -> &StemState {
        &self.stems[stem as usize]
    }

    /// Get a mutable reference to a stem's state
    pub fn stem_mut(&mut self, stem: Stem) -> &mut StemState {
        &mut self.stems[stem as usize]
    }

    /// Toggle mute for a stem
    pub fn toggle_stem_mute(&mut self, stem: Stem) {
        let state = &mut self.stems[stem as usize];
        state.muted = !state.muted;
    }

    /// Set mute state for a stem (explicit set, not toggle)
    pub fn set_stem_mute(&mut self, stem: Stem, muted: bool) {
        let state = &mut self.stems[stem as usize];
        state.muted = muted;
    }

    /// Toggle solo for a stem
    pub fn toggle_stem_solo(&mut self, stem: Stem) {
        let state = &mut self.stems[stem as usize];
        state.soloed = !state.soloed;
    }

    /// Set solo state for a stem (explicit set, not toggle)
    pub fn set_stem_solo(&mut self, stem: Stem, soloed: bool) {
        let state = &mut self.stems[stem as usize];
        state.soloed = soloed;
    }

    /// Get a reference to a stem's multiband container by index
    pub fn stem_multiband(&self, index: usize) -> Option<&MultibandHost> {
        self.stems.get(index).map(|s| s.fx.host())
    }

    /// Get a mutable reference to a stem's multiband container by index
    pub fn stem_multiband_mut(&mut self, index: usize) -> Option<&mut MultibandHost> {
        self.stems.get_mut(index).map(|s| s.fx.host_mut())
    }

    /// Reset a stem's multiband host to default state (single band, no effects)
    ///
    /// Used when disabling audio preview in mesh-cue to return the stem to a clean
    /// processing state with no effects applied.
    pub fn reset_multiband(&mut self, stem: Stem) {
        self.swap_multiband(stem, Box::new(MultibandHost::new(MAX_BUFFER_SIZE)));
    }

    /// Replace a stem's effects with a fully built chain.
    ///
    /// This is the receiving end of the PresetLoader's background building.
    /// The old chain plays out and is then freed outside of the audio thread.
    pub fn swap_multiband(&mut self, stem: Stem, multiband: Box<MultibandHost>) {
        self.stems[stem as usize].fx.swap(multiband);
    }

    /// Take an effect chain that has played out and can be freed
    pub fn take_finished_chain(&mut self) -> Option<Box<MultibandHost>> {
        self.stems.iter_mut().find_map(|s| s.fx.take_finished())
    }

    /// Whether effects still sound without input
    pub fn is_ringing(&self) -> bool {
        self.stems.iter().any(StemState::is_ringing)
    }

    /// Trigger hot cue (for UI compatibility)
    pub fn trigger_hot_cue(&mut self, slot: usize) {
        self.hot_cue_press(slot);
    }

    /// Set hot cue at current position (snapped to nearest beat)
    pub fn set_hot_cue(&mut self, slot: usize) {
        if slot < HOT_CUE_SLOTS && self.track.is_some() {
            let snapped_pos = self.snap_to_beat(self.position);
            self.hot_cues[slot] = Some(HotCue {
                position: snapped_pos,
                label: format!("Cue {}", slot + 1),
                color: None,
            });
        }
    }

    /// Set hot cue at a specific position (no snapping)
    ///
    /// Used when the caller has already snapped to a beat grid
    /// (e.g., when the UI has a more up-to-date beat grid than the Deck)
    pub fn set_hot_cue_position(&mut self, slot: usize, position: usize) {
        if slot < HOT_CUE_SLOTS {
            self.hot_cues[slot] = Some(HotCue {
                position,
                label: format!("Cue {}", slot + 1),
                color: None,
            });
        }
    }

    /// Clear hot cue (for UI compatibility)
    pub fn clear_hot_cue(&mut self, slot: usize) {
        if slot < HOT_CUE_SLOTS {
            self.hot_cues[slot] = None;
        }
    }

    /// Loop in - start loop at current position
    pub fn loop_in(&mut self) {
        if self.track.is_some() {
            self.loop_state.start = self.position;
            self.playback.moved();
            self.sync_loop_atomic();
        }
    }

    /// Loop out - end loop at current position and activate
    pub fn loop_out(&mut self) {
        if self.track.is_some() {
            self.loop_state.end = self.position;
            self.loop_state.active = true;
            self.playback.moved();
            self.sync_loop_atomic();
        }
    }

    /// Turn loop off
    pub fn loop_off(&mut self) {
        self.loop_state.active = false;
        self.playback.moved();
        self.sync_loop_atomic();
    }

    /// Check if loop is currently active
    pub fn is_loop_active(&self) -> bool {
        self.loop_state.active
    }

    /// Get loop bounds (start, end) as sample positions
    pub fn loop_bounds(&self) -> (usize, usize) {
        (self.loop_state.start, self.loop_state.end)
    }

    /// Set loop bounds and activate the loop
    ///
    /// Used for recalling saved loops - sets exact positions without snapping.
    pub fn set_loop(&mut self, start: usize, end: usize) {
        self.loop_state.start = start;
        self.loop_state.end = end;
        self.loop_state.active = true;
        self.playback.moved();
        self.sync_loop_atomic();
    }

    /// Check if any stem is soloed
    fn any_stem_soloed(&self) -> bool {
        self.stems.iter().any(|s| s.soloed)
    }

    // --- Audio processing ---

    /// Snapshot of what this deck plays
    fn timeline(&self) -> Option<Timeline> {
        let track = self.track.as_ref()?;
        Some(Timeline {
            stems: track.stems.clone(),
            linked: std::array::from_fn(|i| {
                let link = &self.stem_links[i];
                link.linked
                    .as_ref()
                    .filter(|_| link.use_linked)
                    .map(|info| LinkedSource { buffer: info.buffer.clone(), gain: link.gain })
            }),
            slicers: std::array::from_fn(|i| *self.slicer_states[i].pattern()),
            looping: self.active_loop(),
        })
    }

    fn active_loop(&self) -> Option<(usize, usize)> {
        self.loop_state.active.then_some((self.loop_state.start, self.loop_state.end))
    }

    fn speed(&self) -> Speed {
        Speed { ratio: self.stretch_ratio, transpose: self.current_transpose as f32 }
    }

    /// Whether the track is running (not stopped, not scratched)
    fn is_running(&self) -> bool {
        self.state != PlayState::Stopped && !self.scratch.active
    }

    /// Take a head back that was filled in the background
    pub(crate) fn receive_head(&mut self, filled: FilledHead) {
        self.playback.receive(filled);
    }

    /// First step of each buffer: get everything ready that sounds in it.
    /// Hands work to the filler, so decks do this one after another.
    pub(crate) fn prepare(&mut self, now: Moment, filler: &mut HeadFiller) {
        let Some(timeline) = self.timeline() else { return };
        if self.scratch.active {
            // The scratch reads the track itself
            self.playback.stop();
            return;
        }
        let (speed, running) = (self.speed(), self.is_running());
        self.position = self.playback.prepare(&timeline, self.position, speed, running, now, filler);
    }

    /// Second step: render the stretched stems and move the position on.
    /// Touches only this deck, so decks run in parallel.
    pub(crate) fn render(&mut self, frames: usize) {
        for buffer in &mut self.stem_buffers {
            buffer.set_len_from_capacity(frames);
            buffer.fill_silence();
        }
        let scratching = self.render_scratch(frames);
        self.playing_audio = scratching || self.playback.is_audible() || self.is_running();

        // Without a track only the end of the last one can still fade out
        let running = self.is_running() && self.track.is_some();
        let looping = self.active_loop();
        let speed = self.speed();
        let progress = self.playback.render(&mut self.stem_buffers, frames, looping, self.position, speed, running);
        if !running {
            return;
        }

        self.position = progress.position;
        // Where the playhead would be without the loop
        if self.slip_enabled && self.loop_state.active {
            if let Some(slip) = &mut self.slip_position {
                *slip += progress.advanced;
            }
        }
        for slicer in &mut self.slicer_states {
            slicer.update(self.position);
        }

        // End of track
        let duration = self.track.as_ref().map_or(0, |t| t.duration_samples);
        if self.position >= duration {
            self.state = PlayState::Stopped;
            self.jump(duration.saturating_sub(1));
            self.sync_state_atomic();
        }
        self.sync_position_atomic();
    }

    /// Scratch audio goes around the time stretcher, so it follows the hand
    /// at once. Returns whether there was any.
    fn render_scratch(&mut self, frames: usize) -> bool {
        let Some(track) = &self.track else { return false };
        // Fade: frames so far, and whether it goes in or out
        let (position, speed, faded, fades_in);
        if self.scratch.active {
            let (moving, velocity, from) = self.scratch.update(frames);
            let started = self.scratch_frames;
            self.scratch_frames += frames;
            if !moving {
                return true;
            }
            (position, speed, faded, fades_in) = (from, velocity, started, true);
        } else if let Some((from, velocity, done)) = self.scratch_tail.take() {
            if done + frames < SCRATCH_FADE {
                self.scratch_tail = Some((from + velocity * frames as f64, velocity, done + frames));
            }
            (position, speed, faded, fades_in) = (from, velocity, done, false);
        } else {
            return false;
        }
        for (i, buffer) in self.stem_buffers.iter_mut().enumerate() {
            let link = &self.stem_links[i];
            let (source, gain) = match link.linked.as_ref().filter(|_| link.use_linked) {
                Some(info) => (info.buffer.as_slice(), link.gain),
                None => (track.stems.get(Stem::ALL[i]).as_slice(), 1.0),
            };
            super::scratch::process_scratch_stem(buffer, source, position, speed, self.scratch.interpolation);
            for (n, sample) in buffer.iter_mut().enumerate() {
                let level = rise(faded + n, SCRATCH_FADE);
                *sample = sample.scale(gain * if fades_in { level } else { 1.0 - level });
            }
        }
        true
    }

    /// Third step: mute/solo and effects, one job per stem
    pub(crate) fn stem_jobs(&mut self) -> [StemJob<'_>; NUM_STEMS] {
        let any_soloed = self.any_stem_soloed();
        let playing = self.playing_audio;
        let mut stems = self.stems.iter_mut().zip(self.stem_buffers.iter_mut());
        std::array::from_fn(|_| {
            let (state, buffer) = stems.next().expect("one buffer per stem");
            let audible = !state.muted && (!any_soloed || state.soloed);
            StemJob { state, buffer, target: if audible { 1.0 } else { 0.0 }, playing }
        })
    }

    /// The processed stems of the current buffer
    pub(crate) fn stem_buffers_mut(&mut self) -> &mut [StereoBuffer; NUM_STEMS] {
        &mut self.stem_buffers
    }

    /// Get the maximum latency across all stem multiband containers
    pub fn max_stem_latency(&self) -> u32 {
        self.stems
            .iter()
            .map(|s| s.fx.host().latency_samples())
            .max()
            .unwrap_or(0)
    }

    // ────────────────────────────────────────────────────────────────────────────────
    // Linked Stems
    // ────────────────────────────────────────────────────────────────────────────────

    /// Get the drop marker position for this track
    ///
    /// Returns None if no drop marker is set.
    pub fn drop_marker(&self) -> Option<u64> {
        self.drop_marker
    }

    /// Set a linked stem for a stem slot
    ///
    /// The linked stem info should already be pre-stretched to match
    /// this deck's BPM when this is called.
    ///
    /// Note: Uses `self.host_lufs` which may be stale in async contexts.
    /// Prefer `set_linked_stem_with_host_lufs()` when the host LUFS is known.
    pub fn set_linked_stem(&mut self, stem_idx: usize, info: super::LinkedStemInfo) {
        if stem_idx >= NUM_STEMS {
            return;
        }
        self.stem_links[stem_idx].set_linked(info);
        if self.stem_links[stem_idx].use_linked {
            self.playback.content_changed();
        }
        // Calculate gain correction based on host and linked LUFS
        self.stem_links[stem_idx].update_gain(self.host_lufs);
        self.linked_stem_atomics.sync_from_stem_link(stem_idx, &self.stem_links[stem_idx]);
    }

    /// Set a linked stem with explicit host LUFS (avoids race conditions)
    ///
    /// This variant uses an explicitly passed host_lufs value instead of
    /// `self.host_lufs`, which avoids race conditions when the linked stem
    /// loads asynchronously after the host track.
    ///
    /// The linked stem info should already be pre-stretched to match
    /// this deck's BPM when this is called.
    pub fn set_linked_stem_with_host_lufs(
        &mut self,
        stem_idx: usize,
        info: super::LinkedStemInfo,
        host_lufs: Option<f32>,
    ) {
        if stem_idx >= NUM_STEMS {
            return;
        }
        self.stem_links[stem_idx].set_linked(info);
        if self.stem_links[stem_idx].use_linked {
            self.playback.content_changed();
        }
        // Calculate gain correction using explicitly passed host LUFS
        self.stem_links[stem_idx].update_gain(host_lufs);
        self.linked_stem_atomics.sync_from_stem_link(stem_idx, &self.stem_links[stem_idx]);
    }

    /// Toggle a linked stem between original and linked
    ///
    /// Returns the new state (true = linked is active, false = original is active).
    /// Returns false if no linked stem exists for this slot.
    pub fn toggle_linked_stem(&mut self, stem_idx: usize) -> bool {
        if stem_idx >= NUM_STEMS {
            return false;
        }
        let before = self.stem_links[stem_idx].is_linked_active();
        let result = self.stem_links[stem_idx].toggle();
        if self.stem_links[stem_idx].is_linked_active() != before {
            self.playback.content_changed();
        }
        self.linked_stem_atomics.sync_from_stem_link(stem_idx, &self.stem_links[stem_idx]);
        result
    }

    /// Get a reference to a stem link
    pub fn stem_link(&self, stem_idx: usize) -> Option<&StemLink> {
        self.stem_links.get(stem_idx)
    }

    /// Get a mutable reference to a stem link
    pub fn stem_link_mut(&mut self, stem_idx: usize) -> Option<&mut StemLink> {
        self.stem_links.get_mut(stem_idx)
    }

    /// Check if any stem has a linked stem
    pub fn has_any_linked_stem(&self) -> bool {
        self.stem_links.iter().any(|link| link.has_linked())
    }

    /// Check if any linked stem is currently active
    pub fn has_any_active_linked_stem(&self) -> bool {
        self.stem_links.iter().any(|link| link.is_linked_active())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deck_creation() {
        let deck = Deck::new(DeckId::new(0));
        assert!(!deck.has_track());
        assert_eq!(deck.state(), PlayState::Stopped);
        assert_eq!(deck.position(), 0);
    }

    #[test]
    fn test_loop_state() {
        let mut loop_state = LoopState::default();
        assert_eq!(loop_state.length_beats(), 0.125); // First element (1/8 beat)

        loop_state.increase_length();
        assert_eq!(loop_state.length_beats(), 0.25);

        loop_state.increase_length();
        assert_eq!(loop_state.length_beats(), 0.5);

        loop_state.increase_length();
        assert_eq!(loop_state.length_beats(), 1.0);

        loop_state.decrease_length();
        assert_eq!(loop_state.length_beats(), 0.5);
    }

    #[test]
    fn test_hot_cue_operations() {
        let mut deck = Deck::new(DeckId::new(0));

        // Without a track, hot cue operations should be no-ops
        deck.hot_cue_press(0);
        assert!(deck.hot_cue(0).is_none());

        // Test with shift to delete (should be no-op on empty slot)
        deck.set_shift(true);
        deck.hot_cue_press(0);
        assert!(deck.hot_cue(0).is_none());
    }
}
