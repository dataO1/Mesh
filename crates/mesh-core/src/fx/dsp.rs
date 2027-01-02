//! Building blocks for the effects. No allocation after construction.
//!
//! The choices made here are explained in `docs/fx-plugin-dev-guide.md`.

use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use crate::types::{StereoSample, SAMPLE_RATE};

pub const RATE: f32 = SAMPLE_RATE as f32;
/// Effects work in steps of at most this many frames. Parameters change once
/// per step (1500 times per second).
pub const TICK: usize = 32;

#[inline]
pub fn undb(db: f32) -> f32 {
    (db * (std::f32::consts::LN_10 / 20.0)).exp()
}

#[inline]
pub fn db(level: f32) -> f32 {
    20.0 * level.max(1e-6).log10()
}

/// Feedback coefficient of a one-pole that covers 63 % of a step in `ms`
#[inline]
pub fn time_coeff(ms: f32) -> f32 {
    let frames = ms.max(0.0) * 0.001 * RATE;
    if frames < 1.0 { 0.0 } else { (-1.0 / frames).exp() }
}

/// Transparent up to ±0.7, never exceeds ±1. Keeps feedback loops finite.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    const T: f32 = 0.7;
    let a = x.abs();
    if a <= T { x } else { (T + (1.0 - T) * ((a - T) / (1.0 - T)).tanh()).copysign(x) }
}

#[inline]
pub fn map(s: StereoSample, mut f: impl FnMut(f32) -> f32) -> StereoSample {
    StereoSample::new(f(s.left), f(s.right))
}

/// Mid/side width: 0 = mono, 1 = unchanged, 2 = double sides
#[inline]
pub fn widen(s: StereoSample, width: f32) -> StereoSample {
    let mid = 0.5 * (s.left + s.right);
    let side = 0.5 * (s.left - s.right) * width;
    StereoSample::new(mid + side, mid - side)
}

/// Flushes denormal numbers to zero while it lives. They make decaying tails
/// up to a hundred times more expensive.
pub struct NoDenormals(#[allow(dead_code)] u64);

impl NoDenormals {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let mut old = 0u32;
            std::arch::asm!("stmxcsr [{}]", in(reg) &mut old, options(nostack));
            let new = old | 0x8040;
            std::arch::asm!("ldmxcsr [{}]", in(reg) &new, options(nostack));
            return Self(old as u64);
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            let old: u64;
            std::arch::asm!("mrs {}, fpcr", out(reg) old, options(nomem, nostack));
            std::arch::asm!("msr fpcr, {}", in(reg) old | (1 << 24), options(nomem, nostack));
            return Self(old);
        }
        #[allow(unreachable_code)]
        Self(0)
    }
}

impl Drop for NoDenormals {
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let old = self.0 as u32;
            std::arch::asm!("ldmxcsr [{}]", in(reg) &old, options(nostack));
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            std::arch::asm!("msr fpcr, {}", in(reg) self.0, options(nomem, nostack));
        }
    }
}

/// A value that moves in a straight line within each step
#[derive(Debug, Clone, Copy, Default)]
pub struct Ramp {
    now: f32,
    step: f32,
}

impl Ramp {
    pub fn new(value: f32) -> Self {
        Self { now: value, step: 0.0 }
    }

    /// Reach `target` after `frames` calls of `next`
    #[inline]
    pub fn aim(&mut self, target: f32, frames: usize) {
        self.step = (target - self.now) / frames.max(1) as f32;
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        self.now += self.step;
        self.now
    }

    pub fn now(&self) -> f32 {
        self.now
    }
}

/// Stereo delay line with a power-of-two length
pub struct Delay {
    buffer: Vec<StereoSample>,
    mask: usize,
    write: usize,
    /// Frames since the last clear. Older ones count as silence, so a clear
    /// costs nothing on the audio thread.
    age: usize,
}

impl Delay {
    pub fn seconds(s: f32) -> Self {
        Self::frames((s * RATE) as usize + 8)
    }

    pub fn frames(n: usize) -> Self {
        let n = n.next_power_of_two();
        Self { buffer: vec![StereoSample::silence(); n], mask: n - 1, write: 0, age: 0 }
    }

    /// Longest delay for [`Delay::read_smooth`]
    pub fn longest(&self) -> f32 {
        (self.buffer.len() - 4) as f32
    }

    #[inline]
    pub fn push(&mut self, s: StereoSample) {
        self.write = self.write.wrapping_add(1);
        self.age = self.age.saturating_add(1);
        self.buffer[self.write & self.mask] = s;
    }

    /// 0 is the last written frame
    #[inline]
    pub fn read(&self, frames: usize) -> StereoSample {
        if frames >= self.age {
            return StereoSample::silence();
        }
        self.buffer[self.write.wrapping_sub(frames) & self.mask]
    }

    /// Between two frames, with 4-point Hermite interpolation. Delays below
    /// one frame count as one.
    #[inline]
    pub fn read_smooth(&self, frames: f32) -> StereoSample {
        let frames = frames.clamp(1.0, self.longest());
        let whole = frames as usize;
        let t = frames - whole as f32;
        let at = |n: usize| self.read(n);
        hermite(at(whole - 1), at(whole), at(whole + 1), at(whole + 2), t)
    }

    pub fn clear(&mut self) {
        self.age = 0;
    }
}

/// 4-point 3rd-order Hermite between `b` (t = 0) and `c` (t = 1)
#[inline]
pub fn hermite(a: StereoSample, b: StereoSample, c: StereoSample, d: StereoSample, t: f32) -> StereoSample {
    let f = |a: f32, b: f32, c: f32, d: f32| {
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * t + c2) * t + c1) * t + b
    };
    StereoSample::new(f(a.left, b.left, c.left, d.left), f(a.right, b.right, c.right, d.right))
}

/// What an [`Svf`] does
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    LowPass,
    HighPass,
    BandPass,
    Notch,
    AllPass,
    /// Gain in dB
    Bell(f32),
    LowShelf(f32),
    HighShelf(f32),
}

/// Coefficients of a two-pole state variable filter (Simper's trapezoidal
/// form: stable when modulated, no coefficient blow-up at low frequencies)
#[derive(Debug, Clone, Copy, Default)]
pub struct Coeffs {
    g: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    m0: f32,
    m1: f32,
    m2: f32,
}

impl Coeffs {
    pub fn new(shape: Shape, hz: f32, q: f32) -> Self {
        let mut g = (PI * hz.clamp(5.0, 0.49 * RATE) / RATE).tan();
        let mut k = 1.0 / q.max(0.05);
        let (m0, m1, m2) = match shape {
            Shape::LowPass => (0.0, 0.0, 1.0),
            Shape::HighPass => (1.0, -k, -1.0),
            Shape::BandPass => (0.0, k, 0.0),
            Shape::Notch => (1.0, -k, 0.0),
            Shape::AllPass => (1.0, -2.0 * k, 0.0),
            Shape::Bell(gain) => {
                let a = 10f32.powf(gain / 40.0);
                k /= a;
                (1.0, k * (a * a - 1.0), 0.0)
            }
            Shape::LowShelf(gain) => {
                let a = 10f32.powf(gain / 40.0);
                g /= a.sqrt();
                (1.0, k * (a - 1.0), a * a - 1.0)
            }
            Shape::HighShelf(gain) => {
                let a = 10f32.powf(gain / 40.0);
                g *= a.sqrt();
                (a * a, k * (1.0 - a) * a, 1.0 - a * a)
            }
        };
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        Self { g, k, a1, a2, a3: g * a2, m0, m1, m2 }
    }

    /// Level at `hz` in dB
    pub fn response(&self, hz: f32) -> f32 {
        let (re, im) = self.transfer(hz);
        db((re * re + im * im).sqrt())
    }

    /// Complex transfer function at `hz`
    pub fn transfer(&self, hz: f32) -> (f32, f32) {
        let w = (PI * hz.min(0.499 * RATE) / RATE).tan() / self.g;
        // H = m0 + (m1·s + m2) / (s² + k·s + 1) with s = j·w
        let (dr, di) = (1.0 - w * w, self.k * w);
        let (nr, ni) = (self.m2, self.m1 * w);
        let d = (dr * dr + di * di).max(1e-20);
        (self.m0 + (nr * dr + ni * di) / d, (ni * dr - nr * di) / d)
    }
}

/// Two-pole filter for one channel
#[derive(Debug, Clone, Copy, Default)]
pub struct Svf1 {
    ic1: f32,
    ic2: f32,
}

impl Svf1 {
    #[inline]
    pub fn process(&mut self, c: &Coeffs, x: f32) -> f32 {
        let v3 = x - self.ic2;
        let v1 = c.a1 * self.ic1 + c.a2 * v3;
        let v2 = self.ic2 + c.a2 * self.ic1 + c.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        c.m0 * x + c.m1 * v1 + c.m2 * v2
    }
}

/// Two-pole stereo filter
#[derive(Debug, Clone, Copy)]
pub struct Svf {
    pub c: Coeffs,
    left: Svf1,
    right: Svf1,
}

impl Svf {
    pub fn new(shape: Shape, hz: f32, q: f32) -> Self {
        Self { c: Coeffs::new(shape, hz, q), left: Svf1::default(), right: Svf1::default() }
    }

    /// Butterworth low-pass or high-pass
    pub fn cut(shape: Shape, hz: f32) -> Self {
        Self::new(shape, hz, FRAC_1_SQRT_2)
    }

    #[inline]
    pub fn set(&mut self, shape: Shape, hz: f32, q: f32) {
        self.c = Coeffs::new(shape, hz, q);
    }

    #[inline]
    pub fn process(&mut self, s: StereoSample) -> StereoSample {
        StereoSample::new(self.left.process(&self.c, s.left), self.right.process(&self.c, s.right))
    }

    pub fn reset(&mut self) {
        self.left = Svf1::default();
        self.right = Svf1::default();
    }
}

/// High-pass and low-pass in one, as most effects need them. At the ends of
/// their ranges the filters are out of the signal path.
pub struct CutPair {
    low: Svf,
    high: Svf,
    set: (f32, f32),
}

impl Default for CutPair {
    fn default() -> Self {
        Self { low: Svf::cut(Shape::HighPass, 20.0), high: Svf::cut(Shape::LowPass, 20_000.0), set: (20.0, 20_000.0) }
    }
}

impl CutPair {
    #[inline]
    pub fn set(&mut self, low_hz: f32, high_hz: f32) {
        if self.set != (low_hz, high_hz) {
            self.set = (low_hz, high_hz);
            self.low.set(Shape::HighPass, low_hz, FRAC_1_SQRT_2);
            self.high.set(Shape::LowPass, high_hz, FRAC_1_SQRT_2);
        }
    }

    #[inline]
    pub fn process(&mut self, mut s: StereoSample) -> StereoSample {
        if self.set.0 > 20.5 {
            s = self.low.process(s);
        }
        if self.set.1 < 19_500.0 {
            s = self.high.process(s);
        }
        s
    }

    pub fn reset(&mut self) {
        self.low.reset();
        self.high.reset();
    }
}

/// Linkwitz-Riley split, 24 dB per octave
#[derive(Clone)]
pub struct Split {
    hz: f32,
    stages: [Svf; 4],
    phase: Svf,
}

impl Split {
    pub fn new(hz: f32) -> Self {
        let (lp, hp) = (Svf::cut(Shape::LowPass, hz), Svf::cut(Shape::HighPass, hz));
        Self { hz, stages: [lp, lp, hp, hp], phase: Svf::cut(Shape::AllPass, hz) }
    }

    pub fn set(&mut self, hz: f32) {
        if hz != self.hz {
            self.hz = hz;
            let (lp, hp) = (Coeffs::new(Shape::LowPass, hz, FRAC_1_SQRT_2), Coeffs::new(Shape::HighPass, hz, FRAC_1_SQRT_2));
            self.stages[0].c = lp;
            self.stages[1].c = lp;
            self.stages[2].c = hp;
            self.stages[3].c = hp;
            self.phase.c = Coeffs::new(Shape::AllPass, hz, FRAC_1_SQRT_2);
        }
    }

    /// (low, high). Their sum has the input's level at every frequency.
    #[inline]
    pub fn split(&mut self, s: StereoSample) -> (StereoSample, StereoSample) {
        let [l1, l2, h1, h2] = &mut self.stages;
        (l2.process(l1.process(s)), h2.process(h1.process(s)))
    }

    /// The phase shift of `split` without the split, for bands that skip it
    #[inline]
    pub fn align(&mut self, s: StereoSample) -> StereoSample {
        self.phase.process(s)
    }

    pub fn reset(&mut self) {
        self.stages.iter_mut().for_each(Svf::reset);
        self.phase.reset();
    }
}

/// Splits into N + 1 bands that add up flat
pub struct Crossover {
    splits: Vec<Split>,
    /// `align[band][split]`: lower bands get the phase of the later splits
    align: Vec<Vec<Split>>,
}

impl Crossover {
    pub fn new(hz: &[f32]) -> Self {
        Self {
            splits: hz.iter().map(|&f| Split::new(f)).collect(),
            align: (0..hz.len()).map(|band| hz[band + 1..].iter().map(|&f| Split::new(f)).collect()).collect(),
        }
    }

    pub fn set(&mut self, index: usize, hz: f32) {
        if let Some(s) = self.splits.get_mut(index) {
            s.set(hz);
        }
        for (band, splits) in self.align.iter_mut().enumerate() {
            if let Some(s) = index.checked_sub(band + 1).and_then(|i| splits.get_mut(i)) {
                s.set(hz);
            }
        }
    }

    /// Fills `bands` (one more than there are splits)
    #[inline]
    pub fn process(&mut self, input: StereoSample, bands: &mut [StereoSample]) {
        let mut rest = input;
        for (i, split) in self.splits.iter_mut().enumerate() {
            let (mut low, high) = split.split(rest);
            for later in &mut self.align[i] {
                low = later.align(low);
            }
            bands[i] = low;
            rest = high;
        }
        bands[self.splits.len()] = rest;
    }

    pub fn reset(&mut self) {
        self.splits.iter_mut().for_each(Split::reset);
        self.align.iter_mut().flatten().for_each(Split::reset);
    }
}

/// Chain of first-order allpasses, one half of a polyphase half-band filter
#[derive(Clone, Copy)]
struct AllpassChain<const N: usize> {
    a: [f32; N],
    x: [StereoSample; N],
    y: [StereoSample; N],
}

impl<const N: usize> AllpassChain<N> {
    fn new(a: [f32; N]) -> Self {
        Self { a, x: [StereoSample::silence(); N], y: [StereoSample::silence(); N] }
    }

    #[inline]
    fn process(&mut self, mut s: StereoSample) -> StereoSample {
        for i in 0..N {
            let out = StereoSample::new(
                self.a[i] * (s.left - self.y[i].left) + self.x[i].left,
                self.a[i] * (s.right - self.y[i].right) + self.x[i].right,
            );
            self.x[i] = s;
            self.y[i] = out;
            s = out;
        }
        s
    }
}

/// Half-band filter from two allpass chains
#[derive(Clone, Copy)]
struct HalfBand<const N: usize> {
    a: AllpassChain<N>,
    b: AllpassChain<N>,
}

impl<const N: usize> HalfBand<N> {
    fn new(a: [f32; N], b: [f32; N]) -> Self {
        Self { a: AllpassChain::new(a), b: AllpassChain::new(b) }
    }

    #[inline]
    fn up(&mut self, s: StereoSample) -> [StereoSample; 2] {
        [self.a.process(s), self.b.process(s)]
    }

    #[inline]
    fn down(&mut self, s: [StereoSample; 2]) -> StereoSample {
        (self.a.process(s[1]) + self.b.process(s[0])) * 0.5
    }
}

/// Runs a distortion at 4 times the sample rate.
///
/// Polyphase IIR half-bands: no block delay, a few samples of phase shift
/// near 20 kHz. Distortions therefore mix their dry signal inside.
pub struct Oversampler {
    up1: HalfBand<6>,
    up2: HalfBand<3>,
    down2: HalfBand<3>,
    down1: HalfBand<6>,
}

impl Default for Oversampler {
    fn default() -> Self {
        let steep = HalfBand::new(
            [0.036_681_503, 0.274_631_76, 0.561_098_97, 0.769_741_83, 0.892_260_8, 0.962_094_55],
            [0.136_547_62, 0.423_138_62, 0.677_540_05, 0.839_889_6, 0.931_541_96, 0.987_816_37],
        );
        let wide = HalfBand::new([0.060_297_39, 0.412_590_72, 0.772_715_65], [0.215_971_44, 0.604_358_6, 0.923_886_14]);
        Self { up1: steep, up2: wide, down2: wide, down1: steep }
    }
}

impl Oversampler {
    #[inline]
    pub fn process(&mut self, s: StereoSample, mut f: impl FnMut(StereoSample) -> StereoSample) -> StereoSample {
        let half = self.up1.up(s).map(|x| {
            let quarter = self.up2.up(x).map(&mut f);
            self.down2.down(quarter)
        });
        self.down1.down(half)
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Turns a signal into two that are 90° apart (Niemitalo's allpass pair,
/// accurate from about 20 Hz to 20 kHz)
#[derive(Clone, Copy, Default)]
pub struct Hilbert {
    real: [[f32; 4]; 4],
    imag: [[f32; 4]; 4],
    last: f32,
}

impl Hilbert {
    const A: [f32; 4] = [0.692_387_8, 0.936_065_43, 0.988_229_5, 0.998_748_85];
    const B: [f32; 4] = [0.402_192_12, 0.856_171_1, 0.972_290_95, 0.995_288_5];

    #[inline]
    fn chain(state: &mut [[f32; 4]; 4], a: [f32; 4], mut x: f32) -> f32 {
        for (s, a) in state.iter_mut().zip(a) {
            // y[n] = a²·(x[n] + y[n-2]) - x[n-2]
            let y = a * a * (x + s[3]) - s[1];
            *s = [x, s[0], y, s[2]];
            x = y;
        }
        x
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> (f32, f32) {
        let re = std::mem::replace(&mut self.last, Self::chain(&mut self.real, Self::A, x));
        (re, Self::chain(&mut self.imag, Self::B, x))
    }
}

/// Phase (0 to 1) of a modulation that runs in time with the beat.
///
/// Moves on evenly and is pulled towards the beat, so a tempo change or a
/// jump of the deck never makes it jump.
#[derive(Debug, Clone, Copy, Default)]
pub struct BeatPhase {
    phase: f64,
    beats: f32,
}

impl BeatPhase {
    /// Move on by `frames`. `beats` is the length of one cycle. Returns the
    /// phase at the start of the step and its change per frame.
    pub fn advance(&mut self, ctx: &super::Ctx, beats: f32, frames: usize) -> (f32, f32) {
        let beats = beats.max(1.0 / 64.0);
        let start = self.phase;
        let mut per_frame = ctx.beats_per_frame / beats as f64;
        if self.beats == beats {
            let mut off = (ctx.beat / beats as f64).rem_euclid(1.0) - start;
            off -= off.round();
            // Slow sweeps catch up slowly, or a small tempo change is heard as a fast sweep
            per_frame += (off * 0.0005).clamp(-0.5 * per_frame, 0.5 * per_frame);
        }
        self.beats = beats;
        self.phase = (start + per_frame * frames as f64).rem_euclid(1.0);
        (start as f32, per_frame as f32)
    }

    pub fn now(&self) -> f32 {
        self.phase as f32
    }
}

/// Modulation shapes, -1 to 1 over one cycle
pub const SHAPES: &[&str] = &["sine", "triangle", "up", "down", "square"];

#[inline]
pub fn wave(shape: usize, phase: f32) -> f32 {
    let p = phase - phase.floor();
    match shape {
        0 => (p * TAU).sin(),
        1 => 1.0 - 4.0 * ((p + 0.75).fract() - 0.5).abs(),
        2 => 2.0 * p - 1.0,
        3 => 1.0 - 2.0 * p,
        _ => if p < 0.5 { 1.0 } else { -1.0 },
    }
}

/// Level follower with separate attack and release
#[derive(Debug, Clone, Copy, Default)]
pub struct Follower(pub f32);

impl Follower {
    #[inline]
    pub fn follow(&mut self, x: f32, attack: f32, release: f32) -> f32 {
        let c = if x > self.0 { attack } else { release };
        self.0 = c * self.0 + (1.0 - c) * x;
        self.0
    }
}

/// Lowers an effect's output while its input is loud
#[derive(Debug, Clone, Copy, Default)]
pub struct Ducker(Follower);

impl Ducker {
    /// Gain for the wet signal
    #[inline]
    pub fn gain(&mut self, input: StereoSample, depth_db: f32) -> f32 {
        // 2 ms attack, 180 ms release
        let level = self.0.follow(input.peak(), 0.989_637, 0.999_884_3);
        if depth_db <= 0.0 { 1.0 } else { undb(-depth_db * (level * 3.0).min(1.0)) }
    }
}

/// Small fast random numbers
#[derive(Debug, Clone, Copy)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed | 1)
    }

    /// 0 to 1
    #[inline]
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    /// -1 to 1
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        2.0 * self.unit() - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, i: usize) -> f32 {
        (TAU * hz * i as f32 / RATE).sin()
    }

    #[test]
    fn crossover_adds_up_flat() {
        for hz in [40.0, 150.0, 400.0, 1_000.0, 2_500.0, 9_000.0] {
            let mut x = Crossover::new(&[150.0, 1_000.0, 2_500.0]);
            let mut bands = [StereoSample::silence(); 4];
            let (mut a, mut b) = (0.0, 0.0);
            for i in 0..48_000 {
                let s = tone(hz, i);
                x.process(StereoSample::mono(s), &mut bands);
                if i > 24_000 {
                    a += s * s;
                    b += bands.iter().map(|b| b.left).sum::<f32>().powi(2);
                }
            }
            assert!((10.0 * (b / a).log10()).abs() < 0.05, "{hz} Hz");
        }
    }

    #[test]
    fn oversampling_is_transparent_and_keeps_aliases_out() {
        for hz in [50.0, 1_000.0, 10_000.0, 18_000.0] {
            let mut os = Oversampler::default();
            let power: f32 = (0..9_600).map(|i| os.process(StereoSample::mono(tone(hz, i)), |s| s).left).skip(4_800).map(|y| y * y).sum();
            let level = (power / 2_400.0).sqrt();
            assert!((level - 1.0).abs() < 0.02, "{hz} Hz: {level}");
        }
        // Third harmonic of 15 kHz would fold to 3 kHz. Of what is left,
        // the 13th folds there even at 192 kHz.
        let level_at = |f: &mut dyn FnMut(f32) -> f32| {
            let (mut re, mut im) = (0.0, 0.0);
            for i in 0..48_000 {
                let y = f(tone(15_000.0, i));
                re += y * tone(3_000.0, i);
                im += y * tone(3_000.0, i + 4);
            }
            db((re * re + im * im).sqrt() / 24_000.0)
        };
        let mut os = Oversampler::default();
        let plain = level_at(&mut |x| (3.0 * x).tanh());
        let clean = level_at(&mut |x| os.process(StereoSample::mono(x), |s| map(s, |x| (3.0 * x).tanh())).left);
        assert!(plain > -25.0 && clean < plain - 40.0, "{plain} dB without, {clean} dB with");
    }

    #[test]
    fn hilbert_outputs_are_90_degrees_apart() {
        for hz in [60.0, 1_000.0, 12_000.0] {
            let mut h = Hilbert::default();
            for i in 0..24_000 {
                let (a, b) = h.process(tone(hz, i));
                if i > 12_000 {
                    assert!(((a * a + b * b).sqrt() - 1.0).abs() < 0.03, "{hz} Hz");
                }
            }
        }
    }

    #[test]
    fn filter_response_matches_the_filter() {
        for (shape, hz) in [(Shape::LowPass, 1_000.0), (Shape::Bell(6.0), 1_500.0), (Shape::HighShelf(-9.0), 3_000.0), (Shape::LowShelf(4.0), 300.0)] {
            let mut f = Svf::new(shape, 1_200.0, 1.4);
            let power: f32 = (0..24_000).map(|i| f.process(StereoSample::mono(tone(hz, i))).left).skip(12_000).map(|y| y * y).sum();
            let level = db((power / 6_000.0).sqrt());
            assert!((level - f.c.response(hz)).abs() < 0.05, "{shape:?}: {} and {}", level, f.c.response(hz));
        }
    }

    #[test]
    fn delay_reads_between_frames() {
        let mut d = Delay::frames(64);
        (0..40).for_each(|i| d.push(StereoSample::mono(i as f32)));
        assert_eq!(d.read(3).left, 36.0);
        assert!((d.read_smooth(3.25).left - 35.75).abs() < 1e-4);
    }
}
