//! Transient shaper: compares a fast and a slow level follower, so it works
//! the same at every input level

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("attack", "Attack", "dB", Linear, (-24.0, 24.0), 0.0, "Level of the start of each hit"),
    Spec::number("sustain", "Sustain", "dB", Linear, (-24.0, 24.0), 0.0, "Level of what rings after it"),
    Spec::number("speed", "Speed", "", Log, (0.25, 4.0), 1.0, "Higher values react to shorter hits"),
    Spec::number("output", "Output", "dB", Linear, (-24.0, 24.0), 0.0, "Level of everything"),
];

pub static KIND: EffectKind = EffectKind {
    key: "transient",
    name: "Transient Shaper",
    group: "Dynamics",
    help: "More or less punch and tail",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Transient::default()),
    picture: |i| {
        // The effect on an ideal hit: 2 ms rise, then decay
        let (a, s) = (i.p[0], i.p[1]);
        let curve = (0..=120)
            .map(|n| n as f32 * 0.0025)
            .map(|t| {
                let hit = if t < 0.005 { -3.0 } else { -3.0 - 100.0 * (t - 0.005) };
                let blend = (t / 0.04).min(1.0);
                (t, (hit + a * (1.0 - blend) + s * blend).clamp(-60.0, 24.0))
            })
            .collect();
        Picture::Decay { curve, seconds: 0.3 }
    },
};

/// Difference of the followers in dB that applies the whole gain
const FULL: f32 = 12.0;

#[derive(Default)]
struct Transient {
    followers: [Follower; 4],
    gain: f32,
}

impl Effect for Transient {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[attack, sustain, speed, output] = p else { return };
        let t = |ms: f32| time_coeff(ms / speed);
        let (fast_attack, slow_attack, fast_release, slow_release, smooth) = (t(0.5), t(20.0), t(40.0), t(300.0), time_coeff(1.0));
        for s in audio {
            let x = s.peak();
            let [a, b, c, d] = &mut self.followers;
            let fast = a.follow(x, fast_attack, fast_release);
            let slow = b.follow(x, slow_attack, fast_release);
            let short = c.follow(x, fast_attack, fast_release);
            let long = d.follow(x, fast_attack, slow_release);
            let ratio = |a: f32, b: f32| (db(a) - db(b)).clamp(0.0, FULL) / FULL;
            let target = attack * ratio(fast, slow) + sustain * ratio(long, short) + output;
            self.gain = target + smooth * (self.gain - target);
            *s = *s * undb(self.gain);
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.gain;
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn more_punch_and_less_tail() {
        let hits = |i: usize| {
            let t = (i % 12_000) as f32;
            0.3 * (-t / 2_000.0).exp() * (t * 0.08).sin()
        };
        let measure = |a: f32, s: f32| {
            let out = Rig::new("transient", &[("attack", a), ("sustain", s)]).run(hits, 48_000);
            (rms(&out[36_000..36_300]), rms(&out[40_000..46_000]))
        };
        let (hit, tail) = measure(0.0, 0.0);
        assert!(measure(12.0, 0.0).0 > hit + 4.0 && measure(0.0, -12.0).1 < tail - 4.0);
    }
}
