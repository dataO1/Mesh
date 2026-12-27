//! One playing position of a deck, with its own time stretcher
//!
//! The time stretcher is late by about 150 ms. A [`StretchHead`] reads the
//! track that much ahead, so what comes out is exactly at the heard position.
//! A jump cannot be read ahead. A second head is filled at the new position on
//! a background thread, and the deck crossfades to it when it is ready.
//!
//! All four stems go through one stretcher as 8 channels, so they keep their
//! timing to each other.

use super::timeline::{ReadBuffers, Timeline, STEM_CHANNELS};
use crate::timestretch::AlignedStretcher;
use crate::types::{StereoBuffer, StereoSample, NUM_STEMS};

/// Output frames handled at once
const CHUNK: usize = 1024;
/// Highest supported stretch ratio
const MAX_RATIO: usize = 2;
/// Remembered blocks. Enough for the stretcher's latency at the smallest buffers.
const HISTORY: usize = 512;

/// Remembers how much input went into the stretcher, to tell which input is
/// heard now: the output lags behind by the stretcher's output latency.
struct Consumed {
    /// (output frames so far, input frames so far) after each block
    marks: [(u64, u64); HISTORY],
    /// Number of marks written
    count: u64,
    output_latency: u64,
}

impl Consumed {
    fn new(output_latency: usize) -> Self {
        Self { marks: [(0, 0); HISTORY], count: 0, output_latency: output_latency as u64 }
    }

    /// Start after filling: `consumed` input frames went in during the output latency
    fn reset(&mut self, consumed: usize) {
        self.count = 0;
        self.push(0, 0);
        self.push(self.output_latency, consumed as u64);
    }

    fn push(&mut self, output: u64, input: u64) {
        self.marks[(self.count % HISTORY as u64) as usize] = (output, input);
        self.count += 1;
    }

    fn last(&self) -> (u64, u64) {
        self.marks[((self.count - 1) % HISTORY as u64) as usize]
    }

    fn add(&mut self, output: usize, input: usize) {
        let (o, i) = self.last();
        self.push(o + output as u64, i + input as u64);
    }

    /// Input frames heard so far
    fn heard(&self) -> u64 {
        let at = self.last().0 - self.output_latency;
        let oldest = self.count.saturating_sub(HISTORY as u64);
        let mut later = self.last();
        for n in (oldest..self.count).rev() {
            let mark = self.marks[(n % HISTORY as u64) as usize];
            if mark.0 <= at {
                let span = (later.0 - mark.0).max(1);
                return mark.1 + (later.1 - mark.1) * (at - mark.0) / span;
            }
            later = mark;
        }
        later.1
    }
}

/// Playing position with its own stretcher
pub struct StretchHead {
    stretcher: AlignedStretcher,
    buffers: ReadBuffers,
    input: Vec<f32>,
    output: Vec<f32>,
    timeline: Option<Timeline>,
    /// Position heard with the next output sample
    position: usize,
    /// Position of the next frame to read
    read_position: usize,
    fraction: f64,
    consumed: Consumed,
    /// Input frames heard since the start
    heard: u64,
}

impl StretchHead {
    pub fn new() -> Self {
        let stretcher = AlignedStretcher::new(STEM_CHANNELS);
        let consumed = Consumed::new(stretcher.output_latency());
        Self {
            stretcher,
            buffers: ReadBuffers::new(),
            input: vec![0.0; (CHUNK * MAX_RATIO + 1) * STEM_CHANNELS],
            output: vec![0.0; CHUNK * STEM_CHANNELS],
            timeline: None,
            position: 0,
            read_position: 0,
            fraction: 0.0,
            consumed,
            heard: 0,
        }
    }

    /// Position heard with the next output sample
    pub fn position(&self) -> usize {
        self.position
    }

    /// Track samples heard since the head was filled
    pub fn heard(&self) -> u64 {
        self.heard
    }

    /// Fill the head, so that the next output sample is `position`.
    /// Takes about a millisecond on a fast core, so not for the audio thread.
    pub fn prime(&mut self, timeline: Timeline, position: usize, ratio: f64, transpose: f32) {
        let position = timeline.advance(position, 0);
        self.stretcher.set_transpose(transpose);
        let buffers = &mut self.buffers;
        let next = self.stretcher.prime(ratio, |offset, out| {
            // In front of the position: the track as it is. From it on: the
            // way it will be played, with loops.
            let frames = out.len() / STEM_CHANNELS;
            let before = usize::try_from(-offset).unwrap_or(0).min(frames);
            let (past, future) = out.split_at_mut(before * STEM_CHANNELS);
            timeline.read_straight(position as i64 + offset, past, buffers);
            if !future.is_empty() {
                let from = timeline.advance(position, offset.max(0) as usize);
                timeline.read(from, future, buffers);
            }
        });
        self.read_position = timeline.advance(position, next);
        self.consumed.reset(next - self.stretcher.input_latency());
        self.heard = 0;
        self.fraction = 0.0;
        self.position = position;
        self.timeline = Some(timeline);
    }

    /// Whether this head already plays what `timeline` says for `position`
    pub fn matches(&self, timeline: &Timeline, position: usize) -> bool {
        self.timeline.is_some()
            && timeline.advance(position, 0) == timeline.advance(self.position, 0)
            && timeline.advance(self.position, self.lead()) == self.read_position
    }

    /// Input frames between the heard position and the read position
    fn lead(&self) -> usize {
        let (_, read) = self.consumed.last();
        (read - self.heard) as usize + self.stretcher.input_latency()
    }

    /// Use a newer timeline from the read position on
    pub fn set_timeline(&mut self, timeline: Timeline) {
        self.timeline = Some(timeline);
    }

    /// Let go of the track
    pub fn release(&mut self) {
        self.timeline = None;
    }

    /// Render the next output, one buffer per stem. `gain(n)` is applied to
    /// output frame `n` and the result is added to `out[offset..]`.
    pub fn render_into(
        &mut self,
        out: &mut [StereoBuffer; NUM_STEMS],
        frames: usize,
        ratio: f64,
        transpose: f32,
        gain: impl Fn(usize) -> f32,
    ) {
        let mut done = 0;
        while done < frames {
            let block = (frames - done).min(CHUNK);
            self.render_block(block, ratio, transpose);
            for (stem, buffer) in out.iter_mut().enumerate() {
                let target = &mut buffer.as_mut_slice()[done..done + block];
                for (i, (t, f)) in target.iter_mut().zip(self.output.chunks_exact(STEM_CHANNELS)).enumerate() {
                    let g = gain(done + i);
                    *t += StereoSample::new(f[stem * 2] * g, f[stem * 2 + 1] * g);
                }
            }
            done += block;
        }
    }

    /// Move on without using the output
    pub fn skip(&mut self, frames: usize, ratio: f64, transpose: f32) {
        let mut left = frames;
        while left > 0 {
            let block = left.min(CHUNK);
            self.render_block(block, ratio, transpose);
            left -= block;
        }
    }

    fn render_block(&mut self, frames: usize, ratio: f64, transpose: f32) {
        let Some(timeline) = &self.timeline else {
            self.output[..frames * STEM_CHANNELS].fill(0.0);
            return;
        };
        self.stretcher.set_transpose(transpose);
        self.fraction += frames as f64 * ratio.min(MAX_RATIO as f64);
        let take = self.fraction as usize;
        self.fraction -= take as f64;

        let input = &mut self.input[..take * STEM_CHANNELS];
        self.read_position = timeline.read(self.read_position, input, &mut self.buffers);
        self.stretcher.process(input, &mut self.output[..frames * STEM_CHANNELS]);

        self.consumed.add(frames, take);
        let heard = self.consumed.heard();
        self.position = timeline.advance(self.position, (heard - self.heard) as usize);
        self.heard = heard;
    }
}

impl Default for StretchHead {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::timeline::tests::{stems, timeline};
    use super::*;

    const BUFFERS: usize = 256;

    fn burst(p: usize, at: usize) -> f32 {
        if p < at || p >= at + 200 {
            return 0.0;
        }
        let j = (p - at) as f32;
        (-j / 40.0).exp() * (j * 0.8).sin()
    }

    fn render(head: &mut StretchHead, blocks: usize, ratio: impl Fn(usize) -> f64) -> (Vec<f32>, Vec<usize>) {
        let (mut audio, mut positions) = (Vec::new(), Vec::new());
        for b in 0..blocks {
            positions.push(head.position());
            let mut out: [StereoBuffer; NUM_STEMS] = std::array::from_fn(|_| StereoBuffer::silence(BUFFERS));
            head.render_into(&mut out, BUFFERS, ratio(b), 0.0, |_| 1.0);
            audio.extend(out[1].iter().map(|s| s.left));
        }
        (audio, positions)
    }

    #[test]
    fn heard_position_matches_the_sound_while_the_tempo_changes() {
        let at = 100_000;
        let t = timeline(stems(400_000, move |_, p| burst(p, at) + 1e-4 * ((p % 97) as f32 / 97.0 - 0.5)));
        let mut head = StretchHead::new();
        head.prime(t, 30_000, 1.0, 0.0);
        // Sweep from 1.0 to 1.2 and back
        let (audio, positions) = render(&mut head, 320, |b| 1.0 + 0.2 * (b as f64 * 0.03).sin().abs());
        let heard = audio.iter().position(|s| s.abs() > 0.3).unwrap();
        let (block, inside) = (heard / BUFFERS, heard % BUFFERS);
        let position = positions[block] as f64
            + (positions[block + 1] - positions[block]) as f64 * inside as f64 / BUFFERS as f64;
        assert!((position - at as f64).abs() < 60.0, "burst at {at} heard at position {position}");
    }

    #[test]
    fn known_loops_need_no_refill_and_unknown_ones_do() {
        let s = stems(400_000, |_, p| (p as f32 * 0.03).sin());
        let mut head = StretchHead::new();
        let t = timeline(s);
        head.prime(t.clone(), 50_000, 1.0, 0.0);
        render(&mut head, 10, |_| 1.0);
        assert!(head.matches(&t, head.position()));
        assert!(!head.matches(&t, head.position() + 1));

        // Loop end still ahead of the read position
        let mut far = t.clone();
        far.looping = Some((50_000, head.position() + 20_000));
        assert!(head.matches(&far, head.position()));
        // Loop end already read past
        let mut near = t.clone();
        near.looping = Some((50_000, head.position() + 1_000));
        assert!(!head.matches(&near, head.position()));

        // Follows the loop over many laps, shorter than the lead
        let p = head.position();
        near.looping = Some((p, p + 2_069));
        head.prime(near.clone(), p, 1.03, 0.0);
        let (_, positions) = render(&mut head, 200, |_| 1.03);
        assert!(positions.iter().all(|&x| (p..p + 2_069).contains(&x)));
        assert!(head.matches(&near, head.position()));
        // Loop off: the read position has already wrapped
        assert!(!head.matches(&t, head.position()));
    }
}
