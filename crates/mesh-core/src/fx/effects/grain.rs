//! Grain shifter: pitch up or down in short grains, and hold the sound still.
//!
//! Every grid step remembers where it began. `hold` slows the read position
//! down from there: at 0 it follows the input, at 1 it stays on the start of
//! the step and the hit hangs in the air until the next step.

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};
use crate::fx::picture::GrainView;

const PARAMS: &[Spec] = &[
    Spec::number("pitch", "Pitch", "st", Linear, (-24.0, 24.0), 0.0, "Pitch of the grains in semitones"),
    Spec::number("hold", "Hold", "", Linear, (0.0, 1.0), 0.0, "0 follows the input, 1 stands still on the start of the grid step"),
    Spec::time("grid", "Grid", 1.0, "How often a new hit is caught"),
    Spec::number("size", "Size", "ms", Log, (10.0, 500.0), 80.0, "Length of a grain. Short keeps drums tight, long is smoother"),
    Spec::number("overlap", "Overlap", "", Linear, (2.0, 8.0), 4.0, "Grains at the same time"),
    Spec::number("jitter", "Jitter", "", Linear, (0.0, 1.0), 0.05, "Random start of each grain, against buzzing"),
    Spec::number("spread", "Spread", "", Linear, (0.0, 1.0), 0.2, "Grains alternate between the sides"),
    Spec::number("detune", "Detune", "st", Linear, (0.0, 1.0), 0.0, "Random pitch of each grain"),
    Spec::number("reverse", "Reverse", "", Linear, (0.0, 1.0), 0.0, "Share of grains that play backwards"),
    Spec::choice("freeze", "Freeze", &["off", "on"], "Keeps the last hit and ignores the grid"),
];

pub static KIND: EffectKind = EffectKind {
    key: "grain",
    name: "Grain Shifter",
    group: "Time",
    help: "Pitch in grains, suspends and freezes hits",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Grains::new()),
    picture,
};

const VOICES: usize = 16;
const MEMORY: f32 = 20.0;
/// Attack of the grain that starts a grid step, so that hits keep their edge
const EDGE: f32 = 0.001 * RATE;

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    /// Distance to the write position in frames
    behind: f32,
    /// Playback speed, negative is backwards
    speed: f32,
    age: f32,
    length: f32,
    /// Starts at once instead of fading in
    sharp: bool,
    /// Frames until a grain that has to go is silent
    leaving: f32,
    gains: [f32; 2],
}

impl Grain {
    fn window(&self) -> f32 {
        let x = self.age / self.length;
        let hann = 0.5 - 0.5 * (x * std::f32::consts::TAU).cos();
        let body = if self.sharp && x < 0.5 { (self.age / EDGE).min(1.0) } else { hann };
        if self.leaving > 0.0 { body * self.leaving / (4.0 * EDGE) } else { body }
    }
}

struct Grains {
    line: Delay,
    grains: [Grain; VOICES],
    until_next: f32,
    step: i64,
    /// Frames since the grid step began
    since: f32,
    /// How far the read position is behind, before the grain's own distance
    origin: f32,
    flip: bool,
    noise: Noise,
}

impl Grains {
    fn new() -> Self {
        Self { line: Delay::seconds(MEMORY), grains: [Grain::default(); VOICES], until_next: 0.0, step: i64::MIN, since: 0.0, origin: 0.0, flip: false, noise: Noise::new(0x5EED) }
    }
}

impl Effect for Grains {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[pitch, hold, grid, size, overlap, jitter, spread, detune, reverse, freeze] = p else { return };
        let length = size * 0.001 * RATE;
        let gain = 2.0 / overlap;
        for (i, s) in audio.iter_mut().enumerate() {
            self.line.push(*s);
            self.since += 1.0;
            for g in self.grains.iter_mut().filter(|g| g.on) {
                g.behind += 1.0 - g.speed;
            }

            let step = ((ctx.beat + ctx.beats_per_frame * i as f64) / grid as f64 + 1e-6).floor() as i64;
            let mut sharp = false;
            if step != self.step && freeze < 0.5 {
                self.step = step;
                self.since = 0.0;
                if hold > 0.0 {
                    self.until_next = 0.0;
                    sharp = true;
                    for g in self.grains.iter_mut().filter(|g| g.on && g.leaving <= 0.0) {
                        g.leaving = 4.0 * EDGE;
                    }
                }
            }
            self.origin = (self.since * if freeze > 0.5 { 1.0 } else { hold }).min(MEMORY * RATE - 2.0 * length);

            self.until_next -= 1.0;
            if self.until_next <= 0.0 {
                self.until_next += length / overlap;
                let backwards = self.noise.unit() < reverse;
                let speed = 2f32.powf((pitch + detune * self.noise.bipolar()) / 12.0);
                // A faster grain must start early enough not to overtake the input
                let reach = if backwards { 2.0 } else { (speed - 1.0).max(0.0) * length + 2.0 };
                let random = if sharp { 0.0 } else { jitter * length * self.noise.unit() };
                self.flip = !self.flip;
                let side = if self.flip { spread } else { -spread };
                if let Some(g) = self.grains.iter_mut().find(|g| !g.on) {
                    *g = Grain {
                        on: true,
                        behind: self.origin.max(reach) + random,
                        speed: if backwards { -speed } else { speed },
                        age: 0.0,
                        length,
                        sharp,
                        leaving: 0.0,
                        gains: [gain * (1.0 - side).min(1.0), gain * (1.0 + side).min(1.0)],
                    };
                }
            }

            let mut out = StereoSample::silence();
            for g in self.grains.iter_mut().filter(|g| g.on) {
                let w = g.window();
                // A sharp grain stands alone at first
                let w = if g.sharp && g.age < 0.5 * g.length { w * (0.5 * overlap).max(1.0) * (1.0 - g.age / g.length) } else { w };
                let x = self.line.read_smooth(g.behind) * w;
                out.left += x.left * g.gains[0];
                out.right += x.right * g.gains[1];
                g.age += 1.0;
                if g.leaving > 0.0 {
                    g.leaving -= 1.0;
                    g.on = g.leaving > 0.0;
                }
                g.on &= g.age < g.length;
            }
            *s = out;
        }
    }

    fn reset(&mut self) {
        self.line.clear();
        self.grains = [Grain::default(); VOICES];
        self.since = 0.0;
        self.step = i64::MIN;
    }

    /// Origin, then position, length and level of up to 7 grains, in seconds
    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = self.origin / RATE;
        for (slot, g) in out[1..22].chunks_exact_mut(3).zip(self.grains.iter().filter(|g| g.on)) {
            slot.copy_from_slice(&[g.behind / RATE, g.length / RATE, g.window().min(1.0)]);
        }
    }
}

fn picture(i: &PictureIn) -> Picture {
    let seconds = (i.p[2] * 60.0 / i.bpm + i.p[3] * 0.002).clamp(0.2, MEMORY);
    let grains = i.m[1..22]
        .chunks_exact(3)
        .filter(|g| g[1] > 0.0)
        .map(|g| GrainView { at: g[0] / seconds, length: g[1] / seconds, level: g[2], pitch: i.p[0] })
        .collect();
    Picture::Grains { grains, origin: i.m[0] / seconds, seconds }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    #[test]
    fn an_octave_up_and_down() {
        for (pitch, hz) in [(12.0, 880.0), (-12.0, 220.0)] {
            let out = Rig::new("grain", &[("pitch", pitch), ("spread", 0.0)]).run(sine(440.0, 0.5), 96_000);
            let tail = &out[48_000..];
            let shifted: f32 = (-12..=12).map(|d| level_at(tail, hz + d as f32)).fold(-120.0, f32::max);
            let old: f32 = (-3..=3).map(|d| level_at(tail, 440.0 + d as f32)).fold(-120.0, f32::max);
            assert!(shifted > old + 15.0, "{pitch}: {shifted} dB at {hz} Hz, {old} dB at 440 Hz");
        }
    }

    /// A 20 ms hit on the beat is gone after 20 ms, unless it is held
    #[test]
    fn hold_suspends_a_hit_until_the_next_step() {
        let hit = |i: usize| if i < 960 { sine(400.0, 0.5)(i) } else { 0.0 };
        let level = |hold: f32| {
            let out = Rig::new("grain", &[("hold", hold), ("grid", 1.0), ("size", 40.0), ("jitter", 0.0)]).run(hit, 48_000);
            (rms(&out[12_000..20_000]), rms(&out[28_000..46_000]))
        };
        let (free, _) = level(0.0);
        let (held, next) = level(1.0);
        assert!(free < -80.0, "{free}");
        assert!(held > -30.0, "{held}");
        assert!(next < -60.0, "the next step is silent: {next}");
    }
}
