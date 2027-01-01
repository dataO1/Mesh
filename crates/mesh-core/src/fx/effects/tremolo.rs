//! Tremolo and auto-pan

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::time("rate", "Rate", 0.5, "Length of one cycle"),
    Spec::number("depth", "Depth", "", Linear, (0.0, 1.0), 0.8, "How far the level drops"),
    Spec::choice("shape", "Shape", SHAPES, "Shape of the level"),
    Spec::number("stereo", "Stereo", "", Linear, (0.0, 1.0), 0.0, "Offset between the sides. 0 is tremolo, 0.5 is auto-pan"),
    Spec::number("phase", "Phase", "", Linear, (0.0, 1.0), 0.25, "Where the cycle starts on the beat"),
    Spec::number("smooth", "Smooth", "ms", Linear, (0.5, 50.0), 3.0, "Rounds off hard edges"),
];

pub static KIND: EffectKind = EffectKind {
    key: "tremolo",
    name: "Tremolo / Pan",
    group: "Modulation",
    help: "Level or position moves with the beat",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Tremolo { phase: BeatPhase::default(), gains: [1.0; 2] }),
    picture: |i| {
        let &[_, depth, shape, stereo, phase, _] = i.p else { unreachable!() };
        let side = |offset: f32| (0..=96).map(|n| level(shape, n as f32 / 96.0 + phase + offset, depth)).collect();
        Picture::Cycle { left: side(0.0), right: if stereo > 0.0 { side(stereo) } else { Vec::new() }, now: i.m[0] }
    },
};

struct Tremolo {
    phase: BeatPhase,
    gains: [f32; 2],
}

fn level(shape: f32, phase: f32, depth: f32) -> f32 {
    1.0 - depth * (0.5 - 0.5 * wave(shape as usize, phase))
}

impl Effect for Tremolo {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[rate, depth, shape, stereo, offset, smooth] = p else { return };
        let (start, per_frame) = self.phase.advance(ctx, rate, audio.len());
        let c = time_coeff(smooth);
        for (i, s) in audio.iter_mut().enumerate() {
            let at = start + per_frame * i as f32 + offset;
            for (side, g) in self.gains.iter_mut().enumerate() {
                let target = level(shape, at + side as f32 * stereo, depth);
                *g = target + c * (*g - target);
            }
            *s = StereoSample::new(s.left * self.gains[0], s.right * self.gains[1]);
        }
    }

    fn reset(&mut self) {
        self.gains = [1.0; 2];
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.phase.now();
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn square_switches_on_the_beat() {
        // Two cycles per beat: 6000 frames on, 6000 off
        let out = Rig::new("tremolo", &[("depth", 1.0), ("shape", 4.0), ("phase", 0.0), ("smooth", 0.5)]).run(|_| 0.5, 24_000);
        assert!(out[3_000].left > 0.49 && out[9_000].left < 0.01 && out[15_000].left > 0.49);
    }
}
