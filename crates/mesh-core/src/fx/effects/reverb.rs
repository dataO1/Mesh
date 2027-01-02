//! Algorithmic reverb: room, hall, plate and slap.
//!
//! Pre-delay, cuts, allpass diffusion, then 16 delay lines that feed each
//! other through a Hadamard matrix. Each line loses exactly as much as the
//! decay time asks for (Jot), and its length moves slowly.

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};
use crate::fx::shift::Shifter;

const MODES: &[&str] = &["room", "hall", "plate", "slap"];
const PARAMS: &[Spec] = &[
    Spec::choice("mode", "Mode", MODES, "room: short, early reflections. hall: large and slow. plate: dense at once. slap: one short echo with a little room"),
    Spec::number("decay", "Decay", "s", Log, (0.1, 30.0), 2.2, "Time until the tail is 60 dB down"),
    Spec::number("size", "Size", "", Linear, (0.3, 2.0), 1.0, "Distance between reflections"),
    Spec::number("predelay", "Pre-delay", "ms", Linear, (0.0, 250.0), 12.0, "Gap before the tail. Keeps drums clear"),
    Spec::number("low_cut", "Low cut", "Hz", Log, (20.0, 2_000.0), 250.0, "Keeps lows out of the tail"),
    Spec::number("high_cut", "High cut", "Hz", Log, (500.0, 20_000.0), 10_000.0, "Keeps highs out of the tail"),
    Spec::number("damping", "Damping", "", Linear, (0.0, 1.0), 0.5, "How much faster highs die away"),
    Spec::number("motion", "Motion", "", Linear, (0.0, 1.0), 0.35, "Slow movement against metallic ringing"),
    Spec::number("width", "Width", "", Linear, (0.0, 2.0), 1.0, "Stereo width of the tail"),
    Spec::number("duck", "Duck", "dB", Linear, (0.0, 24.0), 0.0, "Tail gets quieter while the input is loud"),
    Spec::choice("freeze", "Freeze", &["off", "on"], "Holds the tail forever and lets nothing new in"),
    Spec::number("pitch", "Pitch", "st", Linear, (-24.0, 24.0), 0.0, "How far the climbing part of the tail moves on each round, in semitones"),
    Spec::number("climb", "Climb", "", Linear, (0.0, 1.0), 0.0, "How much of the tail goes through the reverb again, moved by Pitch. At 12 st it rises in octaves and stays in tune"),
];

pub static KIND: EffectKind = EffectKind {
    key: "reverb",
    name: "Reverb",
    group: "Time",
    help: "Room, hall, plate and slap",
    params: PARAMS,
    mix: Mix::Add,
    default_mix: 0.3,
    create: |_| Box::new(Reverb::new()),
    picture,
};

/// A tail of T seconds needs about 0.15·T resonances per Hz to sound smooth,
/// which is the length of all lines together in seconds (Schroeder)
const LINES: usize = 16;

/// What makes the modes different
struct Mode {
    /// Line lengths in ms, without common factors
    lines: [f32; LINES],
    diffusion: f32,
    early: f32,
    /// Extra pre-delay in ms
    slap: f32,
    tail: f32,
}

const MODE: [Mode; 4] = [
    Mode { lines: [11.3, 12.4, 13.7, 15.2, 17.1, 18.6, 19.9, 21.7, 23.3, 25.1, 27.1, 29.3, 31.7, 34.6, 37.9, 40.9], diffusion: 0.55, early: 0.8, slap: 0.0, tail: 1.0 },
    Mode { lines: [41.3, 44.3, 47.9, 50.9, 53.3, 56.6, 59.9, 63.1, 67.1, 70.3, 73.7, 77.9, 82.3, 86.9, 91.9, 97.1], diffusion: 0.65, early: 0.35, slap: 0.0, tail: 1.0 },
    Mode { lines: [19.1, 20.6, 22.3, 24.4, 26.9, 29.0, 31.1, 33.1, 35.3, 38.0, 40.7, 42.8, 45.1, 48.0, 50.9, 54.2], diffusion: 0.72, early: 0.0, slap: 0.0, tail: 1.0 },
    Mode { lines: [9.7, 10.7, 11.9, 13.0, 14.3, 15.2, 16.1, 17.4, 18.7, 19.9, 21.1, 22.8, 24.7, 26.4, 28.3, 30.1], diffusion: 0.5, early: 1.2, slap: 85.0, tail: 0.35 },
];

/// Early reflections: (ms, level, side)
const EARLY: [(f32, f32, usize); 8] =
    [(3.1, 0.8, 0), (4.7, 0.75, 1), (8.3, 0.62, 1), (11.9, 0.55, 0), (17.3, 0.44, 0), (21.1, 0.4, 1), (29.3, 0.3, 1), (35.9, 0.25, 0)];
/// Allpass diffusers per side in ms
const DIFFUSE: [[f32; 4]; 2] = [[4.77, 3.59, 12.73, 9.31], [5.03, 3.83, 11.97, 9.89]];

struct Reverb {
    pre: Delay,
    cut: CutPair,
    diffuse: [[Delay; 4]; 2],
    lines: [Delay; LINES],
    /// Current length, glides when the size changes
    length: [f32; LINES],
    damp: [f32; LINES],
    phase: f32,
    /// Slow movement of the line lengths in frames
    sway: [Ramp; LINES],
    input: Ramp,
    duck: Ducker,
    shifter: Shifter,
    /// How much goes around again
    again: Ramp,
    /// Tail of the last frame
    tail: StereoSample,
    /// Keeps lows from piling up in the climbing loop
    loop_cut: Svf,
}

impl Reverb {
    fn new() -> Self {
        Self {
            pre: Delay::seconds(0.45),
            cut: CutPair::default(),
            diffuse: std::array::from_fn(|_| std::array::from_fn(|_| Delay::seconds(0.014))),
            lines: std::array::from_fn(|_| Delay::seconds(0.2)),
            length: [0.0; LINES],
            damp: [0.0; LINES],
            phase: 0.0,
            sway: [Ramp::default(); LINES],
            input: Ramp::new(1.0),
            duck: Ducker::default(),
            shifter: Shifter::default(),
            again: Ramp::default(),
            tail: StereoSample::silence(),
            loop_cut: Svf::cut(Shape::HighPass, 120.0),
        }
    }
}

/// More than this and the tail could grow on its own. Large steps up leave at
/// the top after a few rounds, small steps and steps down pile up.
fn climb_limit(pitch: f32) -> f32 {
    let up = (pitch / 12.0).clamp(0.0, 1.0);
    0.55 + 0.6 * up * up
}

/// Level of a line after one pass, for 60 dB in `decay` seconds
fn pass_gain(frames: f32, decay: f32) -> f32 {
    10f32.powf(-3.0 * frames / (decay * RATE))
}

/// Hadamard matrix times 1/4: every line feeds every line, no energy is
/// lost or won
#[inline]
fn mix_lines(x: &mut [f32; LINES]) {
    for half in [8, 4, 2, 1] {
        for start in (0..LINES).step_by(2 * half) {
            for i in start..start + half {
                let (a, b) = (x[i], x[i + half]);
                x[i] = a + b;
                x[i + half] = a - b;
            }
        }
    }
    x.iter_mut().for_each(|v| *v *= 0.25);
}

impl Effect for Reverb {
    fn process(&mut self, p: &[f32], _: &Ctx, audio: &mut [StereoSample]) {
        let &[mode, decay, size, predelay, low, high, damping, motion, width, duck, freeze, pitch, climb] = p else { return };
        let (mode, frozen, n) = (&MODE[(mode as usize).min(3)], freeze > 0.5, audio.len());
        self.cut.set(low, high);
        self.input.aim(if frozen { 0.0 } else { 1.0 }, n);
        let mut gain = [0.0; LINES];
        let mut pole = [0.0; LINES];
        let mut glide = [0.0; LINES];
        for i in 0..LINES {
            let target = mode.lines[i] * size * 0.001 * RATE;
            if self.length[i] == 0.0 {
                self.length[i] = target;
            }
            glide[i] = ((target - self.length[i]) / (0.25 * RATE)).clamp(-0.5, 0.5);
            if frozen {
                gain[i] = 1.0;
            } else {
                gain[i] = pass_gain(target, decay);
                // One-pole with this gain at 0 Hz and the faster decay at the top
                let ratio = pass_gain(target, decay * (1.0 - 0.92 * damping)) / gain[i];
                pole[i] = (1.0 - ratio) / (1.0 + ratio);
            }
        }
        let depth = motion * 12.0;
        self.phase = (self.phase + 0.37 * n as f32 / RATE).fract();
        for (i, sway) in self.sway.iter_mut().enumerate() {
            // Lines move against each other, so the tail has no pitch wobble
            sway.aim(depth * wave(1, self.phase + i as f32 / LINES as f32), n);
        }
        let wait = (((predelay + mode.slap) * 0.001 * RATE) as usize).max(1);
        // About the same loudness for short and long decays
        let level = mode.tail * 0.9 / (1.0 + 0.35 * decay.min(8.0)).sqrt();

        let ratio = 2f32.powf(pitch / 12.0);
        // Long tails gather more energy, and bent down it piles up in the lows
        let again = if frozen { 0.0 } else { climb * climb_limit(pitch) / (1.0 + 0.04 * decay) };
        self.again.aim(again, n);
        let climbing = again > 0.0 || self.again.now() > 1e-6;
        if !climbing {
            self.shifter.reset();
        }

        for s in audio.iter_mut() {
            let dry = *s;
            let back = if climbing {
                let moved = self.shifter.process(self.tail, ratio) * self.again.next();
                self.loop_cut.process(map(moved, soft_limit))
            } else {
                StereoSample::silence()
            };
            self.pre.push(self.cut.process((dry + back) * self.input.next()));
            let x = self.pre.read(wait - 1);

            let mut early = [0.0f32; 2];
            if mode.early > 0.0 {
                for (ms, g, side) in EARLY {
                    let tap = self.pre.read(wait + (ms * size * 0.001 * RATE) as usize);
                    early[side] += g * if side == 0 { tap.left } else { tap.right };
                }
            }

            let mut fed = [x.left, x.right];
            for (side, v) in fed.iter_mut().enumerate() {
                for (k, line) in self.diffuse[side].iter_mut().enumerate() {
                    let held = line.read((DIFFUSE[side][k] * 0.001 * RATE) as usize).left;
                    let w = *v - mode.diffusion * held;
                    line.push(StereoSample::mono(w));
                    *v = held + mode.diffusion * w;
                }
            }

            let mut out = [0.0; LINES];
            for i in 0..LINES {
                self.length[i] += glide[i];
                let y = self.lines[i].read_smooth(self.length[i] + self.sway[i].next()).left * gain[i];
                self.damp[i] = y + pole[i] * (self.damp[i] - y);
                out[i] = self.damp[i];
            }
            let mut wet = StereoSample::silence();
            for (i, pair) in out.chunks_exact(2).enumerate() {
                let sign = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
                wet += StereoSample::new(pair[0], pair[1]) * sign;
            }
            mix_lines(&mut out);
            for i in 0..LINES {
                self.lines[i].push(StereoSample::mono(out[i] + 0.353_553_4 * fed[i % 2]));
            }
            self.tail = wet * level;
            let wet = self.tail + StereoSample::new(early[0], early[1]) * (0.5 * mode.early);
            *s = widen(wet, width) * self.duck.gain(dry, duck);
        }
    }

    fn reset(&mut self) {
        self.pre.clear();
        self.cut.reset();
        self.diffuse.iter_mut().flatten().for_each(Delay::clear);
        self.shifter.reset();
        self.again = Ramp::default();
        self.tail = StereoSample::silence();
        self.loop_cut.reset();
        self.lines.iter_mut().for_each(Delay::clear);
        self.damp = [0.0; LINES];
        self.length = [0.0; LINES];
    }
}

fn picture(i: &PictureIn) -> Picture {
    let (mode, decay, wait) = (&MODE[(i.p[0] as usize).min(3)], i.p[1], i.p[3] * 0.001);
    let frozen = i.p[10] > 0.5;
    let start = wait + mode.slap * 0.001;
    let seconds = (start + decay).clamp(0.5, 12.0);
    let curve = (0..=100)
        .map(|n| n as f32 / 100.0 * seconds)
        .map(|t| (t, if t < start { -60.0 } else if frozen { -6.0 } else { (-60.0 * (t - start) / decay).max(-60.0) }))
        .collect();
    Picture::Decay { curve, seconds }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    /// Seconds until the tail has dropped by 60 dB, from -5 to -35 dB
    fn decay(out: &[crate::types::StereoSample]) -> f32 {
        let mut energy: Vec<f64> = out.iter().map(|s| (s.left * s.left + s.right * s.right) as f64).collect();
        for i in (0..energy.len() - 1).rev() {
            energy[i] += energy[i + 1];
        }
        let at = |db: f64| energy.iter().position(|e| *e < energy[2_000] * 10f64.powf(db / 10.0)).unwrap() as f32;
        2.0 * (at(-35.0) - at(-5.0)) / 48_000.0
    }

    #[test]
    fn decay_time_is_what_it_says() {
        for mode in [0.0, 1.0, 2.0] {
            for seconds in [0.6, 2.0, 5.0] {
                let mut rig = Rig::new("reverb", &[("mode", mode), ("decay", seconds), ("damping", 0.0), ("low_cut", 20.0), ("high_cut", 20_000.0)]);
                let measured = decay(&rig.run(click, (seconds * 72_000.0) as usize));
                assert!((measured / seconds - 1.0).abs() < 0.15, "mode {mode}: {measured} s instead of {seconds}");
            }
        }
    }

    #[test]
    fn freeze_holds_the_tail() {
        let mut rig = Rig::new("reverb", &[("decay", 2.0)]);
        rig.run(sine(500.0, 0.5), 24_000);
        rig.set("freeze", 1.0);
        rig.run(|_| 0.0, 24_000);
        let early = rms(&rig.run(|_| 0.0, 48_000));
        rig.run(|_| 0.0, 480_000);
        let late = rms(&rig.run(|_| 0.0, 48_000));
        assert!((early - late).abs() < 3.0, "{early} dB, 10 s later {late} dB");
    }

    #[test]
    fn the_tail_climbs_in_octaves() {
        for (pitch, hz) in [(12.0, [1_000.0, 2_000.0]), (-12.0, [500.0, 250.0])] {
            let tone = if pitch > 0.0 { 500.0 } else { 1_000.0 };
            let run = |climb: f32| Rig::new("reverb", &[("pitch", pitch), ("climb", climb), ("decay", 6.0), ("motion", 0.0), ("damping", 0.2), ("low_cut", 60.0)]).run(sine(tone, 0.3), 432_000);
            let near = |out: &[crate::types::StereoSample], hz: f32| (-15..=15).map(|d| level_at(&out[384_000..], hz + d as f32)).fold(-120.0, f32::max);
            let (plain, climbing) = (run(0.0), run(1.0));
            let levels = [near(&climbing, tone), near(&climbing, hz[0]), near(&climbing, hz[1])];
            // Grain would be heard as a level that jumps from one 10 ms block to the next
            let jump = |out: &[crate::types::StereoSample]| {
                let blocks: Vec<f32> = out[384_000..].chunks(480).map(rms).collect();
                blocks.windows(2).map(|b| (b[1] - b[0]).abs()).sum::<f32>() / blocks.len() as f32
            };
            let jump = jump(&climbing);
            assert!(jump < 0.3, "{pitch} st: {jump} dB");
            assert!(near(&plain, hz[0]) < levels[0] - 50.0);
            assert!(levels[1] > levels[0] - 14.0 && levels[2] > levels[1] - 14.0, "{pitch} st: {levels:?}");
        }
    }

    /// The loop through the pitch shifter must lose energy at every setting
    #[test]
    fn a_climbing_tail_dies_away() {
        let noise = |i: usize| ((i as u32).wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0 - 0.5;
        for pitch in [-12.0, 0.3, 2.0, 7.0, 12.0] {
            for (mode, decay) in [(0.0, 1.0), (1.0, 8.0), (2.0, 30.0)] {
                let set = [("pitch", pitch), ("climb", 1.0), ("mode", mode), ("decay", decay), ("damping", 0.0), ("low_cut", 20.0), ("high_cut", 20_000.0)];
                let mut rig = Rig::new("reverb", &set);
                let loud = rms(&rig.run(noise, 192_000)[144_000..]);
                let early = rms(&rig.run(|_| 0.0, 48_000));
                let later = rms(&rig.run(|_| 0.0, 192_000)[144_000..]);
                assert!(loud < 6.0 && later < early - 2.0, "{pitch} st, {decay} s: {loud}, then {early} and {later} dB");
            }
        }
    }

    #[test]
    fn the_tail_has_no_ringing_tone() {
        // Power of a smooth tail at single frequencies is spread like noise:
        // the highest of 200 lies about 8 dB above the mean
        for (mode, motion) in [(0.0, 0.35), (1.0, 0.35), (2.0, 0.35), (2.0, 0.0), (2.0, 1.0)] {
            let out = Rig::new("reverb", &[("mode", mode), ("decay", 3.0), ("motion", motion)]).run(click, 96_000);
            let powers: Vec<f32> = (0..200).map(|i| 10f32.powf(level_at(&out[24_000..72_000], 400.0 + 9.0 * i as f32) / 10.0)).collect();
            let highest = powers.iter().fold(0.0f32, |m, p| m.max(*p));
            let above = 10.0 * (highest * 200.0 / powers.iter().sum::<f32>()).log10();
            assert!(above < 14.0, "mode {mode}, motion {motion}: {above} dB");
        }
    }
}
