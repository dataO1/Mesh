//! Linked Stem Support - Hot-swappable stems from other tracks
//!
//! This module enables DJs to swap individual stems (vocals/drums/bass/other)
//! between tracks while maintaining both in memory for instant toggling.
//!
//! # Architecture
//!
//! Linked stems are injected into the deck processing pipeline BEFORE the slicer:
//! ```text
//! Track.stems → [LINKED STEM INJECTION] → Slicer → MultibandHost → TimeStretch → Mixer
//! ```
//!
//! # BPM Synchronization
//!
//! When a stem is linked, it's pre-stretched to match the host track's BPM.
//! This means:
//! - No per-sample stretching during playback (real-time safe)
//! - Both buffers (original and linked) are ready at the same BPM
//! - Toggle is instant with no audible artifacts
//!
//! # Beat Alignment
//!
//! Linked stems use drop markers for structural alignment:
//! - Each track has a drop marker indicating a reference point (e.g., the drop)
//! - Position mapping: host_offset_from_drop = linked_offset_from_drop
//!
//! # Memory Model
//!
//! - `LinkedStemInfo`: Contains the pre-stretched buffer and metadata
//! - `StemLink`: Per-stem link state (one per stem slot in deck)
//! - `LinkedStemAtomics`: Lock-free state for UI access

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

use basedrop::Shared;

use crate::timestretch::AlignedStretcher;
use crate::types::{StereoBuffer, StereoSample, NUM_STEMS};

/// Maximum threads to use for parallel stretching.
/// Stretch threads run at nice(10) so JACK's SCHED_FIFO audio thread preempts them.
const MAX_STRETCH_THREADS: usize = 8;

/// Minimum segment size for parallel stretching (in samples)
/// Below this, single-threaded is faster due to overhead
const MIN_PARALLEL_SEGMENT: usize = 2_000_000; // ~40 seconds at 48kHz

/// Overlap between the parts of a stem that is stretched in parallel (10 ms)
const SEGMENT_CROSSFADE: usize = 480;

/// Information about a linked stem from another track
#[derive(Clone)]
pub struct LinkedStemInfo {
    /// Pre-stretched buffer of the linked stem (at host track's BPM)
    /// Wrapped in Shared for zero-copy access from both audio engine and UI
    pub buffer: Shared<StereoBuffer>,

    /// Original BPM of the linked track (before stretching)
    pub original_bpm: f64,

    /// Drop marker position in linked track (samples at host BPM after stretching)
    pub drop_marker: u64,

    /// Track name for UI display
    pub track_name: String,

    /// Track path for prepared mode persistence
    pub track_path: Option<PathBuf>,

    /// Source track's integrated LUFS (from WAV file bext chunk)
    /// Used to calculate gain correction when mixing with host track
    pub lufs: Option<f32>,
}

impl LinkedStemInfo {
    /// Create new linked stem info
    pub fn new(
        buffer: Shared<StereoBuffer>,
        original_bpm: f64,
        drop_marker: u64,
        track_name: String,
        track_path: Option<PathBuf>,
        lufs: Option<f32>,
    ) -> Self {
        Self {
            buffer,
            original_bpm,
            drop_marker,
            track_name,
            track_path,
            lufs,
        }
    }

    /// Get the length of the linked stem buffer in samples
    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Check if buffer is empty
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

/// Per-stem link state for a deck
///
/// Each stem slot in a deck has a StemLink that can optionally hold
/// linked stem data from another track.
pub struct StemLink {
    /// The linked stem data (None if no link)
    pub linked: Option<LinkedStemInfo>,

    /// Whether to use the linked stem or original
    /// Only meaningful when `linked` is Some
    pub use_linked: bool,

    /// Pre-computed gain correction for linked stem (linear multiplier)
    /// Calculated from: 10^((host_lufs - linked_lufs) / 20)
    /// Brings the linked stem to the host track's level before deck LUFS compensation
    pub gain: f32,
}

impl StemLink {
    /// Create a new stem link with default state
    pub fn new() -> Self {
        Self {
            linked: None,
            use_linked: false,
            gain: 1.0, // Unity gain (no correction)
        }
    }

    /// Check if a linked stem exists
    pub fn has_linked(&self) -> bool {
        self.linked.is_some()
    }

    /// Check if the linked stem is currently active (being played)
    pub fn is_linked_active(&self) -> bool {
        self.use_linked && self.linked.is_some()
    }

    /// Toggle between original and linked stem
    /// Returns the new state (true = linked, false = original)
    pub fn toggle(&mut self) -> bool {
        if self.linked.is_some() {
            self.use_linked = !self.use_linked;
        }
        self.use_linked
    }

    /// Set linked stem data
    ///
    /// The provided buffer should already be pre-stretched to the host track's BPM.
    pub fn set_linked(&mut self, info: LinkedStemInfo) {
        self.linked = Some(info);
        // Don't auto-activate - user must toggle
        // self.use_linked = false;
    }

    /// Clear the linked stem
    pub fn clear(&mut self) {
        self.linked = None;
        self.use_linked = false;
        self.gain = 1.0; // Reset to unity gain
    }

    /// Calculate and update gain correction based on host and linked LUFS
    ///
    /// The gain brings the linked stem to the host track's level:
    /// - If linked is louder than host: gain < 1.0 (attenuate)
    /// - If linked is quieter than host: gain > 1.0 (boost)
    /// - If either LUFS is missing: gain = 1.0 (no correction)
    ///
    /// After this correction, the deck's overall `lufs_gain` will bring
    /// everything to the target LUFS level.
    pub fn update_gain(&mut self, host_lufs: Option<f32>) {
        let linked_lufs = self.linked.as_ref().and_then(|l| l.lufs);
        log::info!(
            "[LUFS] linked_stem.update_gain: host_lufs={:?}, linked_lufs={:?}",
            host_lufs, linked_lufs
        );
        self.gain = match (host_lufs, linked_lufs) {
            (Some(host), Some(linked)) => {
                let gain = 10.0_f32.powf((host - linked) / 20.0);
                log::info!(
                    "[LUFS] Linked stem gain calculated: host={:.1} LUFS, linked={:.1} LUFS → gain={:.3} ({:+.1} dB)",
                    host, linked, gain, host - linked
                );
                gain
            }
            (None, Some(linked)) => {
                log::warn!(
                    "[LUFS] No host LUFS available, linked={:.1} LUFS → using gain=1.0 (no correction)",
                    linked
                );
                1.0
            }
            (Some(host), None) => {
                log::warn!(
                    "[LUFS] No linked stem LUFS available, host={:.1} LUFS → using gain=1.0 (no correction)",
                    host
                );
                1.0
            }
            (None, None) => {
                log::warn!("[LUFS] Neither host nor linked LUFS available → using gain=1.0 (no correction)");
                1.0
            }
        };
    }
}

impl Default for StemLink {
    fn default() -> Self {
        Self::new()
    }
}

/// Stretch a whole stem from `source_bpm` to `target_bpm`.
///
/// Output sample `n` is source sample `n * target_bpm / source_bpm`: nothing
/// is shifted, so markers only need scaling. Long stems are split over several
/// threads. Each part starts filled with the real audio around its start and
/// is crossfaded into the next one, so the joints are seamless.
pub fn pre_stretch(source: &StereoBuffer, source_bpm: f64, target_bpm: f64) -> StereoBuffer {
    if source_bpm <= 0.0 || target_bpm <= 0.0 || source.is_empty() {
        return source.clone();
    }
    let ratio = target_bpm / source_bpm;
    if (ratio - 1.0).abs() < 0.001 {
        return source.clone();
    }

    let total = (source.len() as f64 / ratio).ceil() as usize;
    let parts = (source.len() / MIN_PARALLEL_SEGMENT).clamp(1, MAX_STRETCH_THREADS);
    let part_len = total.div_ceil(parts);

    let rendered: Vec<Vec<StereoSample>> = thread::scope(|scope| {
        let handles: Vec<_> = (0..parts)
            .map(|i| {
                scope.spawn(move || {
                    // Lower priority, so the audio thread preempts us
                    #[cfg(unix)]
                    unsafe {
                        libc::nice(10);
                    }
                    let start = i * part_len;
                    let end = ((i + 1) * part_len + SEGMENT_CROSSFADE).min(total);
                    stretch_range(source.as_slice(), ratio, start, end)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("Stretch thread panicked")).collect()
    });

    let mut output = StereoBuffer::silence(total);
    let out = output.as_mut_slice();
    for (i, part) in rendered.iter().enumerate() {
        let start = i * part_len;
        for (k, &sample) in part.iter().enumerate() {
            let fade_in = if i > 0 && k < SEGMENT_CROSSFADE {
                (k as f32 + 0.5) / SEGMENT_CROSSFADE as f32
            } else {
                1.0
            };
            let mixed = &mut out[start + k];
            mixed.left = mixed.left * (1.0 - fade_in) + sample.left * fade_in;
            mixed.right = mixed.right * (1.0 - fade_in) + sample.right * fade_in;
        }
    }
    output
}

/// Render output samples `start..end` of the stretched source
fn stretch_range(source: &[StereoSample], ratio: f64, start: usize, end: usize) -> Vec<StereoSample> {
    const CHUNK: usize = 1024;
    // Silence outside of the source
    let read = |from: i64, out: &mut [f32]| {
        for (i, frame) in out.chunks_exact_mut(2).enumerate() {
            let sample = usize::try_from(from + i as i64)
                .ok()
                .and_then(|p| source.get(p).copied())
                .unwrap_or(StereoSample::silence());
            frame.copy_from_slice(&[sample.left, sample.right]);
        }
    };

    let exact = start as f64 * ratio;
    let position = exact.round() as i64;
    let mut stretcher = AlignedStretcher::new_cheaper(2);
    let mut next = position + stretcher.prime(ratio, |offset, out| read(position + offset, out)) as i64;

    let mut fraction = 0.0;
    let mut input = vec![0.0; (CHUNK as f64 * ratio).ceil() as usize * 2 + 2];
    let mut block = vec![0.0; CHUNK * 2];
    let mut rendered = Vec::with_capacity(end - start);
    while rendered.len() < end - start {
        let frames = CHUNK.min(end - start - rendered.len());
        fraction += frames as f64 * ratio;
        let take = fraction as usize;
        fraction -= take as f64;
        read(next, &mut input[..take * 2]);
        stretcher.process(&input[..take * 2], &mut block[..frames * 2]);
        next += take as i64;
        rendered.extend(block[..frames * 2].chunks_exact(2).map(|f| StereoSample::new(f[0], f[1])));
    }
    rendered
}

/// Lock-free linked stem state for UI access
///
/// This struct contains atomic fields that can be read by the UI thread
/// without acquiring a mutex lock. The audio thread writes to these atomics
/// whenever the linked stem state changes.
pub struct LinkedStemAtomics {
    /// Whether a linked stem exists [per stem]
    pub has_linked: [AtomicBool; NUM_STEMS],

    /// Whether the linked stem is currently active [per stem]
    pub use_linked: [AtomicBool; NUM_STEMS],

    /// Drop marker position of host track (for UI alignment display)
    pub host_drop_marker: AtomicU64,

    /// Drop marker position of each linked stem (for UI alignment display)
    pub linked_drop_marker: [AtomicU64; NUM_STEMS],
}

impl LinkedStemAtomics {
    /// Create new atomic state with defaults
    pub fn new() -> Self {
        Self {
            has_linked: [
                AtomicBool::new(false),
                AtomicBool::new(false),
                AtomicBool::new(false),
                AtomicBool::new(false),
            ],
            use_linked: [
                AtomicBool::new(false),
                AtomicBool::new(false),
                AtomicBool::new(false),
                AtomicBool::new(false),
            ],
            host_drop_marker: AtomicU64::new(0),
            linked_drop_marker: [
                AtomicU64::new(0),
                AtomicU64::new(0),
                AtomicU64::new(0),
                AtomicU64::new(0),
            ],
        }
    }

    /// Update atomics from StemLink state
    pub fn sync_from_stem_link(&self, stem_idx: usize, link: &StemLink) {
        if stem_idx >= NUM_STEMS {
            return;
        }

        self.has_linked[stem_idx].store(link.has_linked(), Ordering::Relaxed);
        self.use_linked[stem_idx].store(link.use_linked, Ordering::Relaxed);

        if let Some(ref linked) = link.linked {
            self.linked_drop_marker[stem_idx].store(linked.drop_marker, Ordering::Relaxed);
        }
    }

    /// Set host drop marker
    pub fn set_host_drop_marker(&self, position: u64) {
        self.host_drop_marker.store(position, Ordering::Relaxed);
    }

    /// Check if any stem has a linked stem
    pub fn has_any_linked(&self) -> bool {
        self.has_linked
            .iter()
            .any(|a| a.load(Ordering::Relaxed))
    }

    /// Check if any linked stem is currently active
    pub fn has_any_active(&self) -> bool {
        (0..NUM_STEMS).any(|i| {
            self.has_linked[i].load(Ordering::Relaxed)
                && self.use_linked[i].load(Ordering::Relaxed)
        })
    }
}

impl Default for LinkedStemAtomics {
    fn default() -> Self {
        Self::new()
    }
}

// ────────────────────────────────────────────────────────────────────────────────
// Position Mapping
// ────────────────────────────────────────────────────────────────────────────────

/// Calculate linked stem read position from host position using drop marker alignment
///
/// When the host track's playhead is N samples from its drop marker,
/// the linked stem plays from N samples from its drop marker.
///
/// Returns None if the calculated position is outside the linked buffer bounds.
pub fn map_host_to_linked_position(
    host_position: usize,
    host_drop_marker: u64,
    linked_drop_marker: u64,
    linked_buffer_len: usize,
) -> Option<usize> {
    // Calculate offset from host's drop marker
    let offset_from_drop = host_position as i64 - host_drop_marker as i64;

    // Apply same offset to linked stem's drop marker
    let linked_position = linked_drop_marker as i64 + offset_from_drop;

    // Bounds check - return None if outside linked buffer
    if linked_position < 0 || linked_position as usize >= linked_buffer_len {
        return None;
    }

    Some(linked_position as usize)
}

/// Read samples from a linked stem buffer into an output buffer
///
/// Handles bounds checking and fills with silence when outside buffer range.
pub fn read_from_linked_buffer(
    linked_buffer: &StereoBuffer,
    start_position: usize,
    samples_to_read: usize,
    output: &mut [StereoSample],
) {
    let linked_len = linked_buffer.len();

    for (i, sample) in output.iter_mut().enumerate().take(samples_to_read) {
        let read_pos = start_position + i;
        if read_pos < linked_len {
            *sample = linked_buffer.as_slice()[read_pos];
        } else {
            // Outside buffer - silence
            *sample = StereoSample::silence();
        }
    }
}

// ────────────────────────────────────────────────────────────────────────────────
// Data Transfer Types
// ────────────────────────────────────────────────────────────────────────────────

/// Data for creating a stem link (sent from background loading thread)
///
/// This struct is used to transfer linked stem data from the loader thread
/// to the audio engine via the command queue.
pub struct LinkedStemData {
    /// The stem audio buffer (pre-stretched to host BPM)
    /// Wrapped in Shared for zero-copy access from both audio engine and UI
    pub buffer: Shared<StereoBuffer>,

    /// Original BPM of the source track
    pub original_bpm: f64,

    /// Drop marker position in samples (at stretched BPM)
    pub drop_marker: u64,

    /// Track name for display
    pub track_name: String,

    /// Track path for prepared mode persistence
    pub track_path: Option<PathBuf>,

    /// Source track's integrated LUFS (from WAV file bext chunk)
    /// Used to calculate gain correction when mixing with host track
    pub lufs: Option<f32>,
}

impl LinkedStemData {
    /// Convert to LinkedStemInfo
    pub fn into_info(self) -> LinkedStemInfo {
        LinkedStemInfo::new(
            self.buffer,
            self.original_bpm,
            self.drop_marker,
            self.track_name,
            self.track_path,
            self.lufs,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_stems_have_no_gaps() {
        // Long enough for three parts
        let n = MIN_PARALLEL_SEGMENT * 3 + 1000;
        let tone = |i: usize| 0.5 * (i as f64 * 220.0 * std::f64::consts::TAU / 48_000.0).sin() as f32;
        let source = StereoBuffer::from_vec((0..n).map(|i| StereoSample::new(tone(i), tone(i))).collect());
        let out = pre_stretch(&source, 170.0, 174.0);
        assert_eq!(out.len(), (n as f64 * 170.0 / 174.0).ceil() as usize);
        // Level of every 10 ms, without the first and last block
        for (i, block) in out.as_slice().chunks_exact(480).enumerate().skip(1) {
            if (i + 2) * 480 > out.len() {
                break;
            }
            let rms = (block.iter().map(|s| s.left * s.left).sum::<f32>() / 480.0).sqrt();
            assert!((0.28..0.42).contains(&rms), "level {rms} at {} ms", i * 10);
        }
    }

    #[test]
    fn stretched_content_only_scales() {
        let mut source = StereoBuffer::silence(MIN_PARALLEL_SEGMENT * 2 + 5000);
        let marks = [30_000_usize, 1_900_000, MIN_PARALLEL_SEGMENT + 40_000];
        for &m in &marks {
            for j in 0..200 {
                let v = (-(j as f32) / 40.0).exp() * (j as f32 * 0.8).sin();
                source.as_mut_slice()[m + j] = StereoSample::new(v, v);
            }
        }
        let out = pre_stretch(&source, 174.0, 170.0);
        for m in marks {
            let want = m as f64 * 174.0 / 170.0;
            let from = want as usize - 2000;
            let heard = from + out.as_slice()[from..].iter().position(|s| s.left.abs() > 0.3).unwrap();
            assert!((heard as f64 - want).abs() < 72.0, "expected {want}, heard {heard}");
        }
    }


    #[test]
    fn test_position_mapping_at_drop() {
        // At the drop marker, both should be at their respective drops
        let pos = map_host_to_linked_position(1000, 1000, 500, 2000);
        assert_eq!(pos, Some(500));
    }

    #[test]
    fn test_position_mapping_before_drop() {
        // 200 samples before host drop should be 200 before linked drop
        let pos = map_host_to_linked_position(800, 1000, 500, 2000);
        assert_eq!(pos, Some(300));
    }

    #[test]
    fn test_position_mapping_after_drop() {
        // 300 samples after host drop should be 300 after linked drop
        let pos = map_host_to_linked_position(1300, 1000, 500, 2000);
        assert_eq!(pos, Some(800));
    }

    #[test]
    fn test_position_mapping_before_buffer_start() {
        // Position that maps to negative should return None
        let pos = map_host_to_linked_position(0, 1000, 500, 2000);
        assert_eq!(pos, None); // Would be -500
    }

    #[test]
    fn test_position_mapping_after_buffer_end() {
        // Position that maps past buffer end should return None
        let pos = map_host_to_linked_position(3000, 1000, 500, 2000);
        assert_eq!(pos, None); // Would be 2500, past buffer len 2000
    }

    #[test]
    fn test_stem_link_toggle() {
        let mut link = StemLink::new();

        // No linked stem - toggle does nothing
        assert!(!link.toggle());
        assert!(!link.use_linked);

        // Add linked stem
        let info = LinkedStemInfo::new(
            Shared::new(&crate::engine::gc::gc_handle(), StereoBuffer::silence(1000)),
            128.0,
            500,
            "Test".to_string(),
            None,
            None, // lufs
        );
        link.set_linked(info);

        // Now toggle works
        assert!(link.toggle()); // true = linked
        assert!(link.use_linked);
        assert!(!link.toggle()); // false = original
        assert!(!link.use_linked);
    }
}
