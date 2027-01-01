//! Gain, width, panning and mono lows

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("gain", "Gain", "dB", Linear, (-60.0, 24.0), 0.0, "Level. -60 dB is silent"),
    Spec::number("width", "Width", "", Linear, (0.0, 2.0), 1.0, "0 is mono, 1 unchanged, 2 very wide"),
    Spec::number("pan", "Pan", "", Linear, (-1.0, 1.0), 0.0, "Left to right"),
    Spec::number("mono_below", "Mono below", "Hz", Log, (20.0, 500.0), 20.0, "Lows below this are mono. 20 Hz is off"),
];

pub static KIND: EffectKind = EffectKind {
    key: "utility",
    name: "Utility",
    group: "Dynamics",
    help: "Gain, width, pan",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Utility { sides: Svf::cut(Shape::HighPass, 20.0), hz: 20.0, gains: [Ramp::new(1.0); 2], width: Ramp::new(1.0) }),
    picture: |i| Picture::Field { width: i.p[1], pan: i.p[2], mono_below: i.p[3] },
};

struct Utility {
    sides: Svf,
    hz: f32,
    gains: [Ramp; 2],
    width: Ramp,
}

impl Effect for Utility {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[gain, width, pan, mono] = p else { return };
        if self.hz != mono {
            self.hz = mono;
            self.sides.set(Shape::HighPass, mono, 0.707);
        }
        let n = audio.len();
        let level = if gain <= -59.9 { 0.0 } else { undb(gain) };
        self.gains[0].aim(level * (1.0 - pan).min(1.0), n);
        self.gains[1].aim(level * (1.0 + pan).min(1.0), n);
        self.width.aim(width, n);
        for s in audio {
            let mid = 0.5 * (s.left + s.right);
            let mut side = 0.5 * (s.left - s.right) * self.width.next();
            if mono > 20.5 {
                side = self.sides.process(StereoSample::mono(side)).left;
            }
            *s = StereoSample::new((mid + side) * self.gains[0].next(), (mid - side) * self.gains[1].next());
        }
    }

    fn reset(&mut self) {
        self.sides.reset();
    }
}
