//! End-to-end tests of the engine: commands in, sound out

use super::tests::test_engine;
use super::*;
use crate::audio_file::{BeatGrid, LoadedTrack, StemBuffers, TrackMetadata};
use crate::fx::{Chain, FxCommand, Mode, Neutral, Rack};
use crate::engine::gc::gc_handle;
use crate::engine::StepSequence;
use basedrop::Shared;
use std::time::{Duration, Instant};

const BUFFER: usize = 256;
const LIMITER_DELAY: usize = 237;

struct Rig {
    engine: AudioEngine,
    commands: rtrb::Producer<EngineCommand>,
    queue: rtrb::Consumer<EngineCommand>,
    /// Run in real time, for the background thread
    paced: bool,
}

impl Rig {
    fn new(threaded: bool) -> Self {
        let mut engine = test_engine();
        if !threaded {
            let (play_states, receiver) = tokio::sync::mpsc::unbounded_channel();
            engine.filler = HeadFiller::direct(play_states);
            engine.play_state_receiver = Some(receiver);
        }
        let (commands, queue) = rtrb::RingBuffer::new(64);
        let mut rig = Self { engine, commands, queue, paced: threaded };
        rig.send(EngineCommand::SetLoudnessConfig(LoudnessConfig { auto_gain_enabled: false, ..Default::default() }));
        rig
    }

    fn send(&mut self, command: EngineCommand) {
        assert!(self.commands.push(command).is_ok());
    }

    /// Track with a drum stem from a function of the position
    fn load(&mut self, deck: usize, bpm: f64, first_beat: u64, f: impl Fn(usize) -> f32) {
        let len = 48_000 * 40;
        let mut stems = StemBuffers::with_length(len);
        for (p, s) in stems.get_mut(Stem::Drums).as_mut_slice().iter_mut().enumerate() {
            *s = StereoSample::new(f(p), f(p));
        }
        let metadata = TrackMetadata {
            bpm: Some(bpm),
            beat_grid: BeatGrid::regenerate(first_beat, bpm, len as u64),
            ..Default::default()
        };
        let track = LoadedTrack {
            path: "test".into(),
            stems: Shared::new(&gc_handle(), stems),
            metadata,
            duration_samples: len,
            duration_seconds: len as f64 / 48_000.0,
        };
        self.send(EngineCommand::LoadTrack { deck, track: Box::new(PreparedTrack::prepare(track)) });
    }

    /// Run and return the master output, without the limiter's delay
    fn run(&mut self, buffers: usize) -> Vec<f32> {
        let mut out = Vec::new();
        for _ in 0..buffers {
            let started = Instant::now();
            self.engine.process_commands(&mut self.queue);
            let (mut master, mut cue) = (StereoBuffer::silence(BUFFER), StereoBuffer::silence(BUFFER));
            self.engine.process(&mut master, &mut cue);
            out.extend(master.iter().map(|s| s.left));
            if self.paced {
                std::thread::sleep(Duration::from_micros(5_333).saturating_sub(started.elapsed()));
            }
        }
        out
    }

    fn position(&self, deck: usize) -> usize {
        self.engine.decks[deck].position() as usize
    }
}

fn burst(p: usize, at: usize) -> f32 {
    if p < at || p >= at + 200 {
        return 0.0;
    }
    let j = (p - at) as f32;
    0.8 * (-j / 40.0).exp() * (j * 0.8).sin()
}

/// Bursts on every beat
fn beats(bpm: f64, first: usize) -> impl Fn(usize) -> f32 {
    let spb = 48_000.0 * 60.0 / bpm;
    move |p| {
        if p < first {
            return 0.0;
        }
        let beat = ((p - first) as f64 / spb).floor();
        burst(p, first + (beat * spb).round() as usize)
    }
}

/// Start of every burst in the output
fn onsets(audio: &[f32]) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    for (i, s) in audio.iter().enumerate() {
        if s.abs() > 0.2 && found.last().is_none_or(|&last| i > last + 2_000) {
            found.push(i);
        }
    }
    found
}

#[test]
fn every_jump_is_heard_at_once_and_exactly() {
    let target = 700_000;
    for bpm in [174.0, 168.0] {
        let mut rig = Rig::new(false);
        rig.load(0, bpm, 0, move |p| burst(p, target));
        rig.send(EngineCommand::SetGlobalBpm(174.0));
        rig.send(EngineCommand::Play { deck: 0 });
        rig.run(50);
        // Burst 2000 track samples after the new position
        rig.send(EngineCommand::Seek { deck: 0, position: target - 2_000 });
        let out = rig.run(20);
        let heard = onsets(&out)[0] - LIMITER_DELAY;
        let want = 2_000.0 * bpm / 174.0;
        assert!((heard as f64 - want).abs() < 40.0, "{bpm} BPM: expected {want}, heard {heard}");
    }
}

#[test]
fn a_cue_from_standstill_loses_nothing() {
    for threaded in [false, true] {
        let mut rig = Rig::new(threaded);
        rig.load(0, 174.0, 0, |p| burst(p, 500_000));
        rig.send(EngineCommand::SetGlobalBpm(174.0));
        rig.send(EngineCommand::SetHotCue { deck: 0, slot: 0, position: 500_000 });
        rig.run(20);
        rig.send(EngineCommand::HotCuePress { deck: 0, slot: 0 });
        let out = rig.run(40);
        // The attack is there, a few milliseconds after the press at most
        let peak = out.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.6, "threaded {threaded}: attack {peak}");
        let heard = onsets(&out)[0] - LIMITER_DELAY;
        assert!(heard < if threaded { 8 * BUFFER } else { 60 }, "threaded {threaded}: heard after {heard}");
        // And releasing it goes back
        rig.send(EngineCommand::HotCueRelease { deck: 0 });
        rig.run(4);
        assert_eq!(rig.position(0), 500_000);
    }
}

#[test]
fn decks_with_different_tempos_lock_exactly_from_any_point() {
    for (master_bpm, slave_bpm) in [(174.0, 170.0), (170.0, 174.0), (174.0, 160.0)] {
        for (threaded, press_after) in [(false, 211), (false, 230), (false, 247), (true, 223)] {
            let mut rig = Rig::new(threaded);
            // The slave plays into another stem level, told apart by its deck
            rig.load(0, master_bpm, 3_000, beats(master_bpm, 3_000));
            rig.load(1, slave_bpm, 7_777, beats(slave_bpm, 7_777));
            rig.send(EngineCommand::SetGlobalBpm(174.0));
            rig.send(EngineCommand::Play { deck: 0 });
            rig.run(press_after);
            rig.send(EngineCommand::Play { deck: 1 });
            rig.run(60);
            // Let them play one after the other in the same timeline
            let master = {
                rig.send(EngineCommand::SetVolume { deck: 1, volume: 0.0 });
                rig.run(260)
            };
            let slave = {
                rig.send(EngineCommand::SetVolume { deck: 0, volume: 0.0 });
                rig.send(EngineCommand::SetVolume { deck: 1, volume: 1.0 });
                rig.run(260)
            };
            let beat = 48_000.0 * 60.0 / 174.0;
            let phase = |audio: &[f32], offset: usize| {
                let on = onsets(audio);
                assert!(on.len() >= 2, "beats missing");
                let from = (offset + on[1]) as f64;
                from.rem_euclid(beat)
            };
            let (a, b) = (phase(&master, 0), phase(&slave, 260 * BUFFER));
            let off = (a - b).rem_euclid(beat);
            let off = off.min(beat - off) / 48.0;
            assert!(
                off < 0.75,
                "{master_bpm}/{slave_bpm}, threaded {threaded}, press after {press_after}: {off:.2} ms apart"
            );
        }
    }
}

/// Peak above about 2 kHz in dBFS
fn click(audio: &[f32]) -> f32 {
    let k = (-std::f32::consts::TAU * 2_000.0 / 48_000.0).exp();
    let mut x = audio.to_vec();
    for _ in 0..4 {
        let (mut px, mut py) = (x[0], 0.0);
        for v in &mut x {
            let y = k * (py + *v - px);
            (px, py) = (*v, y);
            *v = y;
        }
    }
    20.0 * x[2_000..].iter().fold(1e-9_f32, |m, s| m.max(s.abs())).log10()
}

#[test]
fn nothing_clicks() {
    let tone = |p: usize| 0.8 * (p as f64 * 50.3 * std::f64::consts::TAU / 48_000.0).sin() as f32;
    let deck = 0;
    let actions: Vec<(&str, Vec<EngineCommand>)> = vec![
        ("seek", vec![EngineCommand::Seek { deck, position: 600_123 }]),
        ("beat jump", vec![EngineCommand::BeatJumpForward { deck }]),
        ("beat jump back", vec![EngineCommand::BeatJumpBackward { deck }]),
        ("hot cue", vec![EngineCommand::HotCuePress { deck, slot: 1 }]),
        ("loop", vec![EngineCommand::SetLoopLengthIndex { deck, index: 1 }, EngineCommand::ToggleLoop { deck }]),
        ("loop off", vec![EngineCommand::ToggleLoop { deck }]),
        ("slicer", vec![EngineCommand::SlicerButtonAction { deck, stem: Stem::Drums, button_idx: 0, shift_held: false }]),
        ("mute", vec![EngineCommand::SetStemMute { deck, stem: Stem::Drums, muted: true }]),
        ("unmute", vec![EngineCommand::SetStemMute { deck, stem: Stem::Drums, muted: false }]),
        ("pause", vec![EngineCommand::Pause { deck }]),
        ("play", vec![EngineCommand::Play { deck }]),
        ("cue while playing", vec![EngineCommand::CuePress { deck }]),
    ];
    for bpm in [174.0, 169.0] {
        for threaded in [false, true] {
            let mut rig = Rig::new(threaded);
            rig.load(deck, bpm, 0, tone);
            rig.send(EngineCommand::SetGlobalBpm(174.0));
            rig.send(EngineCommand::SetHotCue { deck, slot: 1, position: 432_109 });
            rig.send(EngineCommand::Seek { deck, position: 300_000 });
            rig.run(10);
            rig.send(EngineCommand::Play { deck });
            rig.run(40);
            for (name, commands) in &actions {
                // EngineCommand is not Clone
                for command in commands {
                    let copy = match command {
                        EngineCommand::Seek { deck, position } => EngineCommand::Seek { deck: *deck, position: *position },
                        EngineCommand::BeatJumpForward { deck } => EngineCommand::BeatJumpForward { deck: *deck },
                        EngineCommand::BeatJumpBackward { deck } => EngineCommand::BeatJumpBackward { deck: *deck },
                        EngineCommand::HotCuePress { deck, slot } => EngineCommand::HotCuePress { deck: *deck, slot: *slot },
                        EngineCommand::SetLoopLengthIndex { deck, index } => {
                            EngineCommand::SetLoopLengthIndex { deck: *deck, index: *index }
                        }
                        EngineCommand::ToggleLoop { deck } => EngineCommand::ToggleLoop { deck: *deck },
                        EngineCommand::SlicerButtonAction { deck, stem, button_idx, shift_held } => {
                            EngineCommand::SlicerButtonAction {
                                deck: *deck,
                                stem: *stem,
                                button_idx: *button_idx,
                                shift_held: *shift_held,
                            }
                        }
                        EngineCommand::SetStemMute { deck, stem, muted } => {
                            EngineCommand::SetStemMute { deck: *deck, stem: *stem, muted: *muted }
                        }
                        EngineCommand::Pause { deck } => EngineCommand::Pause { deck: *deck },
                        EngineCommand::Play { deck } => EngineCommand::Play { deck: *deck },
                        EngineCommand::CuePress { deck } => EngineCommand::CuePress { deck: *deck },
                        _ => unreachable!(),
                    };
                    rig.send(copy);
                }
                let out = rig.run(60);
                let level = click(&out);
                assert!(level < -42.0, "{name} at {bpm} BPM, threaded {threaded}: {level:.1} dBFS");
                // The change itself has to be there, not just silence
                let end = out[45 * BUFFER..].iter().fold(0.0_f32, |m, s| m.max(s.abs()));
                let silent = ["mute", "pause", "cue while playing"].contains(name);
                assert_eq!(end < 0.01, silent, "{name}, threaded {threaded}: level {end}");
            }
        }
    }
}

#[test]
fn loops_repeat_exactly() {
    let mut rig = Rig::new(false);
    rig.load(0, 174.0, 0, beats(174.0, 0));
    rig.send(EngineCommand::SetGlobalBpm(174.0));
    rig.send(EngineCommand::Seek { deck: 0, position: 331_000 });
    rig.send(EngineCommand::Play { deck: 0 });
    // 1 beat
    rig.send(EngineCommand::SetLoopLengthIndex { deck: 0, index: 3 });
    rig.send(EngineCommand::ToggleLoop { deck: 0 });
    rig.run(20);
    let on = onsets(&rig.run(2_000));
    assert!(on.len() > 25);
    let (first, last) = (on[1], on[on.len() - 1]);
    let period = (last - first) as f64 / (on.len() - 2) as f64;
    assert!((period - 48_000.0 * 60.0 / 174.0).abs() < 1.0, "period {period}");
}

#[test]
fn slicer_pad_is_heard_at_once() {
    let spb = 48_000.0 * 60.0 / 174.0;
    // One burst at the start of slice 5 of the first 4-bar window
    let slice = (5.0_f64 * spb).round() as usize;
    let mut rig = Rig::new(false);
    rig.load(0, 174.0, 0, move |p| burst(p, slice));
    rig.send(EngineCommand::SetGlobalBpm(174.0));
    rig.send(EngineCommand::SlicerLoadSequence {
        deck: 0,
        stem: Stem::Drums,
        sequence: Box::new(StepSequence::sequential()),
    });
    rig.send(EngineCommand::SetSlicerEnabled { deck: 0, stem: Stem::Drums, enabled: true });
    rig.send(EngineCommand::Seek { deck: 0, position: 20_000 });
    rig.send(EngineCommand::Play { deck: 0 });
    rig.run(10);
    rig.send(EngineCommand::SlicerButtonAction { deck: 0, stem: Stem::Drums, button_idx: 5, shift_held: true });
    let on = onsets(&rig.run(40));
    assert!((on[0] as i64 - LIMITER_DELAY as i64).abs() < 40, "heard after {}", on[0] - LIMITER_DELAY);
}

/// Echo on the drums, knob 0, already past neutral
fn echo() -> Box<Rack> {
    let text = "name: Echo\nparts:\n- stems: [drums]\n  effects:\n  - use: echo\n    time: 200ms\n    feedback: 0.5\nknob:\n  right:\n  - set: echo.mix\n    to: 0.5\n";
    let mut rack = Rack::single(&Chain::parse(text).unwrap(), Neutral::Zero, std::path::Path::new("")).unwrap();
    rack.arm();
    Box::new(rack)
}

#[test]
fn global_effects_play_on_behind_the_fader() {
    let mut rig = Rig::new(false);
    rig.load(0, 174.0, 0, |p| 0.4 * (p as f32 * 0.05).sin());
    let level = |audio: &[f32]| audio.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    rig.send(EngineCommand::Play { deck: 0 });
    rig.run(50);
    let plain = level(&rig.run(50));
    // The way of the stems through the mixer changes nothing by itself
    rig.send(EngineCommand::Fx(FxCommand::Mode(Mode::Global)));
    rig.run(50);
    assert!((level(&rig.run(50)) - plain).abs() < 0.01);

    rig.send(EngineCommand::Fx(FxCommand::Global { master: Some(echo()), cue: Some(echo()) }));
    rig.send(EngineCommand::Fx(FxCommand::Knob { knob: 0, value: 1.0 }));
    rig.run(150);
    rig.send(EngineCommand::SetVolume { deck: 0, volume: 0.0 });
    rig.run(12);
    assert!(level(&rig.run(40)) > 0.03, "echo missing");
    rig.run(2_500);
    assert!(level(&rig.run(10)) < 1e-4, "does not end");
}

#[test]
fn echoes_play_out_after_pause_mute_and_unload() {
    let stops: [fn() -> EngineCommand; 3] = [
        || EngineCommand::Pause { deck: 0 },
        || EngineCommand::SetStemMute { deck: 0, stem: Stem::Drums, muted: true },
        || EngineCommand::UnloadTrack { deck: 0 },
    ];
    for stop in stops {
        let mut rig = Rig::new(false);
        rig.load(0, 174.0, 0, |p| 0.4 * (p as f32 * 0.05).sin());
        rig.send(EngineCommand::Fx(FxCommand::Deck { deck: 0, rack: Some(echo()) }));
        rig.send(EngineCommand::Fx(FxCommand::Knob { knob: 0, value: 1.0 }));
        rig.send(EngineCommand::Play { deck: 0 });
        rig.run(150);
        rig.send(stop());
        // The dry sound is gone after 50 ms
        rig.run(12);
        let level = |audio: &[f32]| audio.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(level(&rig.run(40)) > 0.03, "echo missing");
        rig.run(2_500);
        assert!(level(&rig.run(10)) < 1e-4, "does not end");
        assert!(!rig.engine.fx.decks[0].is_ringing());
    }
}

#[test]
fn tempo_changes_keep_position_and_sound_together() {
    let at = 400_000;
    let mut rig = Rig::new(false);
    rig.load(0, 174.0, 0, move |p| burst(p, at));
    rig.send(EngineCommand::SetGlobalBpm(174.0));
    rig.send(EngineCommand::Seek { deck: 0, position: at - 150_000 });
    rig.send(EngineCommand::Play { deck: 0 });
    for step in 0..2_000 {
        rig.send(EngineCommand::SetGlobalBpm(174.0 - 20.0 * (step as f64 * 0.02).sin()));
        let before = rig.position(0);
        let out = rig.run(1);
        if let Some(i) = out.iter().position(|s| s.abs() > 0.2) {
            let heard = before as f64 + (rig.position(0) - before) as f64 * i as f64 / BUFFER as f64;
            assert!((heard - at as f64 - LIMITER_DELAY as f64).abs() < 80.0, "position {heard}, burst at {at}");
            return;
        }
    }
    panic!("burst not heard");
}

#[test]
fn end_of_track_stops_the_deck() {
    let mut rig = Rig::new(false);
    rig.load(0, 174.0, 0, |_| 0.1);
    rig.send(EngineCommand::Seek { deck: 0, position: 48_000 * 40 - 5_000 });
    rig.send(EngineCommand::Play { deck: 0 });
    rig.run(60);
    assert_eq!(rig.engine.decks[0].state(), PlayState::Stopped);
    assert_eq!(rig.position(0), 48_000 * 40 - 1);
}

/// Not a check, prints the load of four stretched decks:
/// `cargo test --release -p mesh-core --lib -- --ignored --nocapture engine_load`
#[test]
#[ignore]
fn engine_load() {
    let mut rig = Rig::new(true);
    for (deck, bpm) in [170.0, 172.0, 176.0, 178.0].into_iter().enumerate() {
        rig.load(deck, bpm, 0, beats(bpm, 0));
        rig.send(EngineCommand::Play { deck });
    }
    rig.send(EngineCommand::SetGlobalBpm(174.0));
    rig.run(100);
    let mut times = Vec::new();
    for i in 0..2_000 {
        // A jump every quarter of a second
        if i % 47 == 0 {
            rig.send(EngineCommand::BeatJumpForward { deck: i / 47 % 4 });
        }
        rig.engine.process_commands(&mut rig.queue);
        let (mut master, mut cue) = (StereoBuffer::silence(BUFFER), StereoBuffer::silence(BUFFER));
        let begin = Instant::now();
        rig.engine.process(&mut master, &mut cue);
        let took = begin.elapsed();
        times.push(took);
        std::thread::sleep(Duration::from_micros(5_333).saturating_sub(took));
    }
    times.sort();
    println!("median {:.2?}, 99 % {:.2?}, longest {:.2?}", times[1_000], times[1_980], times[1_999]);
}

/// The "1" is on the drop, as set with the grid button in mesh-cue
const DROP_BEAT: usize = 64;
const BEAT: usize = 24_000; // 120 BPM

fn deck_with_the_downbeat_on_the_drop() -> Rig {
    let mut rig = Rig::new(false);
    rig.load(0, 120.0, (500 + DROP_BEAT * BEAT) as u64, |_| 0.0);
    rig.send(EngineCommand::SetGlobalBpm(120.0));
    rig.send(EngineCommand::SetHotCue { deck: 0, slot: 0, position: 500 + DROP_BEAT * BEAT });
    // 4 beats
    rig.send(EngineCommand::SetLoopLengthIndex { deck: 0, index: 5 });
    rig.run(1);
    assert_eq!(rig.engine.decks[0].beat_jump_size(), 4);
    rig
}

#[test]
fn beat_jumps_go_back_from_a_downbeat_on_the_drop() {
    let mut rig = deck_with_the_downbeat_on_the_drop();
    let drop = 500 + DROP_BEAT * BEAT;
    rig.send(EngineCommand::HotCuePress { deck: 0, slot: 0 });
    rig.send(EngineCommand::HotCueRelease { deck: 0 });
    rig.run(1);
    rig.send(EngineCommand::Seek { deck: 0, position: drop });
    for jumps in 1..=16 {
        rig.send(EngineCommand::BeatJumpBackward { deck: 0 });
        rig.run(1);
        assert_eq!(rig.position(0), drop - jumps * 4 * BEAT);
    }
    // The start of the track is the end
    rig.send(EngineCommand::BeatJumpBackward { deck: 0 });
    rig.send(EngineCommand::BeatJumpForward { deck: 0 });
    rig.run(1);
    assert_eq!(rig.position(0), 500 + 4 * BEAT);
}

#[test]
fn a_track_begins_in_its_first_bar_wherever_the_downbeat_is() {
    let rig = deck_with_the_downbeat_on_the_drop();
    assert_eq!(rig.position(0), 500);
    assert_eq!(rig.engine.decks[0].cue_point(), 500);

    // Three beats of upbeat
    let mut rig = Rig::new(false);
    rig.load(0, 120.0, (500 + 67 * BEAT) as u64, |_| 0.0);
    rig.run(1);
    assert_eq!(rig.position(0), 500 + 3 * BEAT);
}

#[test]
fn loops_before_the_downbeat_stay_where_they_are() {
    let mut rig = deck_with_the_downbeat_on_the_drop();
    rig.send(EngineCommand::Seek { deck: 0, position: 500 + 10 * BEAT + 3_000 });
    rig.send(EngineCommand::ToggleLoop { deck: 0 });
    rig.run(1);
    assert_eq!(rig.engine.decks[0].loop_bounds(), (500 + 10 * BEAT, 500 + 14 * BEAT));
    rig.send(EngineCommand::BeatJumpBackward { deck: 0 });
    rig.run(1);
    assert_eq!(rig.engine.decks[0].loop_bounds(), (500 + 6 * BEAT, 500 + 10 * BEAT));
}

#[test]
fn a_new_grid_from_the_editor_keeps_its_downbeat() {
    let mut rig = Rig::new(false);
    rig.load(0, 120.0, 0, |_| 0.0);
    let grid = BeatGrid::regenerate((700 + 30 * BEAT) as u64, 120.0, 48_000 * 40);
    rig.send(EngineCommand::SetBeatGrid { deck: 0, grid });
    rig.run(1);
    let loaded = &rig.engine.decks[0].track().unwrap().metadata.beat_grid;
    assert_eq!((loaded.beats[0], loaded.first_beat_sample), (700, Some((700 + 30 * BEAT) as u64)));
}

/// Whatever starts or stops a deck, the UI hears about it. The controller's
/// buttons do not go through the UI.
#[test]
fn the_ui_is_told_when_decks_start_and_stop() {
    for threaded in [false, true] {
        let mut rig = Rig::new(threaded);
        let mut events = rig.engine.take_play_state_receiver().unwrap();
        let mut told = move || {
            if threaded {
                std::thread::sleep(Duration::from_millis(50));
            }
            std::iter::from_fn(|| events.try_recv().ok()).map(|c| (c.deck, c.state)).collect::<Vec<_>>()
        };
        rig.load(1, 174.0, 0, |_| 0.0);
        rig.run(2);
        assert_eq!(told(), []);
        rig.send(EngineCommand::TogglePlay { deck: 1 });
        rig.run(5);
        assert_eq!(told(), [(1, PlayState::Playing)]);
        rig.send(EngineCommand::Seek { deck: 1, position: 300_000 });
        rig.run(5);
        assert_eq!(told(), []);
        rig.send(EngineCommand::TogglePlay { deck: 1 });
        rig.run(2);
        assert_eq!(told(), [(1, PlayState::Stopped)]);
        // The end of the track
        rig.send(EngineCommand::Seek { deck: 1, position: 48_000 * 40 - 2_000 });
        rig.send(EngineCommand::Play { deck: 1 });
        rig.run(60);
        assert_eq!(told(), [(1, PlayState::Playing), (1, PlayState::Stopped)]);
    }
}
