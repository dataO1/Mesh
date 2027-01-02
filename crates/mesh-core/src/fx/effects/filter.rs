//! Resonant filter

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::choice("mode", "Mode", &["lowpass", "highpass", "bandpass", "notch"], "What is let through"),
    Spec::number("cutoff", "Cutoff", "Hz", Log, (20.0, 20_000.0), 1_000.0, "Corner frequency"),
    Spec::number("resonance", "Resonance", "", Linear, (0.0, 1.0), 0.2, "Peak at the corner"),
    Spec::choice("slope", "Slope", &["24", "12"], "Steepness in dB per octave"),
    Spec::number("drive", "Drive", "dB", Linear, (0.0, 30.0), 0.0, "Saturation in front of the filter"),
    Spec::number("width", "Width", "oct", Linear, (0.5, 10.0), 2.0, "How much the bandpass lets through, in octaves around the cutoff. 10 is everything"),
];

pub static KIND: EffectKind = EffectKind {
    key: "filter",
    name: "Filter",
    group: "Tone",
    help: "Low-pass, high-pass, band-pass, notch",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Filter { stages: [Svf::cut(Shape::LowPass, 1_000.0); 4], count: 2, aimed: None }),
    picture: |i| {
        let (stages, count) = stages(i.p);
        Picture::response(200, (-48.0, 24.0), |hz| stages[..count].iter().map(|c| c.response(hz)).sum())
    },
};

struct Filter {
    stages: [Svf; 4],
    /// Stages in use
    count: usize,
    aimed: Option<[f32; 5]>,
}

/// Filters in a row and their number. The resonance sits in the first of each
/// corner, so 24 dB does not double it. The bandpass has two corners: between
/// them it is flat.
fn stages(p: &[f32]) -> ([Coeffs; 4], usize) {
    let steep = p[3] < 0.5;
    // Butterworth at no resonance: 0.71 for 12 dB, 1.31 and 0.54 for 24 dB
    let q = (if steep { 1.31 } else { 0.71 }) * 20f32.powf(p[2]);
    let pair = |shape, hz| [Coeffs::new(shape, hz, q), Coeffs::new(shape, hz, 0.54)];
    let side = 2f32.powf(0.5 * p[5]);
    let (a, b) = match p[0] as usize {
        0 => (pair(Shape::LowPass, p[1]), None),
        1 => (pair(Shape::HighPass, p[1]), None),
        2 => (pair(Shape::HighPass, p[1] / side), Some(pair(Shape::LowPass, p[1] * side))),
        _ => (pair(Shape::Notch, p[1]), None),
    };
    let rest = b.unwrap_or_default();
    match (steep, b.is_some()) {
        (true, two) => ([a[0], a[1], rest[0], rest[1]], if two { 4 } else { 2 }),
        (false, two) => ([a[0], rest[0], a[1], rest[1]], if two { 2 } else { 1 }),
    }
}

impl Effect for Filter {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let key = [p[0], p[1], p[2], p[3], p[5]];
        if self.aimed != Some(key) {
            self.aimed = Some(key);
            let (stages, count) = stages(p);
            self.stages.iter_mut().zip(stages).for_each(|(s, c)| s.c = c);
            self.count = count;
        }
        let gain = undb(p[4]);
        for s in audio {
            let mut x = *s;
            if p[4] > 0.0 {
                x = map(x, |x| (x * gain).tanh() / gain.sqrt());
            }
            *s = self.stages[..self.count].iter_mut().fold(x, |x, f| f.process(x));
        }
    }

    fn reset(&mut self) {
        self.stages.iter_mut().for_each(Svf::reset);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn bandpass_is_as_wide_as_it_says() {
        for slope in [0.0, 1.0] {
            let level = |hz: f32, width: f32| {
                let mut rig = Rig::new("filter", &[("mode", 2.0), ("cutoff", 1_000.0), ("resonance", 0.0), ("slope", slope), ("width", width)]);
                rms(&rig.run(sine(hz, 0.5), 24_000)[12_000..]) + 9.03
            };
            assert!(level(1_000.0, 3.0).abs() < 0.3, "{}", level(1_000.0, 3.0));
            for corner in [353.6, 2_828.4] {
                assert!((level(corner, 3.0) + 3.0).abs() < 0.4, "{corner} Hz: {}", level(corner, 3.0));
            }
            assert!(level(90.0, 3.0) < -20.0 && level(90.0, 10.0).abs() < 0.5);
        }
    }

    #[test]
    fn low_pass_and_high_pass() {
        let level = |mode: f32, hz: f32| {
            let mut rig = Rig::new("filter", &[("mode", mode), ("cutoff", 1_000.0), ("resonance", 0.0)]);
            rms(&rig.run(sine(hz, 0.5), 24_000)[12_000..]) + 9.03
        };
        assert!(level(0.0, 100.0).abs() < 0.2 && level(0.0, 4_000.0) < -45.0);
        assert!(level(1.0, 10_000.0).abs() < 0.2 && level(1.0, 250.0) < -45.0);
        assert!((level(0.0, 1_000.0) + 3.0).abs() < 0.3, "{}", level(0.0, 1_000.0));
    }
}
