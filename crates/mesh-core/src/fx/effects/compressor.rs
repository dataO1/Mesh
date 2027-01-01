//! Compressor: feed-forward, works on the level in dB with a soft knee
//! (Giannoulis, Massberg and Reiss 2012)

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("threshold", "Threshold", "dB", Linear, (-60.0, 0.0), -18.0, "Reduces what is louder than this"),
    Spec::number("ratio", "Ratio", ":1", Log, (1.0, 20.0), 4.0, "How strongly"),
    Spec::number("knee", "Knee", "dB", Linear, (0.0, 24.0), 6.0, "Soft start around the threshold"),
    Spec::number("attack", "Attack", "ms", Log, (0.1, 200.0), 10.0, "Short catches hits, long lets them through"),
    Spec::number("release", "Release", "ms", Log, (5.0, 2_000.0), 120.0, "Time to recover"),
    Spec::number("makeup", "Makeup", "dB", Linear, (0.0, 36.0), 0.0, "Level after the compressor"),
    Spec::number("key_cut", "Key low cut", "Hz", Log, (20.0, 1_000.0), 20.0, "Lows below this do not trigger it"),
];

pub static KIND: EffectKind = EffectKind {
    key: "compressor",
    name: "Compressor",
    group: "Dynamics",
    help: "Evens out the level",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Compressor { key: Svf::cut(Shape::HighPass, 20.0), key_hz: 20.0, reduction: 0.0, makeup: Ramp::new(1.0), input: 0.0 }),
    picture: |i| Picture::LevelCurve {
        curve: (-60..=0).map(|x| (x as f32, x as f32 - reduction(x as f32, i.p[0], i.p[1], i.p[2]) + i.p[5])).collect(),
        input_db: db(i.m[0]),
        reduction_db: i.m[1],
    },
};

/// Gain reduction in dB for a level
#[inline]
pub(super) fn reduction(level: f32, threshold: f32, ratio: f32, knee: f32) -> f32 {
    let over = level - threshold;
    let slope = 1.0 - 1.0 / ratio;
    if 2.0 * over.abs() < knee {
        slope * (over + 0.5 * knee).powi(2) / (2.0 * knee)
    } else {
        slope * over.max(0.0)
    }
}

struct Compressor {
    key: Svf,
    key_hz: f32,
    reduction: f32,
    makeup: Ramp,
    input: f32,
}

impl Effect for Compressor {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[threshold, ratio, knee, attack, release, makeup, key_cut] = p else { return };
        if self.key_hz != key_cut {
            self.key_hz = key_cut;
            self.key.set(Shape::HighPass, key_cut, 0.707);
        }
        let (a, r) = (time_coeff(attack), time_coeff(release));
        self.makeup.aim(undb(makeup), audio.len());
        self.input *= 0.97;
        for s in audio {
            let level = if key_cut > 20.5 { self.key.process(*s).peak() } else { s.peak() };
            self.input = self.input.max(level);
            let target = reduction(db(level), threshold, ratio, knee);
            let c = if target > self.reduction { a } else { r };
            self.reduction = target + c * (self.reduction - target);
            *s = *s * (undb(-self.reduction) * self.makeup.next());
        }
    }

    fn reset(&mut self) {
        self.reduction = 0.0;
        self.input = 0.0;
        self.key.reset();
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.input;
        out[1] = self.reduction;
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::reduction;

    #[test]
    fn steady_level_follows_the_curve() {
        assert_eq!(reduction(-30.0, -20.0, 4.0, 0.0), 0.0);
        assert_eq!(reduction(-10.0, -20.0, 4.0, 0.0), 7.5);
        let out = Rig::new("compressor", &[("threshold", -20.0), ("ratio", 4.0), ("knee", 0.0), ("attack", 1.0)]).run(|_| 0.5, 48_000);
        let expected = -6.02 - reduction(-6.02, -20.0, 4.0, 0.0);
        assert!((rms(&out[40_000..]) - expected).abs() < 0.1);
    }
}
