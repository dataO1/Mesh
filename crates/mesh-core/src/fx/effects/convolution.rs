//! Reverb from a recorded or generated impulse response.
//!
//! No latency: the first 128 taps run directly, the next 1920 in blocks of
//! 128, the rest in blocks of 1024 whose work is spread evenly over time.

use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use super::*;
use crate::fx::assets::{Impulse, IMPULSES};
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::asset("impulse", "Impulse", "impulses", IMPULSES, "Built-in space or a WAV file in fx/impulses"),
    Spec::number("predelay", "Pre-delay", "ms", Linear, (0.0, 250.0), 0.0, "Gap before the response"),
    Spec::number("low_cut", "Low cut", "Hz", Log, (20.0, 2_000.0), 200.0, "Keeps lows out"),
    Spec::number("high_cut", "High cut", "Hz", Log, (500.0, 20_000.0), 14_000.0, "Keeps highs out"),
    Spec::number("width", "Width", "", Linear, (0.0, 2.0), 1.0, "Stereo width"),
    Spec::number("duck", "Duck", "dB", Linear, (0.0, 24.0), 0.0, "Gets quieter while the input is loud"),
];

pub static KIND: EffectKind = EffectKind {
    key: "convolution",
    name: "Convolution",
    group: "Time",
    help: "Reverb from an impulse response",
    params: PARAMS,
    mix: Mix::Add,
    default_mix: 0.3,
    create: |loaded| Box::new(Convolution::new(loaded.impulse.as_deref().unwrap_or(&Impulse::default()))),
    picture: |i| {
        let Some(ir) = i.impulse else { return Picture::Decay { curve: Vec::new(), seconds: 1.0 } };
        let wait = i.p[1] * 0.001;
        let curve = ir.envelope().into_iter().map(|(t, db)| (t + wait, db)).collect();
        Picture::Decay { curve, seconds: ir.seconds() + wait }
    },
};

const HEAD: usize = 128;
const SMALL: usize = 128;
const LARGE: usize = 1024;
/// Where the large blocks start: twice their size, so there is a whole block
/// of time to compute them
const LARGE_START: usize = 2 * LARGE;

/// Convolution in equal blocks for one channel
struct Blocks {
    size: usize,
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    /// Spectra of the response
    response: Vec<Vec<Complex32>>,
    /// Spectra of the last inputs, newest at `newest`
    history: Vec<Vec<Complex32>>,
    newest: usize,
    /// Blocks since the last reset
    filled: usize,
    sum: Vec<Complex32>,
    time: Vec<f32>,
    scratch: Vec<Complex32>,
    /// Input of the last two blocks
    input: Vec<f32>,
}

impl Blocks {
    fn new(taps: &[f32], size: usize) -> Self {
        let mut planner = RealFftPlanner::new();
        let (forward, back) = (planner.plan_fft_forward(2 * size), planner.plan_fft_inverse(2 * size));
        let scratch = vec![Complex32::default(); forward.get_scratch_len().max(back.get_scratch_len())];
        let bins = size + 1;
        let response: Vec<_> = taps
            .chunks(size)
            .map(|part| {
                let mut time = vec![0.0; 2 * size];
                let mut out = vec![Complex32::default(); bins];
                part.iter().zip(&mut time).for_each(|(t, x)| *x = t / (2 * size) as f32);
                let _ = forward.process(&mut time, &mut out);
                out
            })
            .collect();
        Self {
            size,
            history: vec![vec![Complex32::default(); bins]; response.len()],
            response,
            newest: 0,
            filled: 0,
            sum: vec![Complex32::default(); bins],
            time: vec![0.0; 2 * size],
            scratch,
            input: vec![0.0; 2 * size],
            forward,
            back,
        }
    }

    /// Take in a full block
    fn take(&mut self, block: &[f32]) {
        if self.response.is_empty() {
            return;
        }
        self.input.copy_within(self.size.., 0);
        self.input[self.size..].copy_from_slice(block);
        self.time.copy_from_slice(&self.input);
        self.newest = (self.newest + 1) % self.history.len();
        self.filled = (self.filled + 1).min(self.history.len());
        let _ = self.forward.process_with_scratch(&mut self.time, &mut self.history[self.newest], &mut self.scratch);
        self.sum.fill(Complex32::default());
    }

    /// Multiply part `share` of `shares`
    fn multiply(&mut self, share: usize, shares: usize) {
        let n = self.response.len();
        for i in share * n / shares..((share + 1) * n / shares).min(self.filled) {
            let x = &self.history[(self.newest + n - i) % n];
            for ((s, x), h) in self.sum.iter_mut().zip(x).zip(&self.response[i]) {
                s.re += x.re * h.re - x.im * h.im;
                s.im += x.re * h.im + x.im * h.re;
            }
        }
    }

    /// Output for the block that was taken in
    fn give(&mut self, out: &mut [f32]) {
        if self.response.is_empty() {
            out.fill(0.0);
            return;
        }
        self.sum[0].im = 0.0;
        self.sum[self.size].im = 0.0;
        let _ = self.back.process_with_scratch(&mut self.sum, &mut self.time, &mut self.scratch);
        out.copy_from_slice(&self.time[self.size..]);
    }

    fn reset(&mut self) {
        self.filled = 0;
        self.sum.fill(Complex32::default());
        self.input.fill(0.0);
    }
}

/// Convolution of one channel without latency
pub(super) struct Convolver {
    /// First taps, reversed
    head: Vec<f32>,
    /// Input, written twice so that the last HEAD frames are in one piece
    recent: Vec<f32>,
    at: usize,
    small: Blocks,
    large: Blocks,
    small_in: Vec<f32>,
    small_out: Vec<f32>,
    large_in: Vec<f32>,
    /// Output being played, and the one being computed
    large_out: [Vec<f32>; 2],
    large_at: usize,
}

impl Convolver {
    pub fn new(taps: &[f32]) -> Self {
        let part = |from: usize, to: usize| &taps[from.min(taps.len())..to.min(taps.len())];
        let mut head = part(0, HEAD).to_vec();
        head.resize(HEAD, 0.0);
        head.reverse();
        Self {
            head,
            recent: vec![0.0; 2 * HEAD],
            at: 0,
            small: Blocks::new(part(HEAD, LARGE_START), SMALL),
            large: Blocks::new(part(LARGE_START, usize::MAX), LARGE),
            small_in: vec![0.0; SMALL],
            small_out: vec![0.0; SMALL],
            large_in: vec![0.0; LARGE],
            large_out: [vec![0.0; LARGE], vec![0.0; LARGE]],
            large_at: 0,
        }
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        self.recent[self.at] = x;
        self.recent[self.at + HEAD] = x;
        let window = &self.recent[self.at + 1..self.at + 1 + HEAD];
        let mut sums = [0.0f32; 8];
        for (a, b) in window.chunks_exact(8).zip(self.head.chunks_exact(8)) {
            for i in 0..8 {
                sums[i] += a[i] * b[i];
            }
        }
        let y = sums.iter().sum::<f32>() + self.small_out[self.at] + self.large_out[0][self.large_at];
        self.small_in[self.at] = x;
        self.large_in[self.large_at] = x;
        self.at += 1;
        self.large_at += 1;
        if self.at == SMALL {
            self.at = 0;
            self.small.take(&self.small_in);
            self.small.multiply(0, 1);
            self.small.give(&mut self.small_out);
            self.work_on_large();
        }
        y
    }

    /// Called every 128 frames: one of eight steps
    fn work_on_large(&mut self) {
        const STEPS: usize = LARGE / SMALL;
        let step = (self.large_at / SMALL) % STEPS;
        if step == 0 {
            self.large_at = 0;
            self.large_out.swap(0, 1);
            self.large.take(&self.large_in);
        } else if step < STEPS - 1 {
            self.large.multiply(step - 1, STEPS - 2);
        } else {
            self.large.give(&mut self.large_out[1]);
        }
    }

    pub fn reset(&mut self) {
        self.recent.fill(0.0);
        self.small.reset();
        self.large.reset();
        self.small_in.fill(0.0);
        self.small_out.fill(0.0);
        self.large_in.fill(0.0);
        self.large_out.iter_mut().for_each(|o| o.fill(0.0));
        self.at = 0;
        self.large_at = 0;
    }
}

struct Convolution {
    pre: Delay,
    cut: CutPair,
    sides: [Convolver; 2],
    duck: Ducker,
}

impl Convolution {
    fn new(ir: &Impulse) -> Self {
        Self { pre: Delay::seconds(0.26), cut: CutPair::default(), sides: [Convolver::new(&ir.left), Convolver::new(&ir.right)], duck: Ducker::default() }
    }
}

impl Effect for Convolution {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[_, predelay, low, high, width, duck] = p else { return };
        self.cut.set(low, high);
        let wait = (predelay * 0.001 * RATE) as usize;
        for s in audio {
            self.pre.push(self.cut.process(*s));
            let x = self.pre.read(wait);
            let y = StereoSample::new(self.sides[0].process(x.left), self.sides[1].process(x.right));
            *s = widen(y, width) * self.duck.gain(*s, duck);
        }
    }

    fn reset(&mut self) {
        self.pre.clear();
        self.cut.reset();
        self.sides.iter_mut().for_each(Convolver::reset);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equals_direct_convolution_from_the_first_sample() {
        let mut noise = Noise::new(7);
        for length in [1, 100, 129, 2_048, 2_500, 9_000] {
            let taps: Vec<f32> = (0..length).map(|_| noise.bipolar() * 0.1).collect();
            let input: Vec<f32> = (0..12_000).map(|i| if i % 1_777 == 0 { noise.bipolar() } else { 0.0 }).collect();
            let mut fast = Convolver::new(&taps);
            for n in 0..input.len() {
                let expected: f32 = (0..=n).filter(|i| input[*i] != 0.0).map(|i| input[i] * taps.get(n - i).copied().unwrap_or(0.0)).sum();
                let got = fast.process(input[n]);
                assert!((got - expected).abs() < 1e-4, "{length} taps, frame {n}: {got} instead of {expected}");
            }
        }
    }
}
