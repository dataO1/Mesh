//! Saturator and clipper, both at 4 times the sample rate

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const CURVES: &[&str] = &["soft", "tube", "tape", "hard", "fold", "sine"];
const SATURATE: &[Spec] = &[
    Spec::choice("curve", "Curve", CURVES, "soft: warm. tube: even harmonics. tape: gentle. hard: edgy. fold and sine: metallic when driven hard"),
    Spec::number("drive", "Drive", "dB", Linear, (0.0, 48.0), 9.0, "Level into the curve"),
    Spec::number("bias", "Bias", "", Linear, (-1.0, 1.0), 0.0, "Uneven halves of the wave, adds even harmonics"),
    Spec::number("tone", "Tone", "dB", Linear, (-12.0, 12.0), 0.0, "Tilts the sound before the curve and back after it. Positive drives highs more"),
    Spec::choice("auto", "Auto level", &["on", "off"], "Keeps about the same loudness"),
    Spec::number("output", "Output", "dB", Linear, (-24.0, 12.0), 0.0, "Level after the curve"),
];
const CLIP: &[Spec] = &[
    Spec::number("drive", "Drive", "dB", Linear, (0.0, 36.0), 0.0, "Level into the clipper"),
    Spec::number("ceiling", "Ceiling", "dB", Linear, (-24.0, 0.0), -1.0, "Nothing gets louder than this"),
    Spec::number("knee", "Knee", "", Linear, (0.0, 1.0), 0.2, "0 cuts hard, 1 bends early"),
];

pub static SATURATOR: EffectKind = EffectKind {
    key: "saturator",
    name: "Saturator",
    group: "Tone",
    help: "Harmonics and grit, with hardly any aliasing",
    params: SATURATE,
    mix: Mix::Own,
    default_mix: 1.0,
    create: |_| Box::new(Saturator { over: Oversampler::default(), tilt: [Svf::cut(Shape::AllPass, 900.0); 2], aimed: f32::NAN, dc: [0.0; 4], drive: Ramp::new(1.0), output: Ramp::new(1.0), mix: Ramp::default(), peak: 0.0 }),
    picture: |i| {
        let (gain, makeup) = (undb(i.p[1]), makeup(i.p));
        Picture::wave_curve(i.m[0], |x| (shape(i.p[0] as usize, x * gain, i.p[2]) - shape(i.p[0] as usize, 0.0, i.p[2])) * makeup)
    },
};

pub static CLIPPER: EffectKind = EffectKind {
    key: "clipper",
    name: "Clipper",
    group: "Dynamics",
    help: "Cuts off peaks",
    params: CLIP,
    mix: Mix::Own,
    default_mix: 1.0,
    create: |_| Box::new(Clipper { over: Oversampler::default(), drive: Ramp::new(1.0), mix: Ramp::default(), peak: 0.0 }),
    picture: |i| Picture::wave_curve(i.m[0], |x| clip(x * undb(i.p[0]), undb(i.p[1]), i.p[2])),
};

#[inline]
fn shape(curve: usize, x: f32, bias: f32) -> f32 {
    let x = x + bias * 0.6;
    match curve {
        0 => x.tanh(),
        // The lower half bends earlier
        1 => if x > 0.0 { 1.0 - (-x).exp() } else { (1.6 * x).tanh() / 1.6 },
        2 => x / (1.0 + x * x).sqrt(),
        3 => x.clamp(-1.0, 1.0),
        // Triangle fold
        4 => 1.0 - 2.0 * ((x * 0.25 + 0.25).rem_euclid(1.0) * 2.0 - 1.0).abs(),
        _ => (x * std::f32::consts::FRAC_PI_2).sin(),
    }
}

/// Gain after the curve. `auto` takes back about half of the drive.
fn makeup(p: &[f32]) -> f32 {
    undb(p[5] - if p[4] < 0.5 { 0.5 * p[1] } else { 0.0 })
}

struct Saturator {
    over: Oversampler,
    /// Tilt before, and its opposite after the curve
    tilt: [Svf; 2],
    aimed: f32,
    dc: [f32; 4],
    drive: Ramp,
    output: Ramp,
    mix: Ramp,
    peak: f32,
}

impl Effect for Saturator {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let (curve, bias, tone, n) = (p[0] as usize, p[2], p[3], audio.len());
        if self.aimed != tone {
            self.aimed = tone;
            self.tilt[0].set(Shape::HighShelf(2.0 * tone), 900.0, 0.5);
            self.tilt[1].set(Shape::HighShelf(-2.0 * tone), 900.0, 0.5);
        }
        self.drive.aim(undb(p[1] - tone), n);
        self.output.aim(makeup(p) * undb(tone), n);
        self.mix.aim(ctx.mix, n);
        self.peak *= 0.98;
        let rest = shape(curve, 0.0, bias);
        for s in audio {
            let (drive, output, mix) = (self.drive.next(), self.output.next(), self.mix.next());
            self.peak = self.peak.max(s.peak());
            let tilted = tone != 0.0;
            let input = if tilted { self.tilt[0].process(*s) } else { *s };
            // The dry signal takes the same way, so both stay in phase
            let mut wet = self.over.process(input, |x| map(x, |x| x * (1.0 - mix) / output.max(1e-6) + mix * (shape(curve, x * drive, bias) - rest)));
            wet = wet * output;
            if tilted {
                wet = self.tilt[1].process(wet);
            }
            // Uneven curves leave a constant offset (5 Hz high-pass)
            for (x, d) in [&mut wet.left, &mut wet.right].into_iter().zip(self.dc.chunks_exact_mut(2)) {
                let y = *x - d[0] + 0.999_35 * d[1];
                d[0] = *x;
                d[1] = y;
                *x = y;
            }
            *s = wet;
        }
    }

    fn reset(&mut self) {
        self.over.reset();
        self.tilt.iter_mut().for_each(Svf::reset);
        self.dc = [0.0; 4];
        self.peak = 0.0;
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.peak;
    }
}

/// Straight up to the knee, then bends towards the ceiling
#[inline]
fn clip(x: f32, ceiling: f32, knee: f32) -> f32 {
    let (a, start) = (x.abs(), ceiling * (1.0 - 0.8 * knee));
    if a <= start {
        return x;
    }
    let room = ceiling - start;
    let y = if room < 1e-5 { ceiling } else { start + room * ((a - start) / room).tanh() };
    y.copysign(x)
}

struct Clipper {
    over: Oversampler,
    drive: Ramp,
    mix: Ramp,
    peak: f32,
}

impl Effect for Clipper {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let (ceiling, knee) = (undb(p[1]), p[2]);
        self.drive.aim(undb(p[0]), audio.len());
        self.mix.aim(ctx.mix, audio.len());
        self.peak *= 0.98;
        for s in audio {
            let (drive, mix) = (self.drive.next(), self.mix.next());
            self.peak = self.peak.max(s.peak());
            *s = self.over.process(*s, |x| map(x, |x| x * (1.0 - mix) + mix * clip(x * drive, ceiling, knee)));
        }
    }

    fn reset(&mut self) {
        self.over.reset();
        self.peak = 0.0;
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.peak;
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn quiet_signals_pass_and_curves_are_centred() {
        for curve in 0..CURVES.len() {
            assert!(shape(curve, 0.0, 0.0).abs() < 1e-6, "{}", CURVES[curve]);
            let slope = shape(curve, 0.001, 0.0) / 0.001;
            assert!((0.9..1.7).contains(&slope), "{}: {slope}", CURVES[curve]);
        }
        let out = Rig::new("clipper", &[("ceiling", -6.0), ("knee", 0.0)]).run(sine(200.0, 1.0), 48_000);
        let peak = out[24_000..].iter().fold(0.0f32, |m, s| m.max(s.peak()));
        assert!((db(peak) + 6.0).abs() < 0.8, "{}", db(peak));
    }

    #[test]
    fn no_dry_signal_when_dry_wet_is_zero_wet() {
        for tone in [0.0, 8.0] {
            let mut rig = Rig::new("saturator", &[("drive", 30.0), ("tone", tone)]);
            rig.mix = 0.0;
            let out = rig.run(sine(1_000.0, 0.5), 48_000);
            assert!((rms(&out[24_000..]) + 9.03).abs() < 0.2, "{tone}: {}", rms(&out[24_000..]));
            assert!(level_at(&out[24_000..], 3_000.0) < -80.0);
        }
    }

    #[test]
    fn harmonics_do_not_fold_back() {
        // The 7th harmonic of 5 kHz would appear at 13 kHz, 7 dB below the 3rd.
        // What is left there is the 41st, which folds even at 192 kHz. A hard
        // clip at 24 dB is the worst case.
        let out = Rig::new("saturator", &[("curve", 3.0), ("drive", 24.0)]).run(sine(5_000.0, 0.5), 48_000);
        let (third, alias) = (level_at(&out[24_000..], 15_000.0), level_at(&out[24_000..], 13_000.0));
        assert!(third > -40.0 && alias < third - 35.0, "{third} and {alias}");
    }
}
