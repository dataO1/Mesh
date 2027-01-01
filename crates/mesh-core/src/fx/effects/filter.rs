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
];

pub static KIND: EffectKind = EffectKind {
    key: "filter",
    name: "Filter",
    group: "Tone",
    help: "Low-pass, high-pass, band-pass, notch",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Filter { stages: [Svf::cut(Shape::LowPass, 1_000.0); 2], aimed: None }),
    picture: |i| {
        let (a, b) = stages(i.p);
        Picture::response(200, (-48.0, 24.0), |hz| a.response(hz) + b.map_or(0.0, |b| b.response(hz)))
    },
};

struct Filter {
    stages: [Svf; 2],
    aimed: Option<[f32; 4]>,
}

/// Both stages. The resonance sits in the first, so 24 dB does not double it.
fn stages(p: &[f32]) -> (Coeffs, Option<Coeffs>) {
    let shape = [Shape::LowPass, Shape::HighPass, Shape::BandPass, Shape::Notch][(p[0] as usize).min(3)];
    let steep = p[3] < 0.5;
    // Butterworth at no resonance: 0.71 for 12 dB, 1.31 and 0.54 for 24 dB
    let q = (if steep { 1.31 } else { 0.71 }) * 20f32.powf(p[2]);
    (Coeffs::new(shape, p[1], q), steep.then(|| Coeffs::new(shape, p[1], 0.54)))
}

impl Effect for Filter {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let key = [p[0], p[1], p[2], p[3]];
        if self.aimed != Some(key) {
            self.aimed = Some(key);
            let (a, b) = stages(p);
            self.stages[0].c = a;
            if let Some(b) = b {
                self.stages[1].c = b;
            }
        }
        let steep = p[3] < 0.5;
        let gain = undb(p[4]);
        for s in audio {
            let mut x = *s;
            if p[4] > 0.0 {
                x = map(x, |x| (x * gain).tanh() / gain.sqrt());
            }
            x = self.stages[0].process(x);
            *s = if steep { self.stages[1].process(x) } else { x };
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
