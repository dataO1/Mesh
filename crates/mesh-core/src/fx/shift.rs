//! Pitch shifter for sustained sound such as reverb tails.
//!
//! Moves every peak of the spectrum with the bins around it (Laroche and
//! Dolson 1999). Unlike readers that run through a delay line and fade into
//! each other, it has no repetition rate that could be heard as grain. It
//! smears attacks over 85 ms and comes one frame late, so it is not for drums.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use crate::types::StereoSample;

const SIZE: usize = 4_096;
const HOP: usize = SIZE / 4;
const BINS: usize = SIZE / 2 + 1;

/// One channel
struct Side {
    input: Vec<f32>,
    output: Vec<f32>,
    now: Vec<Complex32>,
    before: Vec<Complex32>,
    moved: Vec<Complex32>,
}

impl Side {
    fn new() -> Self {
        let bins = || vec![Complex32::default(); BINS];
        Self { input: vec![0.0; SIZE], output: vec![0.0; SIZE], now: bins(), before: bins(), moved: bins() }
    }
}

pub struct Shifter {
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    window: Vec<f32>,
    time: Vec<f32>,
    scratch: Vec<Complex32>,
    sides: [Side; 2],
    /// Power of both channels per bin
    power: Vec<f32>,
    /// Phase added to each bin so far, and the same for the next frame
    turned: Vec<f32>,
    turning: Vec<f32>,
    at: usize,
    clear: bool,
}

impl Default for Shifter {
    fn default() -> Self {
        let mut planner = RealFftPlanner::new();
        let (forward, back) = (planner.plan_fft_forward(SIZE), planner.plan_fft_inverse(SIZE));
        Self {
            window: (0..SIZE).map(|i| 0.5 - 0.5 * (TAU * i as f32 / SIZE as f32).cos()).collect(),
            time: vec![0.0; SIZE],
            scratch: vec![Complex32::default(); forward.get_scratch_len().max(back.get_scratch_len())],
            sides: [Side::new(), Side::new()],
            power: vec![0.0; BINS],
            turned: vec![0.0; BINS],
            turning: vec![0.0; BINS],
            at: 0,
            clear: true,
            forward,
            back,
        }
    }
}

impl Shifter {
    /// `ratio` is 2 for an octave up. Read once per 1024 frames.
    #[inline]
    pub fn process(&mut self, s: StereoSample, ratio: f32) -> StereoSample {
        self.clear = false;
        let at = self.at;
        let [l, r] = &mut self.sides;
        l.input[at] = s.left;
        r.input[at] = s.right;
        let out = StereoSample::new(std::mem::take(&mut l.output[at]), std::mem::take(&mut r.output[at]));
        self.at = (at + 1) % SIZE;
        if self.at % HOP == 0 {
            self.frame(ratio);
        }
        out
    }

    fn frame(&mut self, ratio: f32) {
        // The oldest frame sits at `at`
        for side in &mut self.sides {
            let (new, old) = side.input.split_at(self.at);
            for ((t, x), w) in self.time.iter_mut().zip(old.iter().chain(new)).zip(&self.window) {
                *t = x * w;
            }
            std::mem::swap(&mut side.now, &mut side.before);
            let _ = self.forward.process_with_scratch(&mut self.time, &mut side.now, &mut self.scratch);
            side.moved.fill(Complex32::default());
        }
        for (i, p) in self.power.iter_mut().enumerate() {
            *p = self.sides[0].now[i].norm_sqr() + self.sides[1].now[i].norm_sqr();
        }

        let mut start = 0;
        let mut peak = self.next_peak(0);
        while let Some(p) = peak {
            let next = self.next_peak(p + 1);
            // A region ends at the lowest bin between two peaks
            let end = next.map_or(BINS, |n| (p..n).min_by(|a, b| self.power[*a].total_cmp(&self.power[*b])).unwrap_or(p) + 1);
            self.move_region(start, p, end, ratio);
            start = end;
            peak = next;
        }
        std::mem::swap(&mut self.turned, &mut self.turning);

        let scale = 1.0 / (1.5 * SIZE as f32);
        for side in &mut self.sides {
            side.moved[0] = Complex32::default();
            side.moved[BINS - 1] = Complex32::default();
            let _ = self.back.process_with_scratch(&mut side.moved, &mut self.time, &mut self.scratch);
            let (new, old) = side.output.split_at_mut(self.at);
            for ((o, t), w) in old.iter_mut().chain(new).zip(&self.time).zip(&self.window) {
                *o += t * w * scale;
            }
        }
    }

    /// Next bin that is louder than two neighbours on each side
    fn next_peak(&self, from: usize) -> Option<usize> {
        let p = &self.power;
        (from.max(2)..BINS - 2).find(|&i| p[i] > 1e-12 && p[i] > p[i - 1] && p[i] > p[i - 2] && p[i] >= p[i + 1] && p[i] >= p[i + 2])
    }

    fn move_region(&mut self, start: usize, peak: usize, end: usize, ratio: f32) {
        // Exact frequency in bins, from the phase since the last frame
        let side = &self.sides[(self.sides[1].now[peak].norm_sqr() > self.sides[0].now[peak].norm_sqr()) as usize];
        let advance = (side.now[peak] * side.before[peak].conj()).arg();
        let expected = TAU * (peak * HOP % SIZE) as f32 / SIZE as f32;
        let off = advance - expected;
        let hz = peak as f32 + (off - TAU * (off / TAU).round()) * (SIZE / HOP) as f32 / TAU;

        let way = (ratio - 1.0) * hz;
        let bins = way.round();
        let turn = self.turned[peak] + TAU * way * HOP as f32 / SIZE as f32;
        let turn = turn - TAU * (turn / TAU).round();
        self.turning[start..end].fill(turn);
        // Bins are whole numbers. What is missing is right in the middle of the frame.
        let by = Complex32::from_polar(1.0, turn + PI * (way - bins));
        for side in &mut self.sides {
            for i in start..end {
                let to = i as i32 + bins as i32;
                if to > 0 && (to as usize) < BINS {
                    side.moved[to as usize] += side.now[i] * by;
                }
            }
        }
    }

    pub fn reset(&mut self) {
        if self.clear {
            return;
        }
        for side in &mut self.sides {
            side.input.fill(0.0);
            side.output.fill(0.0);
            side.now.fill(Complex32::default());
        }
        self.turned.fill(0.0);
        self.at = 0;
        self.clear = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::dsp::{db, RATE};

    #[test]
    fn a_shifted_tone_is_steady_and_clean() {
        for (ratio, hz) in [(1.0, 440.0), (2.0, 333.3), (0.5, 1_234.5), (1.4983, 707.0)] {
            let mut shifter = Shifter::default();
            let out: Vec<f32> = (0..96_000).map(|i| shifter.process(StereoSample::mono(0.5 * (TAU * hz * i as f32 / RATE).sin()), ratio).left).collect();
            let out = &out[48_000..];
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, x) in out.iter().enumerate() {
                let phase = std::f64::consts::TAU * (hz * ratio) as f64 * i as f64 / RATE as f64;
                re += *x as f64 * phase.sin();
                im += *x as f64 * phase.cos();
            }
            let tone = ((re * re + im * im).sqrt() * 2.0 / out.len() as f64) as f32;
            let all = (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt();
            let rest = (all * all - tone * tone / 2.0).max(0.0).sqrt();
            assert!(db(tone / 0.5).abs() < 1.0, "ratio {ratio}: {} dB", db(tone / 0.5));
            assert!(db(rest / all) < -30.0, "ratio {ratio}: everything else at {} dB", db(rest / all));
        }
    }
}
