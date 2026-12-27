//! Beat-grid accuracy on synthetic tracks with known beat positions
//!
//! Runs mesh-cue's real analysis chain (Essentia BPM + onsets, tempo
//! refinement, grid phase search, attack refinement) on rendered drum
//! patterns and checks tempo, phase and drift at every sub-frame offset of
//! the first beat. Run with `cargo test -p mesh-cue --test beat_grid`.

mod common;

use common::{essentia_lock, Pattern, Track};
use mesh_cue::analysis::{analyse_beat_grid, detect_bpm, detect_onset_function};
use mesh_cue::config::BpmConfig;

/// Run the analysis chain the import uses on 44.1 kHz mono audio.
/// Returns (grid bpm, grid at 48 kHz).
fn analyse(track: &Track, config: &BpmConfig) -> (f64, Vec<u64>) {
    assert_eq!(track.sample_rate, 44100);
    let _guard = essentia_lock();
    let bpm = detect_bpm(&track.samples, config).unwrap();
    let odf = detect_onset_function(&track.samples).unwrap();
    let duration_48k = (track.samples.len() as f64 * 48000.0 / 44100.0) as u64;
    let grid = analyse_beat_grid(bpm.bpm, &bpm.beat_ticks, &track.samples, duration_48k, Some(&odf));
    (grid.bpm, grid.beats)
}

/// Sweep the first beat across one ODF frame (11.6 ms) in 8 steps and check
/// tempo, phase of the first beat and phase of the last beat (drift)
fn check_with(pattern: Pattern, bpm: f64, config: BpmConfig, tolerance_ms: f64) {
    let mut report = Vec::new();
    let mut worst = 0.0f64;
    for step in 0..8 {
        let first = 0.5 + step as f64 * 0.001_451;
        let track = Track::render(&pattern, bpm, 44100, 40.0, first, false);
        let (detected, grid) = analyse(&track, &config);
        let start = track.phase_error_ms(grid[0], 48000);
        let end = track.phase_error_ms(*grid.last().unwrap(), 48000);
        report.push(format!("{detected:.3} BPM {start:+.2}/{end:+.2} ms"));
        assert!(
            (detected - bpm).abs() < 0.005,
            "{} at {bpm} BPM: grid tempo {detected} (offset step {step})\n{}",
            pattern.name,
            report.join("\n")
        );
        worst = worst.max(start.abs()).max(end.abs());
    }
    println!("{} @ {bpm}: {}", pattern.name, report.join(" | "));
    assert!(
        worst <= tolerance_ms,
        "{} at {bpm} BPM: worst phase error {worst:.2} ms > {tolerance_ms} ms\n{}",
        pattern.name,
        report.join("\n")
    );
}

fn check(pattern: Pattern, bpm: f64, tolerance_ms: f64) {
    check_with(pattern, bpm, BpmConfig::default(), tolerance_ms);
}

#[test]
fn clicks_grid_is_on_the_beat_at_every_sub_frame_offset() {
    check(Pattern::clicks(), 125.0, 0.5);
}

#[test]
fn techno_with_offbeat_hats_and_bass() {
    check(Pattern::techno(), 128.0, 0.5);
}

#[test]
fn house_with_claps() {
    check(Pattern::house(), 124.0, 0.5);
}

#[test]
fn psytrance_bass_between_kicks() {
    check(Pattern::psytrance(), 145.0, 0.5);
}

#[test]
fn dnb_two_step_in_dnb_range() {
    let config = BpmConfig { min_tempo: 160, max_tempo: 190, ..BpmConfig::default() };
    check_with(Pattern::dnb(), 174.0, config, 0.5);
}

#[test]
fn fractional_tempo_does_not_drift() {
    // 122.4 BPM must stay 122.4 (not 122): the last beat after 40 s checks drift
    check(Pattern::house(), 122.4, 0.5);
}

#[test]
fn soft_kick_with_loud_offbeat_hats_stays_on_the_kick() {
    check(Pattern::soft_kick_offbeat_hats(), 125.0, 1.0);
}
