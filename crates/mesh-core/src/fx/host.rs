//! Racks in the engine: who gets which audio, and changes while it plays

use super::rack::{Clock, Edit, Rack};
use super::settings::{Mode, Neutral, KNOBS};
use crate::types::{StereoBuffer, NUM_DECKS, NUM_STEMS};

/// Crossfade of the input when a rack is replaced (5 ms)
const SWITCH_FADE: usize = 240;
/// Fade of a rack that has to make room for the next one (20 ms)
const FORCED_FADE: usize = 960;

/// Messages to the audio thread
pub enum FxCommand {
    Mode(Mode),
    /// Chain of a deck. None: no effects.
    Deck { deck: usize, rack: Option<Box<Rack>> },
    /// Chains for the sum of all decks, once per output
    Global { master: Option<Box<Rack>>, cue: Option<Box<Rack>> },
    /// Knob position, 0 to 1
    Knob { knob: usize, value: f32 },
    Edit { knob: usize, edit: Edit },
    /// Let the chain of a deck follow its knob without waiting for neutral.
    /// For the editor, which replaces the rack with every change.
    Arm { deck: usize },
}

/// A replaced rack that still sounds
struct Retired {
    rack: Box<Rack>,
    /// Frames left when it has to stop early
    fade: Option<usize>,
}

/// One place for a rack
pub struct RackHost {
    rack: Option<Box<Rack>>,
    retired: [Option<Retired>; 2],
    /// Frames for which the previous rack still gets input
    switching: usize,
    /// Racks that wait to be freed outside of the audio thread
    finished: [Option<Box<Rack>>; 4],
    work: [StereoBuffer; NUM_STEMS],
}

impl RackHost {
    pub fn new(buffer_size: usize) -> Self {
        Self {
            rack: None,
            retired: [None, None],
            switching: 0,
            finished: [None, None, None, None],
            work: std::array::from_fn(|_| StereoBuffer::silence(buffer_size)),
        }
    }

    /// Replace the rack. The old one plays out.
    pub fn swap(&mut self, mut rack: Option<Box<Rack>>, knobs: &[f32; KNOBS]) {
        if let Some(r) = &mut rack {
            r.adopt(knobs);
        }
        let Some(old) = std::mem::replace(&mut self.rack, rack) else { return };
        if old.is_idle() {
            return self.finish(old);
        }
        self.switching = SWITCH_FADE;
        let [newer, older] = &mut self.retired;
        let mut previous = newer.replace(Retired { rack: old, fade: None });
        if let Some(r) = &mut previous {
            r.fade = Some(FORCED_FADE);
            if let Some(oldest) = std::mem::replace(older, previous) {
                self.finish(oldest.rack);
            }
        }
    }

    fn finish(&mut self, rack: Box<Rack>) {
        // Emptied after every buffer. If it is full, freeing here is the
        // lesser evil.
        if let Some(place) = self.finished.iter_mut().find(|s| s.is_none()) {
            *place = Some(rack);
        }
    }

    /// Take a rack that can be freed
    pub fn take_finished(&mut self) -> Option<Box<Rack>> {
        self.finished.iter_mut().find_map(Option::take)
    }

    pub fn turn(&mut self, knob: usize, value: f32) {
        self.rack.iter_mut().for_each(|r| r.turn(knob, value));
    }

    pub fn edit(&mut self, knob: usize, edit: Edit) {
        self.rack.iter_mut().for_each(|r| r.edit(knob, edit));
    }

    /// Follow the knobs without waiting for neutral
    pub fn arm(&mut self) {
        self.rack.iter_mut().for_each(|r| r.arm());
    }

    pub fn latency(&self) -> usize {
        self.rack.as_ref().map_or(0, |r| r.latency())
    }

    /// Whether something may sound without input
    pub fn is_ringing(&self) -> bool {
        self.retired.iter().any(Option::is_some) || self.rack.as_ref().is_some_and(|r| !r.is_resting())
    }

    /// Whether any effect is at work
    pub fn is_active(&self) -> bool {
        self.retired.iter().any(Option::is_some) || self.rack.as_ref().is_some_and(|r| !r.is_idle())
    }

    /// Process the four stems of a buffer in place
    pub fn process(&mut self, stems: &mut [StereoBuffer; NUM_STEMS], clock: &Clock) {
        if self.retired.iter().all(Option::is_none) {
            self.switching = 0;
            if let Some(rack) = &mut self.rack {
                rack.process(stems, clock);
            }
            return;
        }
        // While one is replaced, both get a share of the input
        let frames = stems[0].len();
        for (work, stem) in self.work.iter_mut().zip(stems.iter_mut()) {
            work.set_len_from_capacity(frames);
            work.fill_silence();
            if self.switching > 0 {
                for (i, (s, old)) in stem.iter_mut().zip(work.iter_mut()).enumerate() {
                    let share = self.switching.saturating_sub(i) as f32 / SWITCH_FADE as f32;
                    *old = *s * share;
                    *s = *s * (1.0 - share);
                }
            }
        }
        self.switching = self.switching.saturating_sub(frames);
        if let Some(rack) = &mut self.rack {
            rack.process(stems, clock);
        }
        for place in 0..self.retired.len() {
            let Some(old) = &mut self.retired[place] else { continue };
            if place > 0 {
                self.work.iter_mut().for_each(StereoBuffer::fill_silence);
            }
            old.rack.process(&mut self.work, clock);
            let fade = old.fade;
            for (work, stem) in self.work.iter().zip(stems.iter_mut()) {
                for (i, (s, w)) in stem.iter_mut().zip(work.iter()).enumerate() {
                    *s += *w * fade.map_or(1.0, |left| left.saturating_sub(i) as f32 / FORCED_FADE as f32);
                }
            }
            if let Some(left) = &mut old.fade {
                *left = left.saturating_sub(frames);
            }
            if old.fade == Some(0) || (self.switching == 0 && old.rack.is_resting()) {
                if let Some(old) = self.retired[place].take() {
                    self.finish(old.rack);
                }
            }
        }
    }
}

/// All racks of the engine
pub struct FxSystem {
    pub mode: Mode,
    pub decks: [RackHost; NUM_DECKS],
    pub master: RackHost,
    pub cue: RackHost,
    knobs: [f32; KNOBS],
    clock: BeatClock,
}

impl FxSystem {
    pub fn new(buffer_size: usize) -> Self {
        let host = || RackHost::new(buffer_size);
        Self { mode: Mode::Deck, decks: std::array::from_fn(|_| host()), master: host(), cue: host(), knobs: [0.5; KNOBS], clock: BeatClock::default() }
    }

    pub fn run(&mut self, command: FxCommand) {
        match command {
            FxCommand::Mode(mode) => self.mode = mode,
            FxCommand::Deck { deck, rack } => {
                if let Some(host) = self.decks.get_mut(deck) {
                    host.swap(rack, &self.knobs);
                }
            }
            FxCommand::Global { master, cue } => {
                self.master.swap(master, &self.knobs);
                self.cue.swap(cue, &self.knobs);
            }
            FxCommand::Knob { knob, value } => {
                if let Some(k) = self.knobs.get_mut(knob) {
                    *k = value.clamp(0.0, 1.0);
                    self.hosts().for_each(|h| h.turn(knob, value.clamp(0.0, 1.0)));
                }
            }
            FxCommand::Edit { knob, edit } => self.hosts().for_each(|h| h.edit(knob, edit)),
            FxCommand::Arm { deck } => self.decks.get_mut(deck).into_iter().for_each(RackHost::arm),
        }
    }

    fn hosts(&mut self) -> impl Iterator<Item = &mut RackHost> {
        self.decks.iter_mut().chain([&mut self.master, &mut self.cue])
    }

    pub fn take_finished(&mut self) -> Option<Box<Rack>> {
        self.hosts().find_map(RackHost::take_finished)
    }

    /// Time of the next buffer. `grid` is the position of the master deck in
    /// beats with bar lines at multiples of 4, if one is playing.
    pub fn advance(&mut self, frames: usize, bpm: f64, grid: Option<f64>) -> Clock {
        let active = self.hosts().any(|h| h.is_active());
        self.clock.advance(frames, bpm, grid, active)
    }
}

/// Beats that run on through loops, jumps and stops, in phase with the
/// music.
#[derive(Default)]
struct BeatClock {
    beat: f64,
}

/// Part of the distance to the beat grid that is made up per second
const PULL: f64 = 2.0;

impl BeatClock {
    fn advance(&mut self, frames: usize, bpm: f64, grid: Option<f64>, active: bool) -> Clock {
        let clock = Clock { bpm, beat: self.beat };
        let beats = frames as f64 * clock.beats_per_frame();
        self.beat += beats;
        if let Some(grid) = grid {
            let next = grid + beats;
            if active {
                // Only within the beat and slowly. Effects must not notice.
                let off = next - self.beat;
                let off = off - off.round();
                let seconds = frames as f64 / crate::types::SAMPLE_RATE as f64;
                let pull = off * (PULL * seconds).min(1.0);
                self.beat += pull.clamp(-0.5 * beats, 0.5 * beats);
            } else {
                self.beat = next.rem_euclid(4_096.0);
            }
        }
        // Numbers stay small, and bars stay bars
        if !active && self.beat > 65_536.0 {
            self.beat = self.beat.rem_euclid(4_096.0);
        }
        clock
    }
}

/// Slot for tests and the editor
pub fn slot(knob: usize, chain: super::Chain, neutral: Neutral) -> super::Slot {
    super::Slot { knob, chain, neutral, beats: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Chain;
    use crate::types::StereoSample;
    use std::path::Path;

    const CLOCK: Clock = Clock { bpm: 120.0, beat: 0.0 };

    fn echo(feedback: f32) -> Option<Box<Rack>> {
        let text = format!("name: Echo\nparts:\n- effects:\n  - use: echo\n    time: 100ms\n    feedback: {feedback}\nknob:\n  right:\n  - set: echo.mix\n    to: 0.5\n");
        let mut rack = Rack::single(&Chain::parse(&text).unwrap(), Neutral::Zero, Path::new("")).unwrap();
        rack.arm();
        Some(Box::new(rack))
    }

    fn block(host: &mut RackHost, level: f32) -> f32 {
        let mut stems: [StereoBuffer; NUM_STEMS] = std::array::from_fn(|_| StereoBuffer::from_vec(vec![StereoSample::mono(level / 4.0); 256]));
        host.process(&mut stems, &CLOCK);
        (0..256).map(|i| stems.iter().map(|b| b[i].left).sum::<f32>().abs()).fold(0.0, f32::max)
    }

    fn listen(host: &mut RackHost, ms: usize) -> f32 {
        (0..ms * 48 / 256).map(|_| block(host, 0.0)).fold(0.0, f32::max)
    }

    #[test]
    fn echoes_go_on_when_the_rack_is_replaced() {
        let knobs = [1.0; KNOBS];
        let mut host = RackHost::new(256);
        host.swap(echo(0.5), &knobs);
        host.arm();
        (0..40).for_each(|_| {
            block(&mut host, 0.5);
        });
        host.swap(None, &knobs);
        assert!(listen(&mut host, 200) > 0.05);
        assert!(host.take_finished().is_none());
        listen(&mut host, 8_000);
        assert!(!host.is_ringing() && host.take_finished().is_some());
    }

    #[test]
    fn many_swaps_never_pile_up_and_endless_effects_stop() {
        let knobs = [1.0; KNOBS];
        let mut host = RackHost::new(256);
        for _ in 0..10 {
            host.swap(echo(1.1), &knobs);
            host.arm();
            (0..60).for_each(|_| {
                block(&mut host, 0.5);
            });
            while host.take_finished().is_some() {}
        }
        host.swap(None, &knobs);
        assert!(listen(&mut host, 2_000) > 0.05);
        listen(&mut host, 32_000);
        assert!(!host.is_ringing());
    }

    #[test]
    fn the_clock_finds_the_grid_and_never_jumps_while_active() {
        let mut clock = BeatClock::default();
        assert_eq!(clock.advance(480, 120.0, Some(7.25), false).beat, 0.0);
        let now = clock.advance(480, 120.0, Some(7.27), true).beat;
        assert!((now - 7.27).abs() < 1e-9);
        // A beat jump of 8.3 beats: only the 0.3 are made up, slowly
        let (mut last, mut grid) = (now, now + 8.3);
        for _ in 0..1_000 {
            grid += 0.02;
            let beat = clock.advance(480, 120.0, Some(grid), true).beat;
            assert!(beat > last && beat - last < 0.031);
            last = beat;
        }
        assert!((grid - last - 8.0).abs() < 0.01, "{}", grid - last);
    }
}
