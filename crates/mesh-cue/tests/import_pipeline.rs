//! End-to-end import tests: synthetic stems go through the real batch import
//! (load, sample-rate conversion, headroom gain, Essentia analysis in a
//! subprocess, FLAC export, database) into a throwaway collection, and the
//! stored file and database row are checked against the known input.
//!
//! Run with `cargo test -p mesh-cue --test import_pipeline`.

mod common;

use common::{temp_dir, write_stereo_wav, Pattern, Track};
use mesh_core::audio_file::{AudioFileReader, StemBuffers};
use mesh_core::db::{DatabaseService, Track as DbTrack};
use mesh_cue::batch_import::{run_batch_import, scan_and_group_stems, ImportConfig, ImportProgress};
use mesh_cue::config::{BpmConfig, BpmSource, LoudnessConfig};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

procspawn::enable_test_support!();

const STORED_RATE: u32 = 48000;

/// Write four stems for `name`: drums carry the pattern (scaled by
/// `drum_gain`), vocals a quiet tone plus one-sample markers on every beat
/// (when `markers` is given), bass and other steady tones
fn write_stems(dir: &Path, name: &str, track: &Track, drum_gain: f32, markers: Option<&Track>) {
    let sr = track.sample_rate as f64;
    let drums: Vec<f32> = track.samples.iter().map(|s| s * drum_gain).collect();
    let tone = |freq: f64, level: f32| -> Vec<f32> {
        (0..track.samples.len())
            .map(|i| level * (2.0 * std::f64::consts::PI * freq * i as f64 / sr).sin() as f32)
            .collect()
    };
    let mut vocals = tone(330.0, 0.05);
    if let Some(m) = markers {
        for (v, s) in vocals.iter_mut().zip(&m.samples) {
            *v += s;
        }
    }
    write_stereo_wav(&dir.join(format!("{name}_(Drums).wav")), &drums, track.sample_rate, 0.9);
    write_stereo_wav(&dir.join(format!("{name}_(Bass).wav")), &tone(55.0, 0.2), track.sample_rate, 1.0);
    write_stereo_wav(&dir.join(format!("{name}_(Vocals).wav")), &vocals, track.sample_rate, 1.0);
    write_stereo_wav(&dir.join(format!("{name}_(Other).wav")), &tone(220.0, 0.05), track.sample_rate, -1.0);
}

struct Imported {
    row: DbTrack,
    stems: StemBuffers,
}

/// Import every stem group in `import` into a fresh collection
fn import_all(root: &Path) -> (Arc<DatabaseService>, Vec<String>) {
    let import = root.join("import");
    let collection = root.join("collection");
    std::fs::create_dir_all(&collection).unwrap();
    let db = DatabaseService::new(&collection).unwrap();
    let config = ImportConfig {
        import_folder: import.clone(),
        collection_path: collection,
        db_service: db.clone(),
        bpm_config: BpmConfig { min_tempo: 100, max_tempo: 200, source: BpmSource::Drums },
        loudness_config: LoudnessConfig::default(),
        separation_config: None,
    };
    let groups = scan_and_group_stems(&import).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    run_batch_import(groups, config, tx, Arc::new(AtomicBool::new(false)));
    let mut failures = Vec::new();
    for msg in rx.try_iter() {
        if let ImportProgress::TrackCompleted(r) = msg {
            if !r.success {
                failures.push(format!("{}: {:?}", r.base_name, r.error));
            }
        }
    }
    (db, failures)
}

fn load(root: &Path, db: &DatabaseService, name: &str) -> Imported {
    let path = root.join("collection").join("tracks").join(format!("{name}.flac"));
    let row = db.get_track_by_path(&path.to_string_lossy()).unwrap().expect("track row");
    let stems = AudioFileReader::open(&path).unwrap().read_all_stems().unwrap();
    Imported { row, stems }
}

fn all_stems_peak(stems: &StemBuffers) -> f32 {
    [&stems.vocals, &stems.drums, &stems.bass, &stems.other]
        .iter()
        .flat_map(|s| s.as_slice().iter())
        .fold(0.0f32, |p, s| p.max(s.left.abs()).max(s.right.abs()))
}

/// Index of the largest vocals sample within `range` (the one-sample marker)
fn marker_position(stems: &StemBuffers, range: std::ops::Range<usize>) -> usize {
    let vocals = stems.vocals.as_slice();
    range
        .max_by(|&a, &b| vocals[a].left.abs().total_cmp(&vocals[b].left.abs()))
        .unwrap()
}

/// Loudness of the stored audio, measured the way the analysis does
fn stored_lufs(stems: &StemBuffers) -> (f32, f32) {
    let mono: Vec<f32> = (0..stems.len())
        .map(|i| {
            let m = |s: mesh_core::types::StereoSample| (s.left + s.right) * 0.5;
            m(stems.vocals[i]) + m(stems.drums[i]) + m(stems.bass[i]) + m(stems.other[i])
        })
        .collect();
    let mono44 = mesh_core::audio_file::resample_mono_audio(&mono, STORED_RATE, 44100).unwrap();
    let _guard = common::essentia_lock();
    let r = mesh_cue::analysis::loudness::measure_lufs(&mono44, 44100.0).unwrap();
    (r.drop_lufs, r.integrated_lufs)
}

/// The same music at 44.1 and 48 kHz, drums peaking at +2 dB: both imports
/// must be sample-aligned, the same length, gain-corrected, loudness-correct
/// and beat-gridded on the true beats, and their grids must agree
#[test]
fn stems_at_44k_and_48k_import_identically_and_on_time() {
    let root = temp_dir("import-rates");
    let import = root.join("import");
    std::fs::create_dir_all(&import).unwrap();
    let secs = 30.0;
    let first = 0.5;
    for (name, rate) in [("rate44", 44100), ("rate48", 48000)] {
        let track = Track::render(&Pattern::house(), 124.0, rate, secs, first, false);
        let markers = Track::render(&Pattern::markers(), 124.0, rate, secs, first, false);
        // Scale so the drums peak 2 dB above full scale
        let peak = track.samples.iter().fold(0.0f32, |p, s| p.max(s.abs()));
        write_stems(&import, name, &track, 1.2589 / peak, Some(&markers));
    }

    let (db, failures) = import_all(&root);
    assert!(failures.is_empty(), "imports failed: {failures:?}");

    let mut first_beats = Vec::new();
    for name in ["rate44", "rate48"] {
        let t = load(&root, &db, name);
        // The audio is the expected length. Export pads the file with silence
        // to a whole FLAC block (flacenc workaround), at most one block.
        let expected_len = (secs * STORED_RATE as f64) as usize;
        assert!(
            t.stems.len() >= expected_len && t.stems.len() < expected_len + 4096,
            "{name}: stored length {} for {} samples of audio",
            t.stems.len(),
            expected_len
        );
        let tail_peak = all_stems_peak_from(&t.stems, expected_len);
        assert_eq!(tail_peak, 0.0, "{name}: padding is not silent");
        assert!(t.row.duration_seconds - secs < 0.001, "{name}: duration {}", t.row.duration_seconds);

        // One-sample marker on the first beat lands on the exact sample
        let truth = (first * STORED_RATE as f64) as usize;
        let marker = marker_position(&t.stems, truth - 200..truth + 200);
        assert!(marker.abs_diff(truth) <= 1, "{name}: marker at {marker}, expected {truth}");

        // Drums were +2 dB over: the common gain brings the peak to full scale
        let peak = all_stems_peak(&t.stems);
        assert!(peak <= 1.0 && peak > 0.97, "{name}: stored peak {peak}");

        // Stored loudness matches the stored audio
        let (drop, integrated) = stored_lufs(&t.stems);
        let db_drop = t.row.lufs.unwrap();
        let db_int = t.row.integrated_lufs.unwrap();
        assert!((drop - db_drop).abs() < 0.1, "{name}: drop LUFS db {db_drop} vs stored audio {drop}");
        assert!((integrated - db_int).abs() < 0.1, "{name}: integrated LUFS db {db_int} vs stored audio {integrated}");

        // Tempo and grid on the true beats
        assert_eq!(t.row.bpm, Some(124.0), "{name}: bpm");
        let beat = 60.0 / 124.0 * STORED_RATE as f64;
        let mut err = (t.row.first_beat_sample as f64 - truth as f64).rem_euclid(beat);
        if err > beat / 2.0 {
            err -= beat;
        }
        let err_ms = err / STORED_RATE as f64 * 1000.0;
        assert!(err_ms.abs() <= 0.5, "{name}: grid {err_ms:+.2} ms from the beat");
        println!("{name}: grid {err_ms:+.3} ms, peak {peak:.4}, LUFS {db_drop:.2}/{db_int:.2}");
        first_beats.push(err_ms);
    }
    assert!((first_beats[0] - first_beats[1]).abs() <= 0.5, "grids differ: {first_beats:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// A fractional tempo is stored as it is and the grid does not drift
#[test]
fn fractional_tempo_import_keeps_its_tempo() {
    let root = temp_dir("import-fractional");
    let import = root.join("import");
    std::fs::create_dir_all(&import).unwrap();
    let track = Track::render(&Pattern::techno(), 126.4, 44100, 40.0, 0.25, false);
    write_stems(&import, "frac", &track, 1.0, None);

    let (db, failures) = import_all(&root);
    assert!(failures.is_empty(), "imports failed: {failures:?}");
    let t = load(&root, &db, "frac");
    let bpm = t.row.bpm.unwrap();
    assert!((bpm - 126.4).abs() < 0.002, "stored bpm {bpm}");

    // Last beat of a grid generated from the stored row is still on the beat
    let grid = mesh_core::audio_file::BeatGrid::regenerate(t.row.first_beat_sample as u64, bpm, t.stems.len() as u64);
    let last = *grid.beats.last().unwrap();
    let err = track.phase_error_ms(last, STORED_RATE);
    assert!(err.abs() <= 0.5, "last beat {err:+.2} ms off after 40 s");
    let _ = std::fs::remove_dir_all(&root);
}

/// Stems that do not match fail with a message, and nothing is stored
#[test]
fn mismatched_stems_are_rejected() {
    let root = temp_dir("import-mismatch");
    let import = root.join("import");
    std::fs::create_dir_all(&import).unwrap();
    let a = Track::render(&Pattern::clicks(), 125.0, 44100, 10.0, 0.5, false);
    let b = Track::render(&Pattern::clicks(), 125.0, 48000, 10.0, 0.5, false);
    write_stereo_wav(&import.join("mixed_(Drums).wav"), &a.samples, 44100, 1.0);
    write_stereo_wav(&import.join("mixed_(Bass).wav"), &b.samples, 48000, 1.0);
    write_stereo_wav(&import.join("mixed_(Vocals).wav"), &a.samples, 44100, 1.0);
    write_stereo_wav(&import.join("mixed_(Other).wav"), &a.samples, 44100, 1.0);

    let (db, failures) = import_all(&root);
    assert_eq!(failures.len(), 1, "expected one failure, got {failures:?}");
    assert!(failures[0].contains("sample rates"), "{}", failures[0]);
    assert!(db.get_all_tracks().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

/// Highest absolute sample over all stems from frame `from` on
fn all_stems_peak_from(stems: &StemBuffers, from: usize) -> f32 {
    [&stems.vocals, &stems.drums, &stems.bass, &stems.other]
        .iter()
        .flat_map(|s| s.as_slice()[from.min(s.len())..].iter())
        .fold(0.0f32, |p, s| p.max(s.left.abs()).max(s.right.abs()))
}
