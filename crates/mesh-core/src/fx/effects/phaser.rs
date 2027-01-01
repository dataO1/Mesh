//! Phaser with up to 12 notches.
//!
//! Each section is a second-order allpass, so one section gives one notch
//! whose width can be set. The notches keep their distance while they move.

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("notches", "Notches", "", Linear, (1.0, 12.0), 6.0, "Number of notches"),
    Spec::number("center", "Center", "Hz", Log, (60.0, 10_000.0), 800.0, "Middle of the notches"),
    Spec::number("spacing", "Spacing", "oct", Linear, (0.0, 6.0), 3.0, "Distance from the lowest to the highest notch"),
    Spec::number("sharpness", "Sharpness", "", Log, (0.2, 10.0), 1.0, "High values give narrow, deep notches"),
    Spec::number("feedback", "Feedback", "", Linear, (-0.97, 0.97), 0.4, "Peaks between the notches. Negative moves them"),
    Spec::time("rate", "Rate", 4.0, "Length of one sweep"),
    Spec::number("depth", "Depth", "oct", Linear, (0.0, 4.0), 1.2, "How far the sweep goes"),
    Spec::choice("shape", "Shape", SHAPES, "Shape of the sweep"),
    Spec::number("stereo", "Stereo", "", Linear, (0.0, 1.0), 0.25, "Offset between the sides, 0.5 is opposite"),
];

pub static KIND: EffectKind = EffectKind {
    key: "phaser",
    name: "Phaser",
    group: "Modulation",
    help: "Moving notches. Mix 0.5 gives the deepest notches",
    params: PARAMS,
    mix: Mix::Own,
    default_mix: 0.5,
    create: |_| Box::new(Phaser::default()),
    picture,
};

const SECTIONS: usize = 12;
/// Filters are set this often
const STEP: usize = 8;

#[derive(Default)]
struct Phaser {
    filters: [[Svf1; SECTIONS]; 2],
    back: [f32; 2],
    phase: BeatPhase,
    lfo: [f32; 2],
    mix: Ramp,
}

fn notch_hz(center: f32, spacing: f32, count: f32, n: usize, sweep: f32) -> f32 {
    let place = if count > 1.0 { n as f32 / (count - 1.0) - 0.5 } else { 0.0 };
    (center * 2f32.powf(place * spacing + sweep)).clamp(20.0, 20_000.0)
}

impl Effect for Phaser {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[notches, center, spacing, sharpness, feedback, rate, depth, shape, stereo] = p else { return };
        let count = notches.round();
        let (phase, per_frame) = self.phase.advance(ctx, rate, audio.len());
        self.mix.aim(ctx.mix, audio.len());
        for (part, frames) in audio.chunks_mut(STEP).enumerate() {
            let at = phase + per_frame * (part * STEP) as f32;
            let mut coeffs = [[Coeffs::default(); SECTIONS]; 2];
            for side in 0..2 {
                // Steps of ramps and squares are rounded off
                let target = wave(shape as usize, at + side as f32 * stereo);
                self.lfo[side] += 0.06 * (target - self.lfo[side]);
                for (n, c) in coeffs[side].iter_mut().enumerate().take(count as usize) {
                    *c = Coeffs::new(Shape::AllPass, notch_hz(center, spacing, count, n, 0.5 * depth * self.lfo[side]), sharpness);
                }
            }
            for s in frames {
                let mix = self.mix.next();
                let mut dry = [s.left, s.right];
                for side in 0..2 {
                    let mut x = dry[side] + feedback * soft_limit(self.back[side]);
                    for n in 0..count as usize {
                        x = self.filters[side][n].process(&coeffs[side][n], x);
                    }
                    self.back[side] = x;
                    // Feedback raises the peaks, take that back in part
                    let level = 1.0 - 0.5 * feedback.abs();
                    dry[side] = dry[side] * (1.0 - mix) + x * mix * (1.0 - (1.0 - level) * 0.6);
                }
                *s = StereoSample::new(dry[0], dry[1]);
            }
        }
    }

    fn reset(&mut self) {
        self.filters = Default::default();
        self.back = [0.0; 2];
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.lfo[0];
        out[1] = self.lfo[1];
        out[2] = self.mix.now();
    }
}

fn picture(i: &PictureIn) -> Picture {
    let &[notches, center, spacing, sharpness, feedback, _, depth, _, stereo] = i.p else { unreachable!() };
    let count = notches.round();
    let mix = if i.m[2] > 0.0 { i.m[2] } else { 0.5 };
    let curve = |lfo: f32| {
        let filters: Vec<Coeffs> =
            (0..count as usize).map(|n| Coeffs::new(Shape::AllPass, notch_hz(center, spacing, count, n, 0.5 * depth * lfo), sharpness)).collect();
        crate::fx::picture::frequencies(240)
            .map(|hz| {
                let mut h = (1.0f32, 0.0f32);
                for f in &filters {
                    let t = f.transfer(hz);
                    h = (h.0 * t.0 - h.1 * t.1, h.0 * t.1 + h.1 * t.0);
                }
                // Loop with feedback: h / (1 - f·h)
                let d = (1.0 - feedback * h.0, -feedback * h.1);
                let n = (d.0 * d.0 + d.1 * d.1).max(1e-9);
                let w = ((h.0 * d.0 + h.1 * d.1) / n, (h.1 * d.0 - h.0 * d.1) / n);
                let g = mix * (1.0 - 0.3 * feedback.abs());
                let y = (1.0 - mix + g * w.0, g * w.1);
                (hz, db((y.0 * y.0 + y.1 * y.1).sqrt()))
            })
            .collect::<Vec<_>>()
    };
    Picture::Response { left: curve(i.m[0]), right: if stereo > 0.0 { curve(i.m[1]) } else { Vec::new() }, range_db: (-36.0, 18.0) }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn one_notch_where_it_is_set() {
        let still = [("notches", 1.0), ("center", 1_000.0), ("depth", 0.0), ("feedback", 0.0)];
        let level = |hz: f32| {
            let mut rig = Rig::new("phaser", &still);
            rig.mix = 0.5;
            rms(&rig.run(sine(hz, 0.5), 48_000)[24_000..]) + 9.03
        };
        assert!(level(1_000.0) < -35.0, "{}", level(1_000.0));
        assert!(level(50.0).abs() < 0.5 && level(15_000.0).abs() < 0.5);
    }

    #[test]
    fn strong_feedback_is_stable() {
        for f in [-0.97, 0.97] {
            let out = Rig::new("phaser", &[("feedback", f), ("rate", 0.25), ("depth", 4.0), ("notches", 12.0)]).run(sine(700.0, 0.9), 240_000);
            assert!(out.iter().all(|s| s.peak() < 4.0));
        }
    }
}
