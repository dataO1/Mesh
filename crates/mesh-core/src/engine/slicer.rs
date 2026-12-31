//! Stem Slicer - Real-time audio remixing by rearranging slice playback order
//!
//! The slicer divides a configurable buffer window (1/4/8/16 bars) into 16 equal slices.
//! Users can rearrange playback order via manual triggering (slices 0-7) or by loading
//! one of 8 preset patterns. The playhead remains locked to the deck's background playhead,
//! but the slicer remaps which slice content plays at each timing position.
//!
//! # Architecture
//!
//! The slicer works on track positions, so it sits in the reader, before the
//! time stretcher:
//! ```text
//! Track → [SLICER] → time stretch → effects → mixer
//! ```
//!
//! The reader runs ahead of what is heard and can read the same position more
//! than once. [`SlicerPattern`] is therefore a plain value: reading a position
//! never changes it and always gives the same samples. [`SlicerState`] handles
//! the buttons and builds the pattern.
//!
//! # Modes
//!
//! - **Manual mode**: Buttons 0-7 trigger individual slices, pattern is editable
//! - **Preset mode**: Pattern loaded from config presets, individual triggers disabled
//!
//! # Queue Behavior
//!
//! The 16-slot queue determines playback order. Initially [0,1,2...15] for
//! normal playback. Presets provide pre-defined 16-step patterns.
//! Two algorithms are supported for manual triggering:
//! - **FIFO Rotate**: Oldest entry removed, new slice added to end
//! - **Replace Current**: New slice replaces the currently playing position
//!
//! The queue persists until explicitly cleared (shift+slicer).

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use crate::types::StereoSample;

/// Number of slices in the slicer buffer (always 16)
pub const SLICER_NUM_SLICES: usize = 16;

/// Default buffer size in bars
pub const SLICER_DEFAULT_BARS: u32 = 4;

/// Maximum number of simultaneous slices per step (polyphonic layers)
pub const MAX_SLICE_LAYERS: usize = 2;

/// Special slice value indicating muted/silent step
pub const MUTED_SLICE: u8 = 255;

/// Number of stems
pub const NUM_STEMS: usize = 4;

// =============================================================================
// Step and Sequence Types
// =============================================================================

/// A single step in the slicer sequence
///
/// Each step can play up to MAX_SLICE_LAYERS slices simultaneously (polyphonic),
/// with independent velocity control per layer. This enables:
/// - Ghost notes (low velocity hits)
/// - Layered sounds (kick + hi-hat on same step)
/// - Muted steps for rhythmic gaps (with release fade)
#[derive(Debug, Clone, Copy)]
pub struct SliceStep {
    /// Slice indices for each layer (MUTED_SLICE = muted/unused)
    /// Layer 0 is primary, additional layers are optional polyphonic overlays
    pub slices: [u8; MAX_SLICE_LAYERS],
    /// Velocity for each layer (0.0-1.0, linear amplitude multiplier)
    /// 1.0 = full velocity, 0.0 = silent
    pub velocities: [f32; MAX_SLICE_LAYERS],
}

impl Default for SliceStep {
    fn default() -> Self {
        Self {
            slices: [MUTED_SLICE; MAX_SLICE_LAYERS],
            velocities: [0.0; MAX_SLICE_LAYERS],
        }
    }
}

impl SliceStep {
    /// Create a simple step with a single slice at full velocity
    pub fn single(slice: u8) -> Self {
        Self {
            slices: [slice, MUTED_SLICE],
            velocities: [1.0, 0.0],
        }
    }

    /// Create a step with a single slice at specified velocity
    pub fn with_velocity(slice: u8, velocity: f32) -> Self {
        Self {
            slices: [slice, MUTED_SLICE],
            velocities: [velocity, 0.0],
        }
    }

    /// Create a muted step (silence)
    pub fn muted() -> Self {
        Self::default()
    }

    /// Check if this step is completely muted (no audible layers)
    #[inline]
    pub fn is_muted(&self) -> bool {
        for i in 0..MAX_SLICE_LAYERS {
            if self.slices[i] != MUTED_SLICE && self.velocities[i] > 0.0 {
                return false;
            }
        }
        true
    }
}

/// 16-step pattern for a single stem
///
/// Contains all step information including layers and velocities.
/// Used both for runtime state and preset storage.
#[derive(Debug, Clone)]
pub struct StepSequence {
    /// The 16 steps in this sequence
    pub steps: [SliceStep; SLICER_NUM_SLICES],
}

impl Default for StepSequence {
    fn default() -> Self {
        Self::sequential()
    }
}

impl StepSequence {
    /// Create a sequential sequence [0,1,2,...,15] at full velocity
    pub fn sequential() -> Self {
        let mut steps = [SliceStep::default(); SLICER_NUM_SLICES];
        for i in 0..SLICER_NUM_SLICES {
            steps[i] = SliceStep::single(i as u8);
        }
        Self { steps }
    }

    /// Create from a simple slice array (legacy format, full velocity)
    pub fn from_slice_array(slices: &[u8; SLICER_NUM_SLICES]) -> Self {
        let mut steps = [SliceStep::default(); SLICER_NUM_SLICES];
        for i in 0..SLICER_NUM_SLICES {
            steps[i] = SliceStep::single(slices[i]);
        }
        Self { steps }
    }

    /// Get slice indices as simple array (for atomics packing)
    pub fn to_slice_array(&self) -> [u8; SLICER_NUM_SLICES] {
        let mut result = [0u8; SLICER_NUM_SLICES];
        for i in 0..SLICER_NUM_SLICES {
            result[i] = self.steps[i].slices[0];
        }
        result
    }
}

/// A slicer preset that defines patterns for all stems
///
/// When loaded via preset button, each stem gets its own pattern (or bypass).
/// This enables coherent drum+bass combos in a single preset button.
///
/// Example: Preset 1 might have:
/// - Drums: half-time pattern with ghost notes
/// - Bass: complementary bass line
/// - Vocals: None (bypass - plays original)
/// - Other: None (bypass)
#[derive(Debug, Clone)]
pub struct SlicerPreset {
    /// Per-stem patterns (None = bypass slicer for this stem)
    /// Index order: [Vocals, Drums, Bass, Other]
    pub stems: [Option<StepSequence>; NUM_STEMS],
}

impl Default for SlicerPreset {
    fn default() -> Self {
        Self {
            stems: [None, None, None, None],
        }
    }
}

impl SlicerPreset {
    /// Create a preset that applies the same pattern to specified stems
    pub fn for_stems(sequence: StepSequence, stem_mask: [bool; NUM_STEMS]) -> Self {
        Self {
            stems: [
                if stem_mask[0] { Some(sequence.clone()) } else { None },
                if stem_mask[1] { Some(sequence.clone()) } else { None },
                if stem_mask[2] { Some(sequence.clone()) } else { None },
                if stem_mask[3] { Some(sequence) } else { None },
            ],
        }
    }

    /// Create from legacy format: simple slice array applied to drums only
    pub fn drums_only(slices: &[u8; SLICER_NUM_SLICES]) -> Self {
        Self {
            stems: [
                None,
                Some(StepSequence::from_slice_array(slices)),
                None,
                None,
            ],
        }
    }
}

/// Lock-free slicer state for UI access
///
/// This struct contains atomic fields that can be read by the UI thread
/// without acquiring a mutex lock. The audio thread writes to these atomics
/// whenever the slicer state changes.
pub struct SlicerAtomics {
    /// Whether the slicer is active
    pub active: AtomicBool,
    /// Current buffer start position in samples
    pub buffer_start: AtomicU64,
    /// Current buffer end position in samples
    pub buffer_end: AtomicU64,
    /// Current playback queue packed as 16 u8 values into two u64s
    /// queue_low holds steps 0-7, queue_high holds steps 8-15
    pub queue_low: AtomicU64,
    pub queue_high: AtomicU64,
    /// Current slice index being played (0-15)
    pub current_slice: AtomicU8,
}

impl SlicerAtomics {
    /// Create new atomic state with defaults
    pub fn new() -> Self {
        let (low, high) = Self::pack_queue(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        Self {
            active: AtomicBool::new(false),
            buffer_start: AtomicU64::new(0),
            buffer_end: AtomicU64::new(0),
            queue_low: AtomicU64::new(low),
            queue_high: AtomicU64::new(high),
            current_slice: AtomicU8::new(0),
        }
    }

    /// Pack 16 u8 values into two u64s for atomic storage
    /// Returns (low, high) where low contains elements 0-7 and high contains 8-15
    #[inline]
    pub fn pack_queue(queue: &[u8; SLICER_NUM_SLICES]) -> (u64, u64) {
        let mut low = 0u64;
        let mut high = 0u64;
        for i in 0..8 {
            low |= (queue[i] as u64) << (i * 8);
            high |= (queue[i + 8] as u64) << (i * 8);
        }
        (low, high)
    }

    /// Unpack two u64s into 16 u8 values
    #[inline]
    pub fn unpack_queue(low: u64, high: u64) -> [u8; SLICER_NUM_SLICES] {
        let mut queue = [0u8; SLICER_NUM_SLICES];
        for i in 0..8 {
            queue[i] = ((low >> (i * 8)) & 0xFF) as u8;
            queue[i + 8] = ((high >> (i * 8)) & 0xFF) as u8;
        }
        queue
    }

    /// Check if slicer is active (lock-free)
    #[inline]
    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    /// Get buffer start position (lock-free)
    #[inline]
    pub fn buffer_start(&self) -> u64 {
        self.buffer_start.load(Ordering::Relaxed)
    }

    /// Get buffer end position (lock-free)
    #[inline]
    pub fn buffer_end(&self) -> u64 {
        self.buffer_end.load(Ordering::Relaxed)
    }

    /// Get current slice index (lock-free)
    #[inline]
    pub fn current_slice(&self) -> u8 {
        self.current_slice.load(Ordering::Relaxed)
    }

    /// Get unpacked queue (lock-free)
    #[inline]
    pub fn queue(&self) -> [u8; SLICER_NUM_SLICES] {
        let low = self.queue_low.load(Ordering::Relaxed);
        let high = self.queue_high.load(Ordering::Relaxed);
        Self::unpack_queue(low, high)
    }
}

impl Default for SlicerAtomics {
    fn default() -> Self {
        Self::new()
    }
}

/// One slot of the slicer window, in track positions
#[derive(Debug, Clone, Copy, PartialEq)]
struct Slot {
    index: usize,
    start: usize,
    end: usize,
    /// Start of the window the slot belongs to
    window: f64,
}

/// Plays one slice from its beginning, once, until the end of the slot in
/// which it was triggered
#[derive(Debug, Clone, Copy)]
struct OneShot {
    start: usize,
    end: usize,
    slice: u8,
    /// Start of that slot, and what it played up to the press
    slot_start: usize,
    previous: SliceStep,
}

/// Everything needed to read sliced audio at any track position
#[derive(Debug, Clone, Copy)]
pub struct SlicerPattern {
    enabled: bool,
    /// Before this position the track plays normally
    active_from: usize,
    steps: [SliceStep; SLICER_NUM_SLICES],
    bars: u32,
    /// Start of the first whole window
    first_beat: usize,
    samples_per_beat: f64,
    one_shot: Option<OneShot>,
}

impl SlicerPattern {
    /// Pattern that changes nothing
    pub fn off() -> Self {
        Self {
            enabled: false,
            active_from: 0,
            steps: StepSequence::sequential().steps,
            bars: SLICER_DEFAULT_BARS,
            first_beat: 0,
            samples_per_beat: 0.0,
            one_shot: None,
        }
    }

    /// Whether the pattern can change what is played
    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled && self.samples_per_beat > 0.0
    }

    /// Window length in samples. Kept exact, so that windows stay on the beat
    /// grid over the whole track.
    #[inline]
    fn window_len(&self) -> f64 {
        self.samples_per_beat * 4.0 * self.bars as f64
    }

    /// Start of a slice's content within the window that starts at `window`
    #[inline]
    fn slice_start(&self, window: f64, slice: usize) -> usize {
        (window + slice as f64 * self.window_len() / SLICER_NUM_SLICES as f64).round() as usize
    }

    /// The slot that a position belongs to. None before the first beat.
    fn slot_at(&self, position: usize) -> Option<Slot> {
        if position < self.first_beat || self.samples_per_beat <= 0.0 {
            return None;
        }
        let len = self.window_len();
        let slice_len = len / SLICER_NUM_SLICES as f64;
        let relative = (position - self.first_beat) as f64;
        let mut slot = (relative / slice_len) as usize;
        // Slot borders are rounded to whole samples
        let border = |slot: usize| {
            let (w, i) = (slot / SLICER_NUM_SLICES, slot % SLICER_NUM_SLICES);
            self.slice_start(self.first_beat as f64 + w as f64 * len, i)
        };
        if position < border(slot) {
            slot -= 1;
        } else if position >= border(slot + 1) {
            slot += 1;
        }
        Some(Slot {
            index: slot % SLICER_NUM_SLICES,
            start: border(slot),
            end: border(slot + 1),
            window: self.first_beat as f64 + (slot / SLICER_NUM_SLICES) as f64 * len,
        })
    }

    /// Fill `out` with the audio for the positions from `position` on.
    /// `source` is the whole stem.
    pub fn read(&self, source: &[StereoSample], position: usize, out: &mut [StereoSample]) {
        let mut done = 0;
        while done < out.len() {
            let pos = position + done;
            let slot = if pos >= self.active_from { self.slot_at(pos) } else { None };
            let Some(slot) = slot else {
                // Normal playback until the slicer starts
                let start = if pos < self.first_beat { self.first_beat } else { self.active_from };
                let until = if self.samples_per_beat > 0.0 && start > pos { start - pos } else { usize::MAX };
                let run = until.min(out.len() - done);
                copy_from_source(source, pos, &mut out[done..done + run]);
                done += run;
                continue;
            };

            let mut run = (slot.end - pos).min(out.len() - done);
            let mut step = self.steps[slot.index];
            if let Some(shot) = self.one_shot {
                if (shot.start..shot.end).contains(&pos) {
                    run = run.min(shot.end - pos);
                    let from = self.slice_start(slot.window, shot.slice as usize) + (pos - shot.start);
                    copy_from_source(source, from, &mut out[done..done + run]);
                    done += run;
                    continue;
                }
                if (shot.slot_start..shot.start).contains(&pos) {
                    run = run.min(shot.start - pos);
                    step = shot.previous;
                }
            }
            self.read_step(source, &slot, &step, pos, &mut out[done..done + run]);
            done += run;
        }
    }

    /// Mix the layers of one step. `out` lies within the slot.
    fn read_step(
        &self,
        source: &[StereoSample],
        slot: &Slot,
        step: &SliceStep,
        pos: usize,
        out: &mut [StereoSample],
    ) {
        let within = pos - slot.start;
        out.fill(StereoSample::silence());
        for (&slice, &velocity) in step.slices.iter().zip(&step.velocities) {
            if slice as usize >= SLICER_NUM_SLICES || velocity <= 0.0 {
                continue;
            }
            let from = self.slice_start(slot.window, slice as usize) + within;
            for (o, s) in out.iter_mut().zip(source.get(from..).unwrap_or(&[])) {
                o.left += s.left * velocity;
                o.right += s.right * velocity;
            }
        }

        // Fade out over the last quarter when the next step is muted
        if self.steps[(slot.index + 1) % SLICER_NUM_SLICES].is_muted() {
            let len = slot.end - slot.start;
            let fade = (len / 4).max(1);
            for (i, o) in out.iter_mut().enumerate() {
                let left = len - (within + i);
                if left < fade {
                    *o = o.scale(left as f32 / fade as f32);
                }
            }
        }
    }
}

/// Copy track audio, silence outside of the track
#[inline]
pub(super) fn copy_from_source(source: &[StereoSample], from: usize, out: &mut [StereoSample]) {
    let available = source.len().saturating_sub(from).min(out.len());
    if available > 0 {
        out[..available].copy_from_slice(&source[from..from + available]);
    }
    out[available..].fill(StereoSample::silence());
}

/// Per-stem slicer controls
pub struct SlicerState {
    pattern: SlicerPattern,
    /// The "1" of the track, where a window starts
    downbeat: usize,
    atomics: Arc<SlicerAtomics>,
}

impl SlicerState {
    /// Create a new slicer state with default configuration
    pub fn new() -> Self {
        Self { pattern: SlicerPattern::off(), downbeat: 0, atomics: Arc::new(SlicerAtomics::new()) }
    }

    /// Get a reference to the atomics for lock-free UI access
    pub fn atomics(&self) -> Arc<SlicerAtomics> {
        Arc::clone(&self.atomics)
    }

    /// Whether the slicer is on or waiting for its first beat
    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.pattern.enabled
    }

    /// The current pattern
    pub fn pattern(&self) -> &SlicerPattern {
        &self.pattern
    }

    /// Set the track's beat grid. One window starts at `downbeat`, the others
    /// before and after it.
    pub fn set_grid(&mut self, downbeat: usize, samples_per_beat: f64) {
        self.downbeat = downbeat;
        self.pattern.samples_per_beat = samples_per_beat;
        self.align();
    }

    /// Find the first window of the track
    fn align(&mut self) {
        let len = self.pattern.window_len();
        self.pattern.first_beat = if len > 0.0 {
            // Half a sample of tolerance, so that rounding does not skip a window
            let windows_before = ((self.downbeat as f64 + 0.5) / len).floor();
            (self.downbeat as f64 - windows_before * len).round().max(0.0) as usize
        } else {
            self.downbeat
        };
    }

    /// Switch the slicer on or off.
    ///
    /// While playing, pass the heard position: the slicer then starts on the
    /// next beat. With None it is active at once.
    pub fn set_enabled(&mut self, enabled: bool, playing_at: Option<usize>) {
        if enabled && !self.pattern.enabled {
            let p = &self.pattern;
            self.pattern.active_from = match playing_at {
                Some(pos) if p.samples_per_beat > 0.0 && pos >= p.first_beat => {
                    let beat = ((pos - p.first_beat) as f64 / p.samples_per_beat).floor() + 1.0;
                    p.first_beat + (beat * p.samples_per_beat).round() as usize
                }
                _ => 0,
            };
        }
        self.pattern.enabled = enabled;
        if !enabled {
            self.pattern.one_shot = None;
        }
        self.atomics.active.store(enabled, Ordering::Relaxed);
    }

    /// Start of the slicer while it waits for its first beat (0 = running)
    pub fn active_from(&self) -> usize {
        self.pattern.active_from
    }

    /// Stop waiting for the next beat
    pub fn activate_now(&mut self) {
        self.pattern.active_from = 0;
    }

    /// Set the buffer size in bars (1, 4, 8, or 16)
    pub fn set_buffer_bars(&mut self, bars: u32) {
        self.pattern.bars = bars.clamp(1, 16);
        self.align();
    }

    /// Get the current buffer size in bars
    pub fn buffer_bars(&self) -> u32 {
        self.pattern.bars
    }

    /// Reset the sequence to default order [0, 1, 2, ..., 15] at full velocity
    pub fn reset_queue(&mut self) {
        self.load_sequence(StepSequence::sequential());
    }

    /// Load a step sequence
    pub fn load_sequence(&mut self, sequence: StepSequence) {
        self.pattern.steps = sequence.steps;
        self.sync_queue();
    }

    /// Load from a simple slice array (legacy format, full velocity)
    pub fn load_preset(&mut self, preset: [u8; 16]) {
        self.load_sequence(StepSequence::from_slice_array(&preset));
    }

    /// Shift + pad: put a slice into the slot that is heard now, and play it
    /// from its beginning right away.
    ///
    /// Pads 0-7 mean slices 0-7 in the first half of the window and slices
    /// 8-15 in the second half.
    pub fn trigger_pad(&mut self, position: usize, pad: usize) {
        let Some(slot) = self.pattern.slot_at(position) else { return };
        let slice = if slot.index < 8 { pad.min(7) } else { (pad + 8).min(15) } as u8;
        self.pattern.one_shot = Some(OneShot {
            start: position,
            end: slot.end,
            slice,
            slot_start: slot.start,
            previous: self.pattern.steps[slot.index],
        });
        self.pattern.steps[slot.index] = SliceStep::single(slice);
        self.sync_queue();
    }

    /// Update the display values and drop what lies in the past.
    /// Call once per buffer with the heard position.
    pub fn update(&mut self, position: usize) {
        if !self.pattern.enabled {
            return;
        }
        if position >= self.pattern.active_from {
            self.pattern.active_from = 0;
        }
        if self.pattern.one_shot.is_some_and(|shot| !(shot.start..shot.end).contains(&position)) {
            self.pattern.one_shot = None;
        }
        let Some(slot) = self.pattern.slot_at(position) else { return };
        let slice = match self.pattern.one_shot {
            Some(shot) => shot.slice,
            None => self.pattern.steps[slot.index].slices[0],
        };
        let window_end = slot.window + self.pattern.window_len();
        self.atomics.current_slice.store(slice, Ordering::Relaxed);
        self.atomics.buffer_start.store(slot.window.round() as u64, Ordering::Relaxed);
        self.atomics.buffer_end.store(window_end.round() as u64, Ordering::Relaxed);
    }

    fn sync_queue(&self) {
        let (low, high) = SlicerAtomics::pack_queue(&self.sequence().to_slice_array());
        self.atomics.queue_low.store(low, Ordering::Relaxed);
        self.atomics.queue_high.store(high, Ordering::Relaxed);
    }

    /// Get the current sequence
    pub fn sequence(&self) -> StepSequence {
        StepSequence { steps: self.pattern.steps }
    }
}

impl Default for SlicerState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sample carries its own position
    fn ramp(len: usize) -> Vec<StereoSample> {
        (0..len).map(|i| StereoSample::new(i as f32, -(i as f32))).collect()
    }

    /// 1 bar window, 16 slices of 1000 samples
    fn slicer(first_beat: usize) -> SlicerState {
        let mut s = SlicerState::new();
        s.set_buffer_bars(1);
        s.set_grid(first_beat, 4000.0);
        s.set_enabled(true, None);
        s
    }

    fn at(s: &SlicerState, source: &[StereoSample], pos: usize) -> f32 {
        let mut out = [StereoSample::silence()];
        s.pattern().read(source, pos, &mut out);
        out[0].left
    }

    #[test]
    fn queue_packing_round_trips() {
        let queue = [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
        let (low, high) = SlicerAtomics::pack_queue(&queue);
        assert_eq!(queue, SlicerAtomics::unpack_queue(low, high));
    }

    #[test]
    fn steps_know_when_they_are_muted() {
        assert!(SliceStep::muted().is_muted());
        assert!(SliceStep::with_velocity(3, 0.0).is_muted());
        assert!(!SliceStep::with_velocity(3, 0.3).is_muted());
    }

    #[test]
    fn sequential_order_changes_nothing() {
        let source = ramp(40_000);
        let s = slicer(500);
        let mut out = vec![StereoSample::silence(); 39_000];
        s.pattern().read(&source, 0, &mut out);
        assert_eq!(out, source[..39_000]);
    }

    #[test]
    fn works_before_the_downbeat_and_keeps_it_on_a_window_start() {
        let source = ramp(200_000);
        // Windows of 16000 samples, the first whole one starts at 2000
        let mut s = slicer(2_000 + 5 * 16_000);
        s.load_preset([1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        assert_eq!(at(&s, &source, 1_999), 1_999.0);
        assert_eq!(at(&s, &source, 2_000), 3_000.0);
        assert_eq!(at(&s, &source, 82_000), 83_000.0);
        // Two bars: windows of 32000, an odd number of old ones fitted before
        s.set_buffer_bars(2);
        assert_eq!(at(&s, &source, 82_000), 84_000.0);
        assert_eq!(at(&s, &source, 18_000), 20_000.0);
        assert_eq!(at(&s, &source, 17_999), 17_999.0);
        s.set_buffer_bars(1);
        assert_eq!(at(&s, &source, 2_000), 3_000.0);
    }

    #[test]
    fn slots_play_the_assigned_slices_in_every_window() {
        let source = ramp(64_000);
        let mut s = slicer(0);
        s.load_preset([1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        assert_eq!(at(&s, &source, 0), 1000.0);
        assert_eq!(at(&s, &source, 999), 1999.0);
        assert_eq!(at(&s, &source, 1500), 500.0);
        assert_eq!(at(&s, &source, 16_250), 17_250.0);
    }

    #[test]
    fn layers_mix_with_their_velocities() {
        let source = ramp(20_000);
        let mut s = slicer(0);
        let mut seq = StepSequence::sequential();
        seq.steps[0] = SliceStep { slices: [2, 4], velocities: [0.5, 0.25] };
        s.load_sequence(seq);
        assert_eq!(at(&s, &source, 100), 2100.0 * 0.5 + 4100.0 * 0.25);
    }

    #[test]
    fn fades_out_before_a_muted_step() {
        let source = vec![StereoSample::new(1.0, 1.0); 20_000];
        let mut s = slicer(0);
        let mut seq = StepSequence::sequential();
        seq.steps[1] = SliceStep::muted();
        s.load_sequence(seq);
        assert_eq!(at(&s, &source, 700), 1.0);
        assert!((at(&s, &source, 875) - 0.5).abs() < 0.01);
        assert!(at(&s, &source, 999) < 0.01);
        assert_eq!(at(&s, &source, 1500), 0.0);
    }

    #[test]
    fn waits_for_the_next_beat_while_playing() {
        let source = ramp(64_000);
        let mut s = slicer(0);
        s.set_enabled(false, None);
        s.load_preset([5; 16]);
        s.set_enabled(true, Some(4_100));
        assert_eq!(at(&s, &source, 7_999), 7_999.0);
        assert_eq!(at(&s, &source, 8_000), 5_000.0);
        // Once heard, jumping back stays sliced
        s.update(8_000);
        assert_eq!(at(&s, &source, 7_999), 5_999.0);
    }

    #[test]
    fn pad_plays_from_the_start_of_its_slice_until_the_slot_ends() {
        let source = ramp(64_000);
        let mut s = slicer(0);
        s.trigger_pad(2_300, 6);
        assert_eq!(at(&s, &source, 2_299), 2_299.0);
        assert_eq!(at(&s, &source, 2_300), 6_000.0);
        assert_eq!(at(&s, &source, 2_999), 6_699.0);
        assert_eq!(at(&s, &source, 3_000), 3_000.0);
        // The next round plays the whole slice in that slot
        s.update(3_000);
        assert_eq!(at(&s, &source, 18_300), 22_300.0);
        // Second half of the window: pads mean slices 8-15
        s.trigger_pad(9_500, 0);
        assert_eq!(at(&s, &source, 9_500), 8_000.0);
    }

    #[test]
    fn reading_twice_and_in_any_block_size_gives_the_same() {
        let source = ramp(64_000);
        let mut s = slicer(333);
        s.set_grid(333, 4000.4);
        s.load_preset([3, 3, 1, 9, 4, 15, 6, 0, 8, 2, 10, 11, 5, 13, 14, 7]);
        s.trigger_pad(20_100, 2);
        let mut whole = vec![StereoSample::silence(); 50_000];
        s.pattern().read(&source, 0, &mut whole);
        let mut parts = vec![StereoSample::silence(); 50_000];
        for (i, block) in parts.chunks_mut(37).enumerate() {
            s.pattern().read(&source, i * 37, block);
        }
        assert_eq!(whole, parts);
    }

    #[test]
    fn windows_stay_on_the_beat_grid() {
        // 174 BPM: 16551.72 samples per beat
        let spb = 48_000.0 * 60.0 / 174.0;
        let mut s = SlicerState::new();
        s.set_buffer_bars(4);
        s.set_grid(1000, spb);
        for bar in [4_usize, 100, 200, 400] {
            let beat = 1000.0 + (bar * 4) as f64 * spb;
            let slot = s.pattern().slot_at(beat.round() as usize).unwrap();
            assert_eq!((slot.index, slot.start), (0, beat.round() as usize), "bar {bar}");
        }
    }
}
