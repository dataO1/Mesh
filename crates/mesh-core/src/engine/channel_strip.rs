//! Channel strip of a deck: trim, isolator EQ and DJ filter
//!
//! **EQ:** a three-band isolator. A 24 dB/oct Linkwitz-Riley crossover splits
//! the sound at 250 Hz and 2.5 kHz, every band has its own gain and the bands
//! are added again. A band turned down is really gone, and its neighbours stay
//! untouched. The crossover turns the phase a little, so it only comes in when
//! a knob is moved, and leaves in the next silence once all knobs are centered.
//!
//! **Filter:** 24 dB/oct low-pass to the left, high-pass to the right.
//!
//! All controls glide, so nothing clicks at buffer borders.

use super::svf::SvfFilter;
use crate::types::{StereoBuffer, StereoSample, SAMPLE_RATE};

/// A control that glides to its target within a few milliseconds.
/// Two stages, so that the movement also starts softly.
#[derive(Debug, Clone)]
pub(super) struct Glide {
    target: f32,
    first: f32,
    value: f32,
    step: f32,
}

impl Glide {
    /// `ms`: time constant of each stage
    pub fn new(value: f32, ms: f32) -> Self {
        let step = 1.0 - (-1_000.0 / (ms * SAMPLE_RATE as f32)).exp();
        Self { target: value, first: value, value, step }
    }

    pub fn set(&mut self, target: f32) {
        self.target = target;
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn is_still(&self) -> bool {
        self.value == self.target && self.first == self.target
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        if self.is_still() {
            return self.value;
        }
        self.first += (self.target - self.first) * self.step;
        self.value += (self.first - self.value) * self.step;
        if (self.target - self.value).abs() < 1e-5 && (self.target - self.first).abs() < 1e-5 {
            self.first = self.target;
            self.value = self.target;
        }
        self.value
    }
}

/// Time constant of volume-like controls
pub(super) const GAIN_MS: f32 = 2.5;
/// Time constant of the filter knob
const FILTER_MS: f32 = 5.0;

/// Input below this level counts as silence (-100 dBFS)
const SILENCE: f32 = 1e-5;
/// Filters are cleared after this much silence
const SILENT_FRAMES: usize = SAMPLE_RATE as usize / 2;

// ── Isolator EQ ─────────────────────────────────────────────────────

const EQ_LOW_MID: f32 = 250.0;
const EQ_MID_HIGH: f32 = 2_500.0;
/// The crossover settles this long before it is heard, then fades in
const EQ_SETTLE: usize = SAMPLE_RATE as usize / 200;
const EQ_FADE: usize = SAMPLE_RATE as usize / 100;

/// 24 dB/oct Linkwitz-Riley split
#[derive(Debug, Clone)]
struct Split {
    first: SvfFilter,
    low: SvfFilter,
    high: SvfFilter,
}

impl Split {
    fn new(frequency: f32) -> Self {
        let mut svf = SvfFilter::new();
        svf.set_frequency(frequency);
        Self { first: svf.clone(), low: svf.clone(), high: svf }
    }

    #[inline]
    fn process(&mut self, s: StereoSample) -> (StereoSample, StereoSample) {
        let first = self.first.process(s.left, s.right);
        let low = self.low.process(first.low_l, first.low_r);
        let high = self.high.process(first.high_l, first.high_r);
        (StereoSample::new(low.low_l, low.low_r), StereoSample::new(high.high_l, high.high_r))
    }

    fn reset(&mut self) {
        self.first.reset();
        self.low.reset();
        self.high.reset();
    }
}

/// Three bands that add up to a flat response
#[derive(Debug, Clone)]
struct Isolator {
    low_mid: Split,
    mid_high: Split,
    /// Turns the low band's phase like the second split does for the others
    low_phase: SvfFilter,
    gains: [Glide; 3],
    /// Frames since a knob was moved. None: not in use.
    running: Option<usize>,
}

impl Isolator {
    fn new() -> Self {
        let mut low_phase = SvfFilter::new();
        low_phase.set_frequency(EQ_MID_HIGH);
        Self {
            low_mid: Split::new(EQ_LOW_MID),
            mid_high: Split::new(EQ_MID_HIGH),
            low_phase,
            gains: std::array::from_fn(|_| Glide::new(1.0, GAIN_MS)),
            running: None,
        }
    }

    /// Gain of a knob position: 0 = off, 0.5 = flat, 1 = +6 dB
    fn gain(knob: f32) -> f32 {
        if knob <= 0.5 {
            let x = (knob * 2.0).max(0.0);
            x * x
        } else {
            10.0_f32.powf((knob - 0.5) * 12.0 / 20.0)
        }
    }

    fn set_knobs(&mut self, knobs: [f32; 3]) {
        for (gain, knob) in self.gains.iter_mut().zip(knobs) {
            // A MIDI knob has no exact center
            let knob = if (knob - 0.5).abs() < 0.006 { 0.5 } else { knob };
            gain.set(Self::gain(knob));
        }
        if self.running.is_none() && !self.is_flat() {
            self.running = Some(0);
        }
    }

    fn is_flat(&self) -> bool {
        self.gains.iter().all(|g| g.is_still() && g.value == 1.0)
    }

    #[inline]
    fn process(&mut self, s: StereoSample) -> StereoSample {
        let Some(age) = self.running else { return s };
        let (low, rest) = self.low_mid.process(s);
        let (mid, high) = self.mid_high.process(rest);
        let low = self.low_phase.allpass(low);
        let wet = age.saturating_sub(EQ_SETTLE) as f32 / EQ_FADE as f32;
        if wet < 1.0 {
            self.running = Some(age + 1);
            if wet == 0.0 {
                return s;
            }
        }
        let [l, m, h] = &mut self.gains;
        let out = low * l.next() + mid * m.next() + high * h.next();
        if wet < 1.0 { s * (1.0 - wet) + out * wet } else { out }
    }

    fn reset(&mut self) {
        self.low_mid.reset();
        self.mid_high.reset();
        self.low_phase.reset();
        if self.is_flat() {
            self.running = None;
        }
    }
}

// ── DJ filter ───────────────────────────────────────────────────────

/// No filter this close to the center
const DEAD_ZONE: f32 = 0.02;
/// The filter is completely in from here on
const FULL_ZONE: f32 = 0.06;
/// Q at the center (transparent) and its theoretical maximum
const Q_MIN: f32 = 0.5;
const Q_MAX: f32 = 3.0;
/// Q rises slowly at first, fast towards the ends
const Q_POWER: f32 = 1.5;
const LP_MIN: f32 = 60.0;
const LP_MAX: f32 = 20_000.0;
const HP_MIN: f32 = 20.0;
const HP_MAX: f32 = 12_000.0;
/// Part of the sweep that the knob covers, keeps its ends musical
const SWEEP_RANGE: f32 = 0.65;
/// New coefficients every so many samples while the knob moves
const UPDATE_EVERY: usize = 8;

#[derive(Debug, Clone)]
struct DjFilter {
    stages: [SvfFilter; 2],
    knob: Glide,
    /// Knob position of the current coefficients
    tuned: f32,
    until_update: usize,
}

impl DjFilter {
    fn new() -> Self {
        Self {
            stages: [SvfFilter::new(), SvfFilter::new()],
            knob: Glide::new(0.0, FILTER_MS),
            tuned: f32::NAN,
            until_update: 0,
        }
    }

    fn tune(&mut self, knob: f32) {
        self.tuned = knob;
        let position = knob * SWEEP_RANGE;
        let q = Q_MIN + (Q_MAX - Q_MIN) * position.abs().powf(Q_POWER);
        let cutoff = if position < 0.0 {
            LP_MIN * (LP_MAX / LP_MIN).powf(1.0 + position)
        } else {
            HP_MIN * (HP_MAX / HP_MIN).powf(position)
        };
        for stage in &mut self.stages {
            stage.set_params(cutoff, q);
        }
    }

    #[inline]
    fn process(&mut self, s: StereoSample) -> StereoSample {
        let knob = self.knob.next();
        let wet = ((knob.abs() - DEAD_ZONE) / (FULL_ZONE - DEAD_ZONE)).clamp(0.0, 1.0);
        if wet == 0.0 {
            // The next use starts clean, on whichever side
            if !self.tuned.is_nan() {
                self.reset();
            }
            return s;
        }
        if self.until_update == 0 {
            if self.tuned != knob {
                self.tune(knob);
            }
            self.until_update = UPDATE_EVERY;
        }
        self.until_update -= 1;

        let [first, second] = &mut self.stages;
        let a = first.process(s.left, s.right);
        let out = if knob < 0.0 {
            let b = second.process(a.low_l, a.low_r);
            StereoSample::new(b.low_l, b.low_r)
        } else {
            let b = second.process(a.high_l, a.high_r);
            StereoSample::new(b.high_l, b.high_r)
        };
        if wet < 1.0 { s * (1.0 - wet) + out * wet } else { out }
    }

    fn reset(&mut self) {
        for stage in &mut self.stages {
            stage.reset();
        }
        self.tuned = f32::NAN;
        self.until_update = 0;
    }
}

// ── Channel strip ───────────────────────────────────────────────────

/// Channel strip state for a single deck
#[derive(Debug, Clone)]
pub struct ChannelStrip {
    /// Trim/gain control (-24 to +12 dB, stored as linear multiplier)
    pub trim: f32,
    /// EQ bands (0.0 = off, 0.5 = flat, 1.0 = +6 dB)
    pub eq_lo: f32,
    pub eq_mid: f32,
    pub eq_hi: f32,
    /// Filter position (-1.0 = full LP, 0.0 = flat, 1.0 = full HP)
    pub filter: f32,
    /// Volume fader (0.0 to 1.0)
    pub volume: f32,
    /// Cue button state (routes to cue bus)
    pub cue_enabled: bool,

    trim_glide: Glide,
    isolator: Isolator,
    dj_filter: DjFilter,
    /// Silent input frames in a row
    silent: usize,
}

impl Default for ChannelStrip {
    fn default() -> Self {
        Self {
            trim: 1.0,
            eq_lo: 0.5,
            eq_mid: 0.5,
            eq_hi: 0.5,
            filter: 0.0,
            volume: 1.0,
            cue_enabled: false,
            trim_glide: Glide::new(1.0, GAIN_MS),
            isolator: Isolator::new(),
            dj_filter: DjFilter::new(),
            silent: 0,
        }
    }
}

impl ChannelStrip {
    /// Create a new channel strip with default settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Set trim in dB (-24 to +12)
    pub fn set_trim_db(&mut self, db: f32) {
        self.trim = 10.0_f32.powf(db.clamp(-24.0, 12.0) / 20.0);
    }

    /// Get trim in dB
    pub fn trim_db(&self) -> f32 {
        20.0 * self.trim.log10()
    }

    /// Set EQ low band (0.0 = off, 0.5 = flat, 1.0 = +6 dB)
    pub fn set_eq_lo(&mut self, value: f32) {
        self.eq_lo = value.clamp(0.0, 1.0);
    }

    /// Set EQ mid band (0.0 = off, 0.5 = flat, 1.0 = +6 dB)
    pub fn set_eq_mid(&mut self, value: f32) {
        self.eq_mid = value.clamp(0.0, 1.0);
    }

    /// Set EQ high band (0.0 = off, 0.5 = flat, 1.0 = +6 dB)
    pub fn set_eq_hi(&mut self, value: f32) {
        self.eq_hi = value.clamp(0.0, 1.0);
    }

    /// Take over the controls of another strip
    pub(super) fn follow(&mut self, other: &ChannelStrip) {
        self.trim = other.trim;
        [self.eq_lo, self.eq_mid, self.eq_hi] = [other.eq_lo, other.eq_mid, other.eq_hi];
        self.filter = other.filter;
    }

    /// Process audio through the channel strip (trim + EQ + DJ filter)
    pub fn process(&mut self, buffer: &mut StereoBuffer) {
        self.trim_glide.set(self.trim);
        self.isolator.set_knobs([self.eq_lo, self.eq_mid, self.eq_hi]);
        self.dj_filter.knob.set(self.filter.clamp(-1.0, 1.0));

        if buffer.iter().all(|s| s.left.abs().max(s.right.abs()) < SILENCE) {
            self.silent = self.silent.saturating_add(buffer.len());
            if self.silent >= SILENT_FRAMES {
                // Rung out. Also keeps denormal numbers out of the filters.
                self.reset();
            }
        } else {
            self.silent = 0;
        }

        for sample in buffer.iter_mut() {
            let s = *sample * self.trim_glide.next();
            *sample = self.dj_filter.process(self.isolator.process(s));
        }
    }

    /// Clear all filters
    pub fn reset(&mut self) {
        self.isolator.reset();
        self.dj_filter.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = SAMPLE_RATE as f32;

    fn run(strip: &mut ChannelStrip, input: impl Fn(usize) -> f32, blocks: std::ops::Range<usize>) -> Vec<f32> {
        let mut out = Vec::new();
        for b in blocks {
            let block = (0..256).map(|i| input(b * 256 + i)).map(|v| StereoSample::new(v, v)).collect();
            let mut buffer = StereoBuffer::from_vec(block);
            strip.process(&mut buffer);
            out.extend(buffer.iter().map(|s| s.left));
        }
        out
    }

    /// Level of a settled tone in dB relative to the input
    fn level(strip: &ChannelStrip, hz: f32) -> f32 {
        let tone = |i: usize| (i as f32 * hz * std::f32::consts::TAU / RATE).sin();
        let mut strip = strip.clone();
        let out = run(&mut strip, tone, 0..200);
        let tail = &out[out.len() / 2..];
        let power = tail.iter().map(|s| s * s).sum::<f32>() / tail.len() as f32;
        10.0 * (2.0 * power).max(1e-20).log10()
    }

    #[test]
    fn a_killed_band_is_gone_and_the_others_stay() {
        // (knobs, killed Hz, untouched Hz)
        let cases = [
            ([0.0, 0.5, 0.5], [30.0, 60.0], [700.0, 5_000.0]),
            ([0.5, 0.0, 0.5], [700.0, 1_000.0], [60.0, 8_000.0]),
            ([0.5, 0.5, 0.0], [10_000.0, 15_000.0], [60.0, 800.0]),
        ];
        for ([lo, mid, hi], gone, kept) in cases {
            let mut strip = ChannelStrip::new();
            strip.set_eq_lo(lo);
            strip.set_eq_mid(mid);
            strip.set_eq_hi(hi);
            for hz in gone {
                let db = level(&strip, hz);
                assert!(db < if mid == 0.0 { -24.0 } else { -45.0 }, "{lo} {mid} {hi}: {hz} Hz still at {db:.1} dB");
            }
            for hz in kept {
                let db = level(&strip, hz);
                assert!(db.abs() < 0.5, "{lo} {mid} {hi}: {hz} Hz changed by {db:.1} dB");
            }
        }
    }

    #[test]
    fn all_bands_down_is_silence() {
        let mut strip = ChannelStrip::new();
        strip.set_eq_lo(0.0);
        strip.set_eq_mid(0.0);
        strip.set_eq_hi(0.0);
        for hz in [50.0, 250.0, 1_000.0, 2_500.0, 10_000.0] {
            assert!(level(&strip, hz) < -100.0);
        }
    }

    #[test]
    fn the_running_isolator_is_flat_at_center() {
        let mut strip = ChannelStrip::new();
        strip.isolator.running = Some(0);
        for hz in [40.0, 150.0, 250.0, 400.0, 1_000.0, 2_500.0, 4_000.0, 12_000.0] {
            let db = level(&strip, hz);
            assert!(db.abs() < 0.05, "{hz} Hz: {db:.2} dB");
        }
    }

    #[test]
    fn centered_controls_change_nothing_and_silence_frees_the_eq() {
        let noise = |i: usize| ((i as u32).wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0 - 0.5;
        let mut strip = ChannelStrip::new();
        let out = run(&mut strip, noise, 0..4);
        assert!(out.iter().enumerate().all(|(i, &s)| s == noise(i)), "not bit-identical");

        strip.set_eq_lo(0.0);
        run(&mut strip, noise, 0..100);
        strip.set_eq_lo(0.5);
        run(&mut strip, noise, 0..100);
        assert!(strip.isolator.running.is_some());
        run(&mut strip, |_| 0.0, 0..100);
        assert!(strip.isolator.running.is_none());
    }

    #[test]
    fn the_filter_works_in_both_directions() {
        let mut strip = ChannelStrip::new();
        strip.filter = -1.0;
        assert!(level(&strip, 10_000.0) < -60.0);
        assert!(level(&strip, 60.0).abs() < 1.0);
        strip.filter = 1.0;
        assert!(level(&strip, 60.0) < -60.0);
        assert!(level(&strip, 10_000.0).abs() < 1.0);
    }

    /// Everything above 2 kHz from a 55 Hz tone at -6 dBFS is a click
    fn click(f: impl Fn(&mut ChannelStrip, usize)) -> f32 {
        let tone = |i: usize| 0.5 * (i as f32 * 55.0 * std::f32::consts::TAU / RATE).sin();
        let mut strip = ChannelStrip::new();
        let mut stages = [0.0_f32; 4];
        let mut peak = 0.0_f32;
        for block in 0..200 {
            f(&mut strip, block);
            for (i, x) in run(&mut strip, tone, block..block + 1).into_iter().enumerate() {
                let mut v = x;
                for s in &mut stages {
                    *s += 0.23 * (v - *s);
                    v -= *s;
                }
                if block * 256 + i > 4_000 {
                    peak = peak.max(v.abs());
                }
            }
        }
        20.0 * peak.max(1e-9).log10()
    }

    #[test]
    fn moving_controls_does_not_click() {
        let ramp = |b: usize, blocks: f32| (b.saturating_sub(40) as f32 / blocks).min(1.0);
        let cases: [(&str, f32); 6] = [
            ("low kill at once", click(|s, b| s.set_eq_lo(if b < 40 { 0.5 } else { 0.0 }))),
            ("all kills at once", click(|s, b| {
                let v = if b % 40 < 20 { 0.5 } else { 0.0 };
                s.set_eq_lo(v);
                s.set_eq_mid(v);
                s.set_eq_hi(v);
            })),
            ("trim at once", click(|s, b| s.trim = if b < 40 { 1.0 } else { 0.1 })),
            ("high-pass in 200 ms", click(|s, b| s.filter = ramp(b, 38.0))),
            ("high-pass back in 50 ms", click(|s, b| s.filter = 0.6 - 0.6 * ramp(b, 10.0))),
            ("from high-pass to low-pass at once", click(|s, b| s.filter = if b < 40 { 0.6 } else { -0.6 })),
        ];
        for (name, db) in cases {
            println!("{name}: {db:.0} dBFS");
            assert!(db < -40.0, "{name}: click of {db:.0} dBFS");
        }
    }
}
