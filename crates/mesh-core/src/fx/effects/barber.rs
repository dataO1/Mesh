//! Barber-pole: a frequency shifter inside a feedback delay.
//!
//! Small shifts make a flanger that rises or falls forever. Large shifts with
//! feedback climb step by step until the sound leaves the top.

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("shift", "Shift", "Hz", Signed, (-1_000.0, 1_000.0), 0.5, "How far all frequencies move. Below 5 Hz: endless rise or fall"),
    Spec::number("delay", "Delay", "ms", Log, (0.3, 300.0), 3.0, "Short: dense comb. Long: each repeat climbs"),
    Spec::number("feedback", "Feedback", "", Linear, (0.0, 0.97), 0.6, "Number of repeats that climb"),
    Spec::choice("sides", "Sides", &["same", "opposite"], "opposite: one side rises, the other falls"),
    Spec::number("low_cut", "Low cut", "Hz", Log, (20.0, 2_000.0), 150.0, "Lows below this stay as they are"),
    Spec::number("high_cut", "High cut", "Hz", Log, (500.0, 20_000.0), 16_000.0, "Repeats lose highs above this"),
];

pub static KIND: EffectKind = EffectKind {
    key: "barberpole",
    name: "Barber Pole",
    group: "Modulation",
    help: "Endless rise or fall, frequency shifter",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 0.5,
    create: |_| Box::new(Barber { line: Delay::seconds(0.35), hilbert: [Hilbert::default(); 2], cut: CutPair::default(), phase: 0.0, length: 0.0 }),
    picture,
};

struct Barber {
    line: Delay,
    hilbert: [Hilbert; 2],
    cut: CutPair,
    phase: f32,
    length: f32,
}

impl Effect for Barber {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[shift, delay, feedback, sides, low, high] = p else { return };
        let target = delay * 0.001 * RATE;
        if self.length == 0.0 {
            self.length = target;
        }
        let glide = ((target - self.length) / (0.05 * RATE)).clamp(-0.5, 0.5);
        self.cut.set(low, high);
        let other = if sides > 0.5 { -1.0 } else { 1.0 };
        for s in audio {
            self.length += glide;
            let input = self.cut.process(*s);
            let back = self.line.read_smooth(self.length);
            let x = input + map(back, soft_limit) * feedback;
            self.phase = (self.phase + shift / RATE).rem_euclid(1.0);
            let (sin, cos) = (self.phase * std::f32::consts::TAU).sin_cos();
            let (lr, li) = self.hilbert[0].process(x.left);
            let (rr, ri) = self.hilbert[1].process(x.right);
            let wet = StereoSample::new(lr * cos + li * sin, rr * cos + other * ri * sin);
            self.line.push(wet);
            // What the low cut took away passes by
            *s = wet + *s + input * -1.0;
        }
    }

    fn reset(&mut self) {
        self.line.clear();
        self.hilbert = [Hilbert::default(); 2];
        self.cut.reset();
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.phase;
    }
}

fn picture(i: &PictureIn) -> Picture {
    let (delay, feedback, opposite, now) = (i.p[1] * 0.001, i.p[2] * 0.95, i.p[3] > 0.5, i.m[0]);
    // The comb moves by one tooth per turn of the shifter
    let curve = |turn: f32| {
        crate::fx::picture::frequencies(400)
            .map(|hz| {
                let a = std::f32::consts::TAU * (turn - hz * delay);
                let (re, im) = (a.cos(), a.sin());
                let m = ((1.0 - feedback * re).powi(2) + (feedback * im).powi(2)).max(1e-9);
                let w = ((re - feedback) / m, im / m);
                (hz, db(0.5 * ((1.0 + w.0).powi(2) + w.1 * w.1).sqrt()))
            })
            .collect::<Vec<_>>()
    };
    Picture::Response { left: curve(now), right: if opposite { curve(-now) } else { Vec::new() }, range_db: (-30.0, 24.0) }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn shifts_up_and_down_without_the_mirror_image() {
        for shift in [100.0, -100.0] {
            let set = [("shift", shift), ("feedback", 0.0), ("low_cut", 20.0), ("high_cut", 20_000.0)];
            let out = Rig::new("barberpole", &set).run(sine(1_000.0, 0.5), 48_000);
            let (up, down) = (level_at(&out[12_000..36_000], 1_100.0), level_at(&out[12_000..36_000], 900.0));
            let (wanted, mirror) = if shift > 0.0 { (up, down) } else { (down, up) };
            assert!(wanted > -7.0 && mirror < wanted - 40.0, "{shift} Hz: {wanted} and {mirror} dB");
        }
    }
}
