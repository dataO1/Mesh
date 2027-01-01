//! Equaliser: two cuts, two shelves, two bells

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const GAIN: (f32, f32) = (-24.0, 24.0);
const PARAMS: &[Spec] = &[
    Spec::number("low_cut", "Low cut", "Hz", Log, (20.0, 2_000.0), 20.0, "12 dB per octave. 20 Hz is off"),
    Spec::number("low_freq", "Low", "Hz", Log, (30.0, 800.0), 120.0, "Frequency of the low shelf"),
    Spec::number("low_gain", "Low gain", "dB", Linear, GAIN, 0.0, "Gain of the low shelf"),
    Spec::number("mid1_freq", "Mid 1", "Hz", Log, (60.0, 12_000.0), 400.0, "Frequency of the first bell"),
    Spec::number("mid1_gain", "Mid 1 gain", "dB", Linear, GAIN, 0.0, "Gain of the first bell"),
    Spec::number("mid1_q", "Mid 1 Q", "", Log, (0.3, 12.0), 1.0, "High values are narrow"),
    Spec::number("mid2_freq", "Mid 2", "Hz", Log, (60.0, 12_000.0), 2_500.0, "Frequency of the second bell"),
    Spec::number("mid2_gain", "Mid 2 gain", "dB", Linear, GAIN, 0.0, "Gain of the second bell"),
    Spec::number("mid2_q", "Mid 2 Q", "", Log, (0.3, 12.0), 1.0, "High values are narrow"),
    Spec::number("high_freq", "High", "Hz", Log, (1_000.0, 16_000.0), 7_000.0, "Frequency of the high shelf"),
    Spec::number("high_gain", "High gain", "dB", Linear, GAIN, 0.0, "Gain of the high shelf"),
    Spec::number("high_cut", "High cut", "Hz", Log, (500.0, 20_000.0), 20_000.0, "12 dB per octave. 20 kHz is off"),
];

pub static KIND: EffectKind = EffectKind {
    key: "eq",
    name: "EQ",
    group: "Tone",
    help: "Cuts, shelves and bells",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Eq { cut: CutPair::default(), bands: [Svf::cut(Shape::AllPass, 1_000.0); 4], aimed: [f32::NAN; 12] }),
    picture: |i| {
        let b = bands(i.p);
        let (low, high) = (Coeffs::new(Shape::HighPass, i.p[0], 0.707), Coeffs::new(Shape::LowPass, i.p[11], 0.707));
        Picture::response(240, (-24.0, 24.0), |hz| {
            let cuts = if i.p[0] > 20.5 { low.response(hz) } else { 0.0 } + if i.p[11] < 19_500.0 { high.response(hz) } else { 0.0 };
            cuts + b.iter().map(|c| c.response(hz)).sum::<f32>()
        })
    },
};

struct Eq {
    cut: CutPair,
    bands: [Svf; 4],
    aimed: [f32; 12],
}

fn bands(p: &[f32]) -> [Coeffs; 4] {
    [
        Coeffs::new(Shape::LowShelf(p[2]), p[1], 0.707),
        Coeffs::new(Shape::Bell(p[4]), p[3], p[5]),
        Coeffs::new(Shape::Bell(p[7]), p[6], p[8]),
        Coeffs::new(Shape::HighShelf(p[10]), p[9], 0.707),
    ]
}

impl Effect for Eq {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        if self.aimed[..] != *p {
            self.aimed.copy_from_slice(p);
            self.cut.set(p[0], p[11]);
            self.bands.iter_mut().zip(bands(p)).for_each(|(b, c)| b.c = c);
        }
        let active = [p[2], p[4], p[7], p[10]].map(|g| g != 0.0);
        for s in audio {
            *s = self.cut.process(*s);
            for (b, _) in self.bands.iter_mut().zip(active).filter(|(_, on)| *on) {
                *s = b.process(*s);
            }
        }
    }

    fn reset(&mut self) {
        self.cut.reset();
        self.bands.iter_mut().for_each(Svf::reset);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn gains_arrive_where_they_are_set() {
        let level = |hz: f32, set: &[(&str, f32)]| rms(&Rig::new("eq", set).run(sine(hz, 0.25), 48_000)[24_000..]) + 15.05;
        assert!(level(1_000.0, &[]).abs() < 0.05);
        assert!((level(400.0, &[("mid1_gain", 6.0)]) - 6.0).abs() < 0.1);
        assert!((level(30.0, &[("low_gain", -9.0), ("low_freq", 300.0)]) + 9.0).abs() < 0.3);
        assert!((level(15_000.0, &[("high_gain", 5.0), ("high_freq", 3_000.0)]) - 5.0).abs() < 0.3);
        assert!((level(100.0, &[("low_cut", 400.0)]) + 24.0).abs() < 0.5);
    }
}
