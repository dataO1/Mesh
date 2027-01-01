//! Bit and sample rate reduction

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("bits", "Bits", "", Linear, (1.0, 16.0), 8.0, "Steps of the level. Fractions work too"),
    Spec::number("rate", "Rate", "Hz", Log, (200.0, 48_000.0), 12_000.0, "Sample rate. The aliasing is the effect"),
    Spec::number("jitter", "Jitter", "", Linear, (0.0, 1.0), 0.0, "Uneven sample times, noisier"),
    Spec::choice("smooth", "Smooth", &["off", "on"], "Filters the output at half the rate"),
    Spec::number("drive", "Drive", "dB", Linear, (0.0, 24.0), 0.0, "Level before the reduction"),
];

pub static KIND: EffectKind = EffectKind {
    key: "bitcrush",
    name: "Bitcrush",
    group: "Tone",
    help: "Old sampler, broken digital",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Crush { held: StereoSample::silence(), clock: 1.0, after: Svf::cut(Shape::LowPass, 20_000.0), noise: Noise::new(99), peak: 0.0 }),
    picture: |i| Picture::wave_curve(i.m[0], |x| quantise(x * undb(i.p[4]), i.p[0]) * undb(-i.p[4])),
};

struct Crush {
    held: StereoSample,
    clock: f32,
    after: Svf,
    noise: Noise,
    peak: f32,
}

#[inline]
fn quantise(x: f32, bits: f32) -> f32 {
    let steps = 2f32.powf(bits - 1.0);
    ((x * steps).round() / steps).clamp(-1.0, 1.0)
}

impl Effect for Crush {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[bits, rate, jitter, smooth, drive] = p else { return };
        let (gain, back) = (undb(drive), undb(-drive));
        if smooth > 0.5 {
            self.after.set(Shape::LowPass, 0.5 * rate, 0.707);
        }
        self.peak *= 0.98;
        for s in audio {
            self.peak = self.peak.max(s.peak());
            self.clock += rate / RATE;
            if self.clock >= 1.0 {
                self.clock = (self.clock - 1.0).min(1.0) - if jitter > 0.0 { jitter * self.noise.unit() } else { 0.0 };
                self.held = map(*s, |x| quantise(x * gain, bits) * back);
            }
            *s = if smooth > 0.5 { self.after.process(self.held) } else { self.held };
        }
    }

    fn reset(&mut self) {
        self.held = StereoSample::silence();
        self.after.reset();
        self.peak = 0.0;
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.peak;
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn holds_samples_and_rounds_levels() {
        let out = Rig::new("bitcrush", &[("bits", 2.0), ("rate", 4_800.0)]).run(sine(100.0, 0.9), 4_800);
        let changes = out.windows(2).filter(|w| w[0].left != w[1].left).count();
        assert!(changes < 120);
        assert!(out.iter().all(|s| [-1.0, -0.5, 0.0, 0.5, 1.0].contains(&s.left)));
    }
}
