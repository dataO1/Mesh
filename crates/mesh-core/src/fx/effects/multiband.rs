//! Three-band compressor that pushes loud parts down and lifts quiet ones

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};
use crate::fx::picture::BandMeter;

const GAIN: (f32, f32) = (-24.0, 24.0);
const PARAMS: &[Spec] = &[
    Spec::number("depth", "Depth", "", Linear, (0.0, 1.0), 0.6, "0 changes nothing, 1 is the full squeeze"),
    Spec::number("time", "Time", "", Log, (0.1, 10.0), 1.0, "Stretches all attack and release times"),
    Spec::number("down", "Down", "", Linear, (0.0, 1.0), 1.0, "How much loud parts are pushed down"),
    Spec::number("up", "Up", "", Linear, (0.0, 1.0), 0.7, "How much quiet parts are lifted"),
    Spec::number("low_split", "Low split", "Hz", Log, (40.0, 500.0), 110.0, "Between low and mid"),
    Spec::number("high_split", "High split", "Hz", Log, (800.0, 10_000.0), 2_500.0, "Between mid and high"),
    Spec::number("low_gain", "Low", "dB", Linear, GAIN, 0.0, "Level of the low band"),
    Spec::number("mid_gain", "Mid", "dB", Linear, GAIN, 0.0, "Level of the mid band"),
    Spec::number("high_gain", "High", "dB", Linear, GAIN, 0.0, "Level of the high band"),
    Spec::number("output", "Output", "dB", Linear, GAIN, 0.0, "Level of everything"),
];

pub static KIND: EffectKind = EffectKind {
    key: "multiband",
    name: "Multiband Squeeze",
    group: "Dynamics",
    help: "Up and down compression in three bands (OTT style)",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Multiband { split: Crossover::new(&[110.0, 2_500.0]), bands: [Band::default(); 3] }),
    picture: |i| {
        let edges = [20.0, i.p[4], i.p[5], 20_000.0];
        Picture::Bands((0..3).map(|b| BandMeter { low_hz: edges[b], high_hz: edges[b + 1], level_db: db(i.m[2 * b]), gain_db: i.m[2 * b + 1] }).collect())
    },
};

/// Down threshold, up threshold (dB), attack, release (ms) per band
const SETUP: [[f32; 4]; 3] = [[-24.0, -36.0, 30.0, 200.0], [-26.0, -38.0, 15.0, 140.0], [-30.0, -42.0, 8.0, 100.0]];
/// Below this level nothing is lifted, so noise and fades stay quiet
const GATE: f32 = -66.0;
const MAX_LIFT: f32 = 18.0;

#[derive(Clone, Copy, Default)]
struct Band {
    level: Follower,
    change: f32,
}

struct Multiband {
    split: Crossover,
    bands: [Band; 3],
}

/// Gain change in dB for a band level
fn change(level: f32, setup: &[f32; 4], down: f32, up: f32) -> f32 {
    let [high, low, ..] = *setup;
    let pushed = 0.85 * (level - high).max(0.0) * down;
    // Fades in over 12 dB above the gate
    let open = ((level - GATE) / 12.0).clamp(0.0, 1.0);
    let lifted = (0.75 * (low - level).max(0.0) * up).min(MAX_LIFT) * open;
    lifted - pushed
}

impl Effect for Multiband {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[depth, time, down, up, low, high, g1, g2, g3, output] = p else { return };
        self.split.set(0, low);
        self.split.set(1, high.max(low * 1.5));
        let times = SETUP.map(|s| (time_coeff(s[2] * time), time_coeff(s[3] * time)));
        let smooth = time_coeff(1.5);
        let gains = [g1, g2, g3];
        let mut parts = [StereoSample::silence(); 3];
        for s in audio {
            self.split.process(*s, &mut parts);
            let mut sum = StereoSample::silence();
            for (b, band) in self.bands.iter_mut().enumerate() {
                let level = band.level.follow(parts[b].peak(), times[b].0, times[b].1);
                let target = depth * change(db(level), &SETUP[b], down, up) + gains[b];
                band.change = target + smooth * (band.change - target);
                sum += parts[b] * undb(band.change + output);
            }
            *s = sum;
        }
    }

    fn reset(&mut self) {
        self.split.reset();
        self.bands = [Band::default(); 3];
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        for (m, b) in out.chunks_exact_mut(2).zip(&self.bands) {
            m.copy_from_slice(&[b.level.0, b.change]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn flat_without_depth_and_evens_out_with_it() {
        for hz in [50.0, 110.0, 600.0, 2_500.0, 9_000.0] {
            let gain = |amp: f32, depth: f32| {
                let out = Rig::new("multiband", &[("depth", depth)]).run(sine(hz, amp), 48_000);
                rms(&out[24_000..]) - rms(&Rig::new("utility", &[]).run(sine(hz, amp), 48_000)[24_000..])
            };
            assert!(gain(0.3, 0.0).abs() < 0.1, "{hz} Hz");
            assert!(gain(0.9, 1.0) < -6.0 && gain(0.004, 1.0) > 2.0, "{hz} Hz: {} and {}", gain(0.9, 1.0), gain(0.004, 1.0));
            assert!(gain(0.0003, 1.0) < 1.0, "noise floor stays down");
        }
    }
}
