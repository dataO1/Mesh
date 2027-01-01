//! Flanger and chorus: short delays that move

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("delay", "Delay", "ms", Log, (0.1, 40.0), 1.5, "Shortest delay. Below 5 ms it flanges, above 10 ms it is a chorus"),
    Spec::number("depth", "Depth", "ms", Linear, (0.0, 20.0), 3.0, "How far the delay moves"),
    Spec::time("rate", "Rate", 8.0, "Length of one sweep"),
    Spec::choice("shape", "Shape", SHAPES, "Shape of the sweep"),
    Spec::number("feedback", "Feedback", "", Linear, (-0.97, 0.97), 0.5, "Sharper comb. Negative hollows it out"),
    Spec::number("voices", "Voices", "", Linear, (1.0, 4.0), 1.0, "More voices for a chorus"),
    Spec::number("stereo", "Stereo", "", Linear, (0.0, 1.0), 0.25, "Offset between the sides, 0.5 is opposite"),
    Spec::number("low_cut", "Low cut", "Hz", Log, (20.0, 2_000.0), 120.0, "Lows below this are not flanged. 20 Hz is off"),
];

pub static KIND: EffectKind = EffectKind {
    key: "flanger",
    name: "Flanger / Chorus",
    group: "Modulation",
    help: "Moving comb filter, or thickening with several voices",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 0.5,
    create: |_| Box::new(Flanger { line: Delay::seconds(0.08), cut: CutPair::default(), phase: BeatPhase::default(), moved: [[0.0; 2]; 4] }),
    picture,
};

struct Flanger {
    line: Delay,
    cut: CutPair,
    phase: BeatPhase,
    /// Current delay of each voice and side in frames, 0 = not set
    moved: [[f32; 2]; 4],
}

impl Effect for Flanger {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[delay, depth, rate, shape, feedback, voices, stereo, low] = p else { return };
        let (n, voices) = (audio.len(), voices.round() as usize);
        let (phase, per_frame) = self.phase.advance(ctx, rate, n);
        self.cut.set(low, 20_000.0);
        let end = phase + per_frame * n as f32;
        let mut ramps = [[Ramp::default(); 2]; 4];
        for v in 0..voices {
            for side in 0..2 {
                let lfo = wave(shape as usize, end + v as f32 / voices as f32 + side as f32 * stereo);
                let target = (delay + depth * (0.5 + 0.5 * lfo)) * 0.001 * RATE;
                let now = &mut self.moved[v][side];
                if *now == 0.0 {
                    *now = target;
                }
                ramps[v][side] = Ramp::new(*now);
                // Rounds off the steps of ramps and squares
                *now += 0.25 * (target - *now);
                ramps[v][side].aim(*now, n);
            }
        }
        let level = 1.0 / (voices as f32).sqrt();
        for s in audio {
            let mut wet = StereoSample::silence();
            // The newest sample in the line is already one frame old
            for r in &mut ramps[..voices] {
                wet.left += self.line.read_smooth(r[0].next() - 1.0).left;
                wet.right += self.line.read_smooth(r[1].next() - 1.0).right;
            }
            wet = wet * level;
            let high = if low > 20.5 { self.cut.process(*s) } else { *s };
            self.line.push(high + map(wet, |x| soft_limit(x * level)) * feedback);
            *s = wet + *s + high * -1.0;
        }
    }

    fn reset(&mut self) {
        self.line.clear();
        self.cut.reset();
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.moved[0][0];
        out[1] = self.moved[0][1];
    }
}

fn picture(i: &PictureIn) -> Picture {
    let (delay, depth, feedback, stereo) = (i.p[0], i.p[1], i.p[4], i.p[6]);
    let curve = |frames: f32| {
        let frames = if frames > 0.0 { frames } else { (delay + 0.5 * depth) * 0.001 * RATE };
        crate::fx::picture::frequencies(400)
            .map(|hz| {
                let a = -std::f32::consts::TAU * hz * frames / RATE;
                let (re, im) = (a.cos(), a.sin());
                let d = (1.0 - feedback * re, -feedback * im);
                let m = (d.0 * d.0 + d.1 * d.1).max(1e-9);
                let w = ((re * d.0 + im * d.1) / m, (im * d.0 - re * d.1) / m);
                (hz, db((0.25 * ((1.0 + w.0).powi(2) + w.1 * w.1)).sqrt()))
            })
            .collect::<Vec<_>>()
    };
    Picture::Response { left: curve(i.m[0]), right: if stereo > 0.0 { curve(i.m[1]) } else { Vec::new() }, range_db: (-36.0, 18.0) }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn comb_notch_at_half_the_delay_rate() {
        // 1 ms: notch at 500 Hz when mixed half and half
        let mut rig = Rig::new("flanger", &[("delay", 1.0), ("depth", 0.0), ("feedback", 0.0), ("low_cut", 20.0)]);
        let tone = sine(500.0, 0.5);
        let wet = rig.run(&tone, 24_000);
        let sum: f32 = wet[12_000..].iter().enumerate().map(|(i, s)| (s.left + tone(12_000 + i)).powi(2)).sum();
        assert!((sum / 12_000.0).sqrt() < 0.01);
    }
}
