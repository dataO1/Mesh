//! Filter table: the shape of a filter comes from a table of curves.
//!
//! As in wavetable filters, each frame is a wave cycle whose harmonics give
//! the response. Harmonic 24 sits at the cutoff. The response becomes a
//! minimum-phase impulse response (folded cepstrum), so there is no latency
//! and no pre-ringing, and it runs as a direct FIR filter.

use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use super::*;
use crate::fx::assets::{Table, TABLES};
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::asset("table", "Table", "tables", TABLES, "Built-in set of curves or a wavetable (WAV, 2048 samples per frame) in fx/tables"),
    Spec::number("cutoff", "Cutoff", "Hz", Log, (60.0, 20_000.0), 2_000.0, "Moves the curve up and down"),
    Spec::number("position", "Position", "", Linear, (0.0, 1.0), 0.0, "Which curve of the table. Blends between neighbours"),
    Spec::number("amount", "Amount", "", Linear, (0.0, 2.0), 1.0, "Depth of the curve. 0 is no filter"),
    Spec::number("gain", "Gain", "dB", Linear, (-24.0, 24.0), 0.0, "Output level"),
];

pub static KIND: EffectKind = EffectKind {
    key: "filter_table",
    name: "Filter Table",
    group: "Tone",
    help: "Morphs through a table of filter curves",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |loaded| Box::new(FilterTable::new(loaded.table.clone().unwrap_or_else(|| Arc::new(Table::builtin(TABLES[0]).unwrap_or_default())))),
    picture: |i| match i.table {
        Some(t) => Picture::response(300, (-48.0, 12.0), |hz| t.level(i.p[2], hz, i.p[1]) * i.p[3] + i.p[4]),
        None => Picture::response(2, (-48.0, 12.0), |_| 0.0),
    },
};

const TAPS: usize = 768;
const FFT: usize = 4096;
/// Frames between two new filters, and their crossfade
const UPDATE: usize = 256;
/// Deepest point of a curve. Deeper ones need more taps than we have.
const FLOOR: f32 = -60.0;

struct FilterTable {
    table: Arc<Table>,
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    time: Vec<f32>,
    bins: Vec<Complex32>,
    scratch: Vec<Complex32>,
    /// Reversed taps: playing, and being faded to
    taps: [Vec<f32>; 2],
    recent: [Vec<f32>; 2],
    at: usize,
    left: usize,
    made_for: [f32; 4],
}

impl FilterTable {
    fn new(table: Arc<Table>) -> Self {
        let mut planner = RealFftPlanner::new();
        let (forward, back) = (planner.plan_fft_forward(FFT), planner.plan_fft_inverse(FFT));
        let scratch = vec![Complex32::default(); forward.get_scratch_len().max(back.get_scratch_len())];
        Self {
            table,
            forward,
            back,
            time: vec![0.0; FFT],
            bins: vec![Complex32::default(); FFT / 2 + 1],
            scratch,
            taps: [vec![0.0; TAPS], vec![0.0; TAPS]],
            recent: [vec![0.0; 2 * TAPS], vec![0.0; 2 * TAPS]],
            at: 0,
            left: 0,
            made_for: [f32::NAN; 4],
        }
    }

    /// Build the minimum-phase filter for the current curve into `taps[1]`
    fn design(&mut self, p: &[f32]) {
        let (cutoff, position, amount, gain) = (p[1], p[2], p[3], p[4]);
        for (k, b) in self.bins.iter_mut().enumerate() {
            let hz = (k as f32 * RATE / FFT as f32).max(1.0);
            let level = (self.table.level(position, hz, cutoff) * amount).clamp(FLOOR, 24.0) + gain;
            *b = Complex32::new(level * (std::f32::consts::LN_10 / 20.0), 0.0);
        }
        // Real cepstrum of the log level, folded onto positive time
        let scale = 1.0 / FFT as f32;
        let _ = self.back.process_with_scratch(&mut self.bins, &mut self.time, &mut self.scratch);
        self.time[0] *= scale;
        self.time[FFT / 2] *= scale;
        self.time[1..FFT / 2].iter_mut().for_each(|t| *t *= 2.0 * scale);
        self.time[FFT / 2 + 1..].fill(0.0);
        let _ = self.forward.process_with_scratch(&mut self.time, &mut self.bins, &mut self.scratch);
        for b in self.bins.iter_mut() {
            let (sin, cos) = b.im.sin_cos();
            *b = Complex32::new(cos, sin) * b.re.exp();
        }
        self.bins[0].im = 0.0;
        self.bins[FFT / 2].im = 0.0;
        let _ = self.back.process_with_scratch(&mut self.bins, &mut self.time, &mut self.scratch);
        for (i, t) in self.taps[1].iter_mut().rev().enumerate() {
            // Short fade at the end instead of a cut
            let fade = ((TAPS - i) as f32 / 128.0).min(1.0);
            *t = self.time[i] * scale * fade;
        }
    }
}

#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0.0f32; 16];
    for (a, b) in a.chunks_exact(16).zip(b.chunks_exact(16)) {
        for i in 0..16 {
            sums[i] += a[i] * b[i];
        }
    }
    sums.iter().sum()
}

impl Effect for FilterTable {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        for s in audio {
            if self.left == 0 {
                let key = [p[1], p[2], p[3], p[4]];
                if self.made_for != key {
                    let first = self.made_for[0].is_nan();
                    self.made_for = key;
                    self.design(p);
                    if first {
                        self.taps.swap(0, 1);
                    } else {
                        self.left = UPDATE;
                    }
                }
            }
            for (r, x) in self.recent.iter_mut().zip([s.left, s.right]) {
                r[self.at] = x;
                r[self.at + TAPS] = x;
            }
            let from = self.at + 1;
            let windows = [&self.recent[0][from..from + TAPS], &self.recent[1][from..from + TAPS]];
            let mut y = windows.map(|w| dot(w, &self.taps[0]));
            if self.left > 0 {
                let t = 1.0 - self.left as f32 / UPDATE as f32;
                for (y, w) in y.iter_mut().zip(windows) {
                    *y += (dot(w, &self.taps[1]) - *y) * t;
                }
                self.left -= 1;
                if self.left == 0 {
                    self.taps.swap(0, 1);
                }
            }
            self.at = (self.at + 1) % TAPS;
            *s = StereoSample::new(y[0], y[1]);
        }
    }

    fn reset(&mut self) {
        self.recent.iter_mut().for_each(|r| r.fill(0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn the_sound_follows_the_drawn_curve() {
        for name in TABLES {
            let table = Table::builtin(name).unwrap();
            let mut fx = FilterTable::new(Arc::new(table.clone()));
            let p = [0.0, 2_000.0, 0.4, 1.0, 0.0];
            let ctx = Ctx { bpm: 120.0, beat: 0.0, beats_per_frame: 1e-5, input: true, mix: 1.0, stems: None };
            let mut x = vec![StereoSample::silence(); 8_192];
            x[0] = StereoSample::mono(1.0);
            fx.process(&p, &ctx, &mut x);
            // Energy arrives early: minimum phase
            assert!(rms(&x[..64]) > rms(&x[64..128]), "{name}");
            for hz in [200.0, 900.0, 3_000.0, 8_000.0] {
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for (i, s) in x.iter().enumerate() {
                    let a = std::f64::consts::TAU * hz as f64 * i as f64 / RATE as f64;
                    re += s.left as f64 * a.cos();
                    im += s.left as f64 * a.sin();
                }
                let got = db((re * re + im * im).sqrt() as f32);
                let wanted = table.level(0.4, hz, 2_000.0).max(FLOOR);
                // Narrow holes may be a little less deep
                assert!((got - wanted).abs() < 2.5 || (wanted < -25.0 && got < -20.0), "{name} at {hz} Hz: {got} dB instead of {wanted}");
            }
        }
    }

    #[test]
    fn sweeps_without_clicks() {
        let mut rig = Rig::new("filter_table", &[("cutoff", 400.0)]);
        let mut worst = 0.0f32;
        let mut last = 0.0;
        for i in 0..400 {
            rig.set("cutoff", 400.0 * 1.008f32.powi(i));
            rig.set("position", i as f32 / 400.0);
            for s in rig.run(|n| 0.5 * (std::f32::consts::TAU * 100.0 * (n + i as usize * 128) as f32 / RATE).sin(), 128) {
                worst = worst.max((s.left - last).abs());
                last = s.left;
            }
        }
        assert!(worst < 0.08, "{worst}");
    }
}
