//! Echo: stereo, ping-pong, tape and reverse

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};
use crate::fx::picture::Echo as Tap;

const MODES: &[&str] = &["stereo", "pingpong", "tape", "reverse"];
const PARAMS: &[Spec] = &[
    Spec::choice("mode", "Mode", MODES, "stereo: clean. pingpong: repeats jump between the sides. tape: a time change bends the pitch. reverse: every repeat plays backwards"),
    Spec::time("time", "Time", 1.0, "Time between repeats"),
    Spec::number("feedback", "Feedback", "", Linear, (0.0, 1.1), 0.45, "Level of each repeat. Above 1 it builds up (limited)"),
    Spec::number("offset", "L/R offset", "", Linear, (0.5, 1.5), 1.0, "Time of the right side relative to the left"),
    Spec::number("low_cut", "Low cut", "Hz", Log, (20.0, 2_000.0), 150.0, "Every repeat loses lows below this"),
    Spec::number("high_cut", "High cut", "Hz", Log, (500.0, 20_000.0), 8_000.0, "Every repeat loses highs above this"),
    Spec::number("drive", "Drive", "dB", Linear, (0.0, 24.0), 0.0, "Saturation of the repeats"),
    Spec::number("wobble", "Wobble", "", Linear, (0.0, 1.0), 0.0, "Uneven tape speed"),
    Spec::number("width", "Width", "", Linear, (0.0, 2.0), 1.0, "Stereo width of the repeats"),
    Spec::number("duck", "Duck", "dB", Linear, (0.0, 24.0), 0.0, "Repeats get quieter while the input is loud"),
];

pub static KIND: EffectKind = EffectKind {
    key: "echo",
    name: "Echo",
    group: "Time",
    help: "Delay in time with the beat",
    params: PARAMS,
    mix: Mix::Add,
    default_mix: 0.35,
    create: |_| Box::new(Echo::new()),
    picture,
};

/// Longest time between repeats
const LONGEST: f32 = 20.0;
/// Crossfade to a new time
const FADE: f32 = 0.03 * RATE;

/// Read position of one side. Small changes glide, large ones crossfade,
/// tape always glides.
#[derive(Clone, Copy, Default)]
struct Head {
    now: f32,
    next: f32,
    fade: f32,
}

impl Head {
    fn aim(&mut self, target: f32, tape: bool, frames: usize) -> f32 {
        if self.now == 0.0 {
            self.now = target;
        }
        if self.fade > 0.0 {
            return 0.0;
        }
        let off = target - self.now;
        if tape {
            // At most an octave up or down
            (off / (0.12 * RATE)).clamp(-1.0, 1.0)
        } else if off.abs() < 0.02 * self.now {
            (off / frames as f32).clamp(-0.02, 0.02)
        } else {
            self.next = target;
            self.fade = f32::MIN_POSITIVE;
            0.0
        }
    }

    #[inline]
    fn read(&mut self, step: f32, wobble: f32, at: impl Fn(f32) -> f32) -> f32 {
        self.now += step;
        let old = at(self.now + wobble);
        if self.fade <= 0.0 {
            return old;
        }
        let new = at(self.next + wobble);
        self.fade += 1.0 / FADE;
        let t = self.fade.min(1.0);
        if self.fade >= 1.0 {
            self.now = self.next;
            self.fade = 0.0;
        }
        old + (new - old) * t
    }
}

struct Echo {
    line: Delay,
    heads: [Head; 2],
    cut: CutPair,
    duck: Ducker,
    wobble: f32,
    flutter: f32,
    chunk: BeatPhase,
}

impl Echo {
    fn new() -> Self {
        Self { line: Delay::seconds(LONGEST), heads: [Head::default(); 2], cut: CutPair::default(), duck: Ducker::default(), wobble: 0.0, flutter: 0.0, chunk: BeatPhase::default() }
    }
}

impl Effect for Echo {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[mode, time, feedback, offset, low, high, drive, wobble, width, duck] = p else { return };
        let (mode, n) = (mode as usize, audio.len());
        let longest = self.line.longest() - 200.0;
        let frames = ctx.frames(time).clamp(48.0, longest);
        self.cut.set(low, high);
        let steps = [self.heads[0].aim(frames, mode == 2, n), self.heads[1].aim((frames * offset).clamp(48.0, longest), mode == 2, n)];
        let gain = undb(drive);
        let depth = wobble * 90.0;
        let (phase, per_frame) = self.chunk.advance(ctx, time, n);
        // A reversed chunk needs twice its length of memory
        let chunk = ctx.frames(time).min(0.5 * longest);

        for (i, s) in audio.iter_mut().enumerate() {
            let input = *s;
            self.wobble = (self.wobble + 0.7 / RATE).fract();
            self.flutter = (self.flutter + 6.3 / RATE).fract();
            let sway = if depth > 0.0 { depth * (1.3 + wave(0, self.wobble) + 0.15 * wave(0, self.flutter)) } else { 0.0 };
            let y = if mode == 3 {
                let at = (phase + per_frame * i as f32).fract();
                let edge = (0.008 * RATE / chunk).min(0.25);
                let fade = (at / edge).min((1.0 - at) / edge).min(1.0);
                self.line.read_smooth(2.0 * at * chunk + sway) * fade
            } else {
                let line = &self.line;
                StereoSample::new(
                    self.heads[0].read(steps[0], sway, |d| line.read_smooth(d).left),
                    self.heads[1].read(steps[1], sway, |d| line.read_smooth(d).right),
                )
            };
            let mut back = self.cut.process(y);
            if drive > 0.0 {
                back = map(back, |x| (x * gain).tanh() / gain.sqrt());
            }
            let write = if mode == 1 {
                StereoSample::new(0.5 * (input.left + input.right) + feedback * back.right, feedback * back.left)
            } else {
                input + back * feedback
            };
            self.line.push(map(write, soft_limit_loud));
            *s = widen(y, width) * self.duck.gain(input, duck);
        }
    }

    fn reset(&mut self) {
        self.line.clear();
        self.heads = [Head::default(); 2];
        self.cut.reset();
    }
}

/// Leaves normal levels alone, tracks can peak above 0 dBFS here
#[inline]
fn soft_limit_loud(x: f32) -> f32 {
    2.0 * soft_limit(0.5 * x)
}

fn picture(i: &PictureIn) -> Picture {
    let beat = 60.0 / i.bpm;
    let (mode, time, feedback, offset) = (i.p[0] as usize, i.p[1] * beat, i.p[2], i.p[3]);
    let seconds = (time * 8.5).clamp(beat, 12.0);
    let mut taps = Vec::new();
    for n in 1..=16 {
        let level = if mode == 1 { feedback.powi(n - 1) } else { feedback.powi(n - 1) }.min(1.0);
        let at = time * n as f32;
        if at > seconds || level < 0.01 {
            break;
        }
        match mode {
            1 => taps.push(Tap { seconds: at, level, side: if n % 2 == 1 { -1.0 } else { 1.0 } }),
            _ if offset == 1.0 => taps.push(Tap { seconds: at, level, side: 0.0 }),
            _ => {
                taps.push(Tap { seconds: at, level, side: -1.0 });
                taps.push(Tap { seconds: at * offset, level, side: 1.0 });
            }
        }
    }
    Picture::Echoes { taps, seconds, beat_seconds: beat }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;

    fn peak_near(x: &[crate::types::StereoSample], at: usize) -> (f32, f32) {
        x[at - 40..at + 40].iter().fold((0.0, 0.0), |m, s| (f32::max(m.0, s.left.abs()), f32::max(m.1, s.right.abs())))
    }

    #[test]
    fn repeats_come_on_the_beat() {
        let mut rig = Rig::new("echo", &[("time", 0.5), ("feedback", 0.5), ("low_cut", 20.0), ("high_cut", 20_000.0)]);
        let out = rig.run(click, 60_000);
        assert!((peak_near(&out, 12_000).0 - 1.0).abs() < 0.05);
        assert!((peak_near(&out, 24_000).0 - 0.5).abs() < 0.05);
        assert!(rms(&out[1_000..11_000]) < -90.0);
    }

    #[test]
    fn pingpong_changes_sides() {
        let out = Rig::new("echo", &[("mode", 1.0), ("time", 0.25), ("feedback", 0.8)]).run(click, 30_000);
        let (first, second) = (peak_near(&out, 6_000), peak_near(&out, 12_000));
        assert!(first.0 > 0.3 && first.1 < 0.01 && second.1 > 0.2 && second.0 < 0.01, "{first:?} {second:?}");
    }

    #[test]
    fn a_new_time_does_not_click() {
        for mode in [0.0, 2.0] {
            let mut rig = Rig::new("echo", &[("mode", mode), ("time", 0.5), ("feedback", 0.0)]);
            rig.run(sine(200.0, 0.5), 48_000);
            rig.set("time", 0.37);
            let out = rig.run(sine(200.0, 0.5), 48_000);
            let step = out.windows(2).fold(0.0f32, |m, w| m.max((w[1].left - w[0].left).abs()));
            assert!(step < 0.035, "mode {mode}: {step}");
        }
    }

    #[test]
    fn full_feedback_stays_bounded() {
        let out = Rig::new("echo", &[("time", 0.25), ("feedback", 1.1)]).run(sine(300.0, 1.0), 480_000);
        assert!(out.iter().all(|s| s.peak() < 4.1));
    }
}
