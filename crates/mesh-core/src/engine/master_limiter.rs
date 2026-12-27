//! Master limiter: transparent two-stage lookahead peak limiter
//!
//! Master signal chain: master volume → **limiter** → safety clipper → output
//!
//! All levels are gain reduction in dB (0 = none). Per sample:
//!
//! 1. `need`: how much the louder channel exceeds the ceiling. One gain for
//!    both channels, so the stereo image stays put.
//! 2. **Hold**: the highest `need` of the last `W + HOLD` samples, so the gain
//!    does not follow the waveform of a bass note.
//! 3. **Slow stage**: follows the held value and carries the average reduction.
//! 4. **Fast stage**: covers what the slow stage does not reach (short peaks).
//! 5. **Smoothing**: three box filters in a row, `W` samples long together.
//! 6. The audio is delayed by `W - 1` samples, so the smoothed gain has fully
//!    arrived when the peak does. The output never exceeds the ceiling.
//!
//! There is no true-peak detection: it needs more gain reduction for the same
//! signal. The ceiling leaves 1 dB for peaks between samples instead.
//!
//! No allocation and constant memory in `process`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::types::{StereoBuffer, SAMPLE_RATE};

/// Highest sample value the limiter lets through
const CEILING_DB: f32 = -1.0;
/// Lookahead, and the latency of the limiter
const LOOKAHEAD_SECS: f64 = 0.005;
/// Extra time the reduction is held after a peak
const HOLD_SECS: f64 = 0.020;
/// Slow stage time constants
const SLOW_ATTACK_SECS: f64 = 0.100;
const SLOW_RELEASE_SECS: f64 = 1.000;
/// Fast stage release time constant
const FAST_RELEASE_SECS: f64 = 0.060;
/// Reduction from which the clip indicator lights up
const INDICATOR_DB: f64 = 1.0;
/// Reductions below this (dB) count as none
const SILENT_DB: f64 = 1e-5;

/// Highest value of the last `window` samples (monotonic queue, fixed memory)
struct SlidingMax {
    window: u64,
    /// (sample index, value), values falling from front to back
    ring: Vec<(u64, f64)>,
    head: usize,
    len: usize,
    now: u64,
}

impl SlidingMax {
    fn new(window: usize) -> Self {
        Self { window: window as u64, ring: vec![(0, 0.0); window + 1], head: 0, len: 0, now: 0 }
    }

    #[inline]
    fn process(&mut self, value: f64) -> f64 {
        let cap = self.ring.len();
        while self.len > 0 && self.ring[(self.head + self.len - 1) % cap].1 <= value {
            self.len -= 1;
        }
        self.ring[(self.head + self.len) % cap] = (self.now, value);
        self.len += 1;
        while self.ring[self.head].0 + self.window <= self.now {
            self.head = (self.head + 1) % cap;
            self.len -= 1;
        }
        self.now += 1;
        self.ring[self.head].1
    }
}

/// Moving average
struct BoxFilter {
    ring: Vec<f64>,
    pos: usize,
    sum: f64,
}

impl BoxFilter {
    fn new(len: usize) -> Self {
        Self { ring: vec![0.0; len.max(1)], pos: 0, sum: 0.0 }
    }

    #[inline]
    fn process(&mut self, value: f64) -> f64 {
        self.sum += value - self.ring[self.pos];
        self.ring[self.pos] = value;
        self.pos += 1;
        if self.pos == self.ring.len() {
            self.pos = 0;
            // Start each round from an exact sum, so rounding errors cannot grow
            self.sum = self.ring.iter().sum();
        }
        self.sum / self.ring.len() as f64
    }
}

/// Stereo-linked two-stage lookahead limiter
pub struct MasterLimiter {
    ceiling: f32,
    hold: SlidingMax,
    slow: f64,
    slow_attack: f64,
    slow_release: f64,
    fast: f64,
    fast_release: f64,
    smoothing: [BoxFilter; 3],
    delay: Vec<[f32; 2]>,
    delay_pos: usize,
    indicator: Arc<AtomicBool>,
}

impl MasterLimiter {
    /// Limiter with the default ceiling of -1 dBFS
    pub fn new() -> Self {
        Self::with_ceiling_db(CEILING_DB)
    }

    /// Limiter with a custom ceiling in dBFS
    pub fn with_ceiling_db(db: f32) -> Self {
        let rate = SAMPLE_RATE as f64;
        let lookahead = (LOOKAHEAD_SECS * rate).round() as usize;
        let (a, b) = (lookahead / 2, lookahead / 3);
        let c = lookahead - a - b;
        // Length of the three box filters in a row
        let width = a + b + c - 2;
        let hold = (HOLD_SECS * rate).round() as usize;
        let one_pole = |secs: f64| 1.0 - (-1.0 / (secs * rate)).exp();
        Self {
            ceiling: 10.0_f32.powf(db / 20.0),
            hold: SlidingMax::new(width + hold),
            slow: 0.0,
            slow_attack: one_pole(SLOW_ATTACK_SECS),
            slow_release: one_pole(SLOW_RELEASE_SECS),
            fast: 0.0,
            fast_release: (-1.0 / (FAST_RELEASE_SECS * rate)).exp(),
            smoothing: [BoxFilter::new(a), BoxFilter::new(b), BoxFilter::new(c)],
            delay: vec![[0.0; 2]; width - 1],
            delay_pos: 0,
            indicator: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Latency in samples
    pub fn latency_samples(&self) -> usize {
        self.delay.len()
    }

    /// Flag set when the limiter works noticeably (more than 1 dB).
    /// The audio thread sets it, the UI reads and clears it.
    pub fn indicator(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.indicator)
    }

    /// Process a stereo buffer in place
    pub fn process(&mut self, buffer: &mut StereoBuffer) {
        let mut most = 0.0_f64;
        for sample in buffer.iter_mut() {
            let peak = sample.left.abs().max(sample.right.abs());
            let need = if peak > self.ceiling {
                20.0 * (peak as f64 / self.ceiling as f64).log10()
            } else {
                0.0
            };
            let held = self.hold.process(need);

            let speed = if held > self.slow { self.slow_attack } else { self.slow_release };
            self.slow += speed * (held - self.slow);
            if held == 0.0 && self.slow < SILENT_DB {
                self.slow = 0.0;
            }
            self.fast = (held - self.slow).max(0.0).max(self.fast * self.fast_release);
            if self.fast < SILENT_DB {
                self.fast = 0.0;
            }

            let mut reduction = self.slow + self.fast;
            // Never below what is needed, also after the snaps to zero above
            reduction = reduction.max(held);
            for filter in &mut self.smoothing {
                reduction = filter.process(reduction);
            }
            most = most.max(reduction);

            let delayed = std::mem::replace(&mut self.delay[self.delay_pos], [sample.left, sample.right]);
            self.delay_pos = (self.delay_pos + 1) % self.delay.len();
            if reduction > SILENT_DB {
                let gain = 10.0_f64.powf(-reduction / 20.0) as f32;
                sample.left = delayed[0] * gain;
                sample.right = delayed[1] * gain;
            } else {
                sample.left = delayed[0];
                sample.right = delayed[1];
            }
        }
        if most > INDICATOR_DB {
            self.indicator.store(true, Ordering::Relaxed);
        }
    }
}

impl Default for MasterLimiter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::StereoSample;

    fn run(limiter: &mut MasterLimiter, input: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        for chunk in input.chunks(256) {
            let mut buf = StereoBuffer::from_vec(chunk.iter().map(|&s| StereoSample::new(s, -0.5 * s)).collect());
            limiter.process(&mut buf);
            out.extend(buf.iter().map(|s| s.left));
        }
        out
    }

    fn noise(n: usize, level: f32) -> Vec<f32> {
        let mut x = 0x1234_5678_u32;
        (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x as f32 / u32::MAX as f32 * 2.0 - 1.0) * level
            })
            .collect()
    }

    #[test]
    fn output_is_only_delayed_below_the_ceiling() {
        let mut limiter = MasterLimiter::new();
        let input = noise(20_000, 0.88);
        let out = run(&mut limiter, &input);
        let d = limiter.latency_samples();
        assert_eq!(&out[d..], &input[..input.len() - d]);
        assert!(!limiter.indicator().load(Ordering::Relaxed));
    }

    #[test]
    fn latency_is_five_milliseconds() {
        let d = MasterLimiter::new().latency_samples();
        assert!((230..=240).contains(&d), "{d}");
    }

    #[test]
    fn never_exceeds_the_ceiling() {
        let ceiling = 10.0_f32.powf(CEILING_DB / 20.0) * 1.000_01;
        let sine: Vec<f32> =
            (0..96_000).map(|i| 4.0 * (2.0 * std::f32::consts::PI * 50.0 * i as f32 / 48_000.0).sin()).collect();
        let mut steps = vec![0.1; 48_000];
        for i in (1_000..47_000).step_by(3_777) {
            steps[i] = 3.9;
            steps[i + 1] = -2.0;
        }
        for input in [noise(96_000, 4.0), sine, steps] {
            let mut limiter = MasterLimiter::new();
            let peak = run(&mut limiter, &input).iter().fold(0.0_f32, |m, s| m.max(s.abs()));
            assert!(peak <= ceiling, "peak {peak}");
            assert!(limiter.indicator().load(Ordering::Relaxed));
        }
    }

    #[test]
    fn bass_stays_clean() {
        // 50 Hz pushed 6 dB over: the gain must not follow the waveform
        let n = 48_000 * 4;
        let input: Vec<f32> =
            (0..n).map(|i| 2.0 * (2.0 * std::f64::consts::PI * 50.0 * i as f64 / 48_000.0).sin() as f32).collect();
        let out = run(&mut MasterLimiter::new(), &input);
        let tail = &out[n - 48_000..];
        let (mut re, mut im) = (0.0_f64, 0.0_f64);
        for (i, &s) in tail.iter().enumerate() {
            let p = 2.0 * std::f64::consts::PI * 50.0 * i as f64 / 48_000.0;
            re += s as f64 * p.cos();
            im += s as f64 * p.sin();
        }
        let fundamental = 2.0 * (re * re + im * im) / tail.len() as f64;
        let total: f64 = tail.iter().map(|&s| (s as f64).powi(2)).sum();
        let distortion = ((total - fundamental).max(0.0) / fundamental).sqrt();
        assert!(distortion < 0.001, "distortion {distortion}");
    }

    #[test]
    fn recovers_to_unity() {
        let mut limiter = MasterLimiter::new();
        run(&mut limiter, &vec![2.0; 4_800]);
        let out = run(&mut limiter, &vec![0.25; 48_000 * 15]);
        assert_eq!(*out.last().unwrap(), 0.25);
    }
}
