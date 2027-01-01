//! Generators for build-ups: filtered noise and an endless rising tone.
//! They follow the input, so they stop with the music.

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const NOISE: &[Spec] = &[
    Spec::number("level", "Level", "dB", Linear, (-60.0, 0.0), -18.0, "Loudness of the noise. -60 dB is silent"),
    Spec::number("cutoff", "Cutoff", "Hz", Log, (100.0, 18_000.0), 1_000.0, "Middle of the noise. Map it to the knob to let it rise"),
    Spec::number("resonance", "Resonance", "", Linear, (0.0, 1.0), 0.3, "0 is airy, 1 whistles"),
    Spec::number("width", "Width", "", Linear, (0.0, 1.0), 1.0, "Stereo width"),
    Spec::time("pulse", "Pulse", 0.5, "Length of one pulse"),
    Spec::number("pulse_depth", "Pulse depth", "", Linear, (0.0, 1.0), 0.0, "How strongly the noise pulses"),
];
const TONE: &[Spec] = &[
    Spec::number("level", "Level", "dB", Linear, (-60.0, 0.0), -24.0, "Loudness of the tone. -60 dB is silent"),
    Spec::number("center", "Center", "Hz", Log, (100.0, 8_000.0), 900.0, "Where the tones are loudest"),
    Spec::number("range", "Range", "oct", Linear, (1.0, 6.0), 3.0, "How many octaves sound around the center"),
    Spec::time("rate", "Rate", 8.0, "Time to rise by one octave"),
    Spec::choice("direction", "Direction", &["up", "down"], "Rises or falls forever"),
    Spec::number("bright", "Bright", "", Linear, (0.0, 1.0), 0.2, "Adds harmonics"),
];

pub static KIND: EffectKind = EffectKind {
    key: "riser",
    name: "Noise Riser",
    group: "Generators",
    help: "Filtered noise for build-ups",
    params: NOISE,
    mix: Mix::Add,
    default_mix: 0.5,
    create: |_| Box::new(Riser { filters: [Svf::cut(Shape::BandPass, 1_000.0); 2], noise: Noise::new(0xA15E), level: Ramp::default(), follow: 0.0, phase: BeatPhase::default() }),
    picture: |i| {
        let c = Coeffs::new(Shape::BandPass, i.p[1], noise_q(i.p[2]));
        Picture::response(200, (-60.0, 6.0), |hz| i.p[0] + 2.0 * c.response(hz))
    },
};

pub static SHEPARD: EffectKind = EffectKind {
    key: "shepard",
    name: "Shepard Tone",
    group: "Generators",
    help: "A tone that rises or falls forever",
    params: TONE,
    mix: Mix::Add,
    default_mix: 0.5,
    create: |_| Box::new(Shepard { phases: [0.0; TONES], octave: BeatPhase::default(), level: Ramp::default(), follow: 0.0, gains: [0.0; TONES] }),
    picture: |i| {
        let &[level, center, range, ..] = i.p else { unreachable!() };
        let tones: Vec<_> = (0..TONES).map(|n| tone(n, i.m[0], center, range)).collect();
        Picture::response(400, (-60.0, 0.0), |hz| {
            let near = tones.iter().map(|(f, g)| (hz / f).log2().abs() * 40.0 - db(*g)).fold(f32::INFINITY, f32::min);
            (level - near).max(-60.0)
        })
    },
};

fn noise_q(resonance: f32) -> f32 {
    0.5 * 24f32.powf(resonance)
}

/// Level for the input: on while there is music, gone within about 0.1 s
fn follow(state: &mut f32, input: bool) -> f32 {
    *state += 0.01 * (if input { 1.0 } else { 0.0 } - *state);
    *state
}

fn loudness(level: f32) -> f32 {
    if level <= -59.9 { 0.0 } else { undb(level) }
}

struct Riser {
    filters: [Svf; 2],
    noise: Noise,
    level: Ramp,
    follow: f32,
    phase: BeatPhase,
}

impl Effect for Riser {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[level, cutoff, resonance, width, pulse, pulse_depth] = p else { return };
        let q = noise_q(resonance);
        self.filters.iter_mut().for_each(|f| f.set(Shape::BandPass, cutoff, q));
        let (phase, step) = self.phase.advance(ctx, pulse, audio.len());
        let at = phase + step * audio.len() as f32;
        let pulse = 1.0 - pulse_depth * (at - at.floor());
        // A narrow band holds less noise, make up for it
        self.level.aim(loudness(level) * 2.0 * q.sqrt() * follow(&mut self.follow, ctx.input) * pulse * (1_500.0 / cutoff).sqrt().clamp(0.4, 3.0), audio.len());
        for s in audio {
            let g = self.level.next();
            let mut x = StereoSample::new(self.noise.bipolar(), self.noise.bipolar());
            for f in &mut self.filters {
                x = f.process(x);
            }
            *s = widen(x, width) * g;
        }
    }

    fn reset(&mut self) {
        self.filters.iter_mut().for_each(Svf::reset);
        self.level = Ramp::default();
        self.follow = 0.0;
    }
}

const TONES: usize = 10;

struct Shepard {
    phases: [f32; TONES],
    octave: BeatPhase,
    level: Ramp,
    follow: f32,
    gains: [f32; TONES],
}

/// Frequency and level of one of the octaves
fn tone(n: usize, octave: f32, center: f32, range: f32) -> (f32, f32) {
    let place = n as f32 + octave - 0.5 * TONES as f32;
    let hz = center * 2f32.powf(place);
    let w = (place / range).abs();
    (hz, if w < 1.0 && hz < 18_000.0 { 0.5 + 0.5 * (std::f32::consts::PI * w).cos() } else { 0.0 })
}

impl Effect for Shepard {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[level, center, range, rate, direction, bright] = p else { return };
        let (up, step) = self.octave.advance(ctx, rate, audio.len());
        let down = direction > 0.5;
        let octave = |x: f32| if down { 1.0 - x.rem_euclid(1.0) } else { x.rem_euclid(1.0) };
        let (from, to) = (octave(up), octave(up + step * audio.len() as f32));
        // When an octave is complete, every tone takes the place of its neighbour
        if to < from && !down {
            self.phases.rotate_right(1);
            self.gains.rotate_right(1);
        } else if to > from && down {
            self.phases.rotate_left(1);
            self.gains.rotate_left(1);
        }
        self.level.aim(loudness(level) * 0.6 * follow(&mut self.follow, ctx.input), audio.len());
        audio.fill(StereoSample::silence());
        for n in 0..TONES {
            let (hz, target) = tone(n, to, center, range);
            let mut gain = Ramp::new(self.gains[n]);
            gain.aim(target, audio.len());
            self.gains[n] = target;
            if target == 0.0 && gain.now() == 0.0 {
                continue;
            }
            for s in audio.iter_mut() {
                self.phases[n] = (self.phases[n] + hz / RATE).fract();
                let x = wave(0, self.phases[n]);
                let x = x + bright * (x * x * x - 0.75 * x);
                *s += StereoSample::mono(x * gain.next());
            }
        }
        for s in audio {
            *s = *s * self.level.next();
        }
    }

    fn reset(&mut self) {
        self.level = Ramp::default();
        self.follow = 0.0;
        self.gains = [0.0; TONES];
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.octave.now();
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn noise_sits_at_its_cutoff() {
        let out = Rig::new("riser", &[("cutoff", 2_000.0), ("resonance", 0.8)]).run(|_| 0.1, 96_000);
        let band = |hz: f32| (0..20).map(|i| level_at(&out[24_000..], hz * (1.0 + 0.002 * i as f32))).sum::<f32>() / 20.0;
        assert!(band(2_000.0) > band(500.0) + 25.0);
    }

    #[test]
    fn the_endless_tone_has_no_jumps() {
        for direction in [0.0, 1.0] {
            let out = Rig::new("shepard", &[("rate", 1.0), ("level", 0.0), ("direction", direction)]).run(|_| 0.1, 120_000);
            let bend = out.windows(3).fold(0.0f32, |m, w| m.max((w[2].left - 2.0 * w[1].left + w[0].left).abs()));
            assert!(bend < 0.5 && rms(&out[24_000..]) > -20.0, "{direction}: {bend}");
        }
    }
}
