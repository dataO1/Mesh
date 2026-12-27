//! What a deck plays, as a function of track position
//!
//! A [`Timeline`] is a snapshot of everything that decides which audio belongs
//! to a position: the stems, linked stems, slicer patterns and the loop.
//! Reading never changes it. The deck reads ahead of what is heard, and other
//! threads can read the same audio again to prepare a jump.

use basedrop::Shared;

use super::slicer::{copy_from_source, SlicerPattern};
use crate::audio_file::StemBuffers;
use crate::types::{Stem, StereoBuffer, StereoSample, NUM_STEMS};

/// Channels of an interleaved frame: 4 stems, left and right
pub const STEM_CHANNELS: usize = NUM_STEMS * 2;

/// Longest crossfade at the end of a loop (5 ms)
const LOOP_FADE: usize = 240;

/// Frames handled at once
const CHUNK: usize = 512;

/// Work buffers for reading
pub struct ReadBuffers {
    main: Vec<StereoSample>,
    before_loop: Vec<StereoSample>,
}

impl ReadBuffers {
    pub fn new() -> Self {
        Self {
            main: vec![StereoSample::silence(); CHUNK],
            before_loop: vec![StereoSample::silence(); CHUNK],
        }
    }
}

/// Linked stem that replaces one of the track's stems
#[derive(Clone)]
pub struct LinkedSource {
    /// Aligned with the host track, sample by sample
    pub buffer: Shared<StereoBuffer>,
    pub gain: f32,
}

/// Snapshot of what a deck plays
#[derive(Clone)]
pub struct Timeline {
    pub stems: Shared<StemBuffers>,
    pub linked: [Option<LinkedSource>; NUM_STEMS],
    pub slicers: [SlicerPattern; NUM_STEMS],
    /// Active loop: start, end
    pub looping: Option<(usize, usize)>,
}

impl Timeline {
    /// The position `frames` after `position`, following the loop.
    ///
    /// A position at or behind the loop end belongs to the next round.
    #[inline]
    pub fn advance(&self, position: usize, frames: usize) -> usize {
        advance_in_loop(self.looping, position, frames)
    }

    /// Read interleaved stem audio from `position` on, following the loop.
    /// Returns the position after the last frame.
    pub fn read(&self, position: usize, out: &mut [f32], buffers: &mut ReadBuffers) -> usize {
        let frames = out.len() / STEM_CHANNELS;
        let mut pos = self.advance(position, 0);
        let mut done = 0;
        while done < frames {
            let mut run = (frames - done).min(CHUNK);
            let mut fade = None;
            if let Some((start, end)) = self.active_loop() {
                run = run.min(end - pos);
                // The end of the loop fades into the audio before its start.
                // The first sample of the next round follows without a step,
                // and the loop's first beat stays untouched.
                let len = LOOP_FADE.min((end - start) / 4);
                if len > 0 && pos + run > end - len {
                    if pos < end - len {
                        run = end - len - pos;
                    } else {
                        fade = Some((pos as i64 - (end - start) as i64, end - pos, len));
                    }
                }
            }
            let block = &mut out[done * STEM_CHANNELS..(done + run) * STEM_CHANNELS];
            self.read_run(pos as i64, block, buffers, fade);
            pos = self.advance(pos, run);
            done += run;
        }
        pos
    }

    /// Read the audio in front of a position, as it is in the track.
    /// Silence before the start of the track.
    pub fn read_straight(&self, position: i64, out: &mut [f32], buffers: &mut ReadBuffers) {
        for (i, block) in out.chunks_mut(CHUNK * STEM_CHANNELS).enumerate() {
            self.read_run(position + (i * CHUNK) as i64, block, buffers, None);
        }
    }

    #[inline]
    fn active_loop(&self) -> Option<(usize, usize)> {
        self.looping.filter(|(start, end)| end > start)
    }

    /// Read up to CHUNK consecutive frames of all stems.
    ///
    /// `fade`: (position of the audio to fade into, frames left until the end
    /// of the fade, length of the fade)
    fn read_run(
        &self,
        position: i64,
        out: &mut [f32],
        buffers: &mut ReadBuffers,
        fade: Option<(i64, usize, usize)>,
    ) {
        let frames = out.len() / STEM_CHANNELS;
        for stem in 0..NUM_STEMS {
            let main = &mut buffers.main[..frames];
            self.read_stem(stem, position, main);
            if let Some((other, left, len)) = fade {
                let before = &mut buffers.before_loop[..frames];
                self.read_stem(stem, other, before);
                for (i, (m, b)) in main.iter_mut().zip(before.iter()).enumerate() {
                    let old = (left - i) as f32 / (len + 1) as f32;
                    // Smooth equal-gain curve: both sides are usually the same beat
                    let old = 0.5 - 0.5 * (std::f32::consts::PI * old).cos();
                    m.left = m.left * old + b.left * (1.0 - old);
                    m.right = m.right * old + b.right * (1.0 - old);
                }
            }
            for (frame, sample) in out.chunks_exact_mut(STEM_CHANNELS).zip(main.iter()) {
                frame[stem * 2] = sample.left;
                frame[stem * 2 + 1] = sample.right;
            }
        }
    }

    /// Read one stem. `out` may start before the track.
    fn read_stem(&self, stem: usize, position: i64, out: &mut [StereoSample]) {
        let silent = usize::try_from(-position).unwrap_or(0).min(out.len());
        let (before, out) = out.split_at_mut(silent);
        before.fill(StereoSample::silence());
        let position = position.max(0) as usize;

        let linked = self.linked[stem].as_ref();
        let source = match linked {
            Some(link) => link.buffer.as_slice(),
            None => self.stems.get(Stem::ALL[stem]).as_slice(),
        };
        if self.slicers[stem].is_enabled() {
            self.slicers[stem].read(source, position, out);
        } else {
            copy_from_source(source, position, out);
        }
        if let Some(link) = linked.filter(|l| l.gain != 1.0) {
            for s in out {
                *s = s.scale(link.gain);
            }
        }
    }
}

/// See [`Timeline::advance`]
#[inline]
pub fn advance_in_loop(looping: Option<(usize, usize)>, position: usize, frames: usize) -> usize {
    let next = position + frames;
    match looping {
        Some((start, end)) if end > start && next >= end => start + (next - end) % (end - start),
        _ => next,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::engine::gc::gc_handle;
    use crate::engine::slicer::{SlicerState, StepSequence};

    /// Track of `len` samples from a function of (stem, position)
    pub(crate) fn stems(len: usize, f: impl Fn(usize, usize) -> f32) -> Shared<StemBuffers> {
        let mut stems = StemBuffers::with_length(len);
        for (i, stem) in Stem::ALL.into_iter().enumerate() {
            for (p, s) in stems.get_mut(stem).as_mut_slice().iter_mut().enumerate() {
                *s = StereoSample::new(f(i, p), -f(i, p));
            }
        }
        Shared::new(&gc_handle(), stems)
    }

    pub(crate) fn timeline(stems: Shared<StemBuffers>) -> Timeline {
        Timeline {
            stems,
            linked: std::array::from_fn(|_| None),
            slicers: [SlicerPattern::off(); NUM_STEMS],
            looping: None,
        }
    }

    /// Every sample carries its position and stem
    fn ramp() -> Shared<StemBuffers> {
        stems(100_000, |stem, p| p as f32 + stem as f32 * 1_000_000.0)
    }

    fn read(t: &Timeline, from: usize, frames: usize, block: usize) -> (Vec<f32>, usize) {
        let mut buffers = ReadBuffers::new();
        let mut out = vec![0.0; frames * STEM_CHANNELS];
        let mut pos = from;
        for chunk in out.chunks_mut(block * STEM_CHANNELS) {
            pos = t.read(pos, chunk, &mut buffers);
        }
        (out, pos)
    }

    #[test]
    fn loops_are_exact_in_any_block_size() {
        let mut t = timeline(ramp());
        // From a 1/8 beat up to loops longer than a buffer
        for len in [2_069, 100, 16_552] {
            let (start, end) = (10_000, 10_000 + len);
            t.looping = Some((start, end));
            for block in [64, 256, 1024] {
                let (out, pos) = read(&t, start, len * 3 + 17, block);
                let fade = LOOP_FADE.min(len / 4);
                for (i, frame) in out.chunks(STEM_CHANNELS).enumerate() {
                    let at = i % len;
                    if at < len - fade {
                        assert_eq!(frame[2], (start + at) as f32 + 1_000_000.0, "frame {i}, block {block}");
                    }
                }
                assert_eq!(pos, start + 17);
            }
        }
    }

    #[test]
    fn loop_end_fades_into_the_loop_start() {
        // A tone that does not fit the loop length
        let tone = |p: usize| (p as f32 * 0.05).sin();
        let mut t = timeline(stems(50_000, move |_, p| tone(p)));
        t.looping = Some((10_000, 14_321));
        let (out, _) = read(&t, 10_000, 9_000, 256);
        let left: Vec<f32> = out.chunks(STEM_CHANNELS).map(|f| f[0]).collect();
        let step = left.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(step < 0.07, "largest step {step}");
    }

    #[test]
    fn position_behind_the_loop_end_wraps() {
        let mut t = timeline(ramp());
        t.looping = Some((1_000, 2_000));
        assert_eq!(t.advance(2_300, 0), 1_300);
        assert_eq!(read(&t, 2_300, 1, 1).0[0], 1_300.0);
        assert_eq!(t.advance(500, 1_600), 1_100);
    }

    #[test]
    fn reads_silence_around_the_track() {
        let t = timeline(ramp());
        let mut buffers = ReadBuffers::new();
        let mut out = vec![9.0; 20 * STEM_CHANNELS];
        t.read_straight(-10, &mut out, &mut buffers);
        assert_eq!(out[9 * STEM_CHANNELS], 0.0);
        assert_eq!(out[15 * STEM_CHANNELS], 5.0);
        assert_eq!(read(&t, 99_995, 10, 10).0[7 * STEM_CHANNELS], 0.0);
    }

    #[test]
    fn linked_stems_and_slicers_follow_the_loop() {
        let mut t = timeline(ramp());
        t.linked[2] = Some(LinkedSource {
            buffer: Shared::new(&gc_handle(), StereoBuffer::from_vec(vec![StereoSample::new(0.5, 0.5); 100_000])),
            gain: 0.5,
        });
        let mut slicer = SlicerState::new();
        slicer.set_buffer_bars(1);
        slicer.set_grid(0, 4_000.0);
        slicer.load_sequence(StepSequence::from_slice_array(&[3; 16]));
        slicer.set_enabled(true, None);
        t.slicers[1] = *slicer.pattern();
        t.looping = Some((0, 4_000));
        let (out, _) = read(&t, 0, 8_000, 256);
        for lap in [0, 4_000] {
            let frame = &out[(lap + 1_100) * STEM_CHANNELS..][..STEM_CHANNELS];
            assert_eq!(frame[2], 1_003_100.0);
            assert_eq!(frame[4], 0.25);
            assert_eq!(frame[6], 3_001_100.0);
        }
    }
}
