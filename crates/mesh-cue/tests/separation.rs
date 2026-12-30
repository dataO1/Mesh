//! Stem separation end-to-end tests. These need the separation engine (the
//! development shell has it, MESH_STEMS_DIR) and model downloads or a GPU, so
//! they are ignored by default:
//!
//! ```text
//! cargo test -p mesh-cue --test separation -- --ignored
//! # High quality against the reference clip (needs a graphics card):
//! MESH_SW_REFERENCE_DIR=/path/to/sw-reference-audio cargo test -p mesh-cue \
//!     --test separation high_quality -- --ignored
//! ```

mod common;

use common::{temp_dir, write_stereo_wav, Pattern, Track};
use mesh_core::db::DatabaseService;
use mesh_cue::batch_import::{run_batch_import_mixed, scan_mixed_audio_files, ImportConfig, ImportProgress};
use mesh_cue::config::{BpmConfig, BpmSource, LoudnessConfig};
use mesh_cue::separation::{SeparationConfig, SeparationService};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

procspawn::enable_test_support!();

/// SNR in dB of `actual` against `expected`
fn snr_db(expected: &[f32], actual: &[f32]) -> f64 {
    let signal: f64 = expected.iter().map(|&x| (x as f64).powi(2)).sum();
    let noise: f64 = expected.iter().zip(actual).map(|(&e, &a)| ((a - e) as f64).powi(2)).sum();
    10.0 * (signal / noise.max(1e-300)).log10()
}

fn read_wav(path: &std::path::Path) -> Vec<f32> {
    hound::WavReader::open(path).unwrap().samples::<f32>().map(|s| s.unwrap()).collect()
}

/// High quality (BS-Roformer SW) against the reference clip made with the
/// original ONNX file and UVR 6's chunk loop. About 40 dB or more is correct.
#[test]
#[ignore = "needs a graphics card, the High quality model and MESH_SW_REFERENCE_DIR"]
fn high_quality_matches_reference() {
    let dir = std::path::PathBuf::from(
        std::env::var("MESH_SW_REFERENCE_DIR").expect("set MESH_SW_REFERENCE_DIR"),
    );
    let config = SeparationConfig { splitter: "bs-roformer-sw".into(), ..SeparationConfig::default() };
    let mut service = SeparationService::with_config(config).unwrap();
    let stems = service.separate(dir.join("mix.wav"), None, None).unwrap();
    for (name, out, min_db) in [
        ("drums", &stems.drums, 40.0),
        ("bass", &stems.bass, 40.0),
        ("vocals", &stems.vocals, 35.0), // quiet in this clip
        ("other", &stems.other, 40.0),
    ] {
        let expected = read_wav(&dir.join(format!("expected_{name}.wav")));
        assert_eq!(expected.len(), out.len(), "{name}: length");
        let snr = snr_db(&expected, out);
        println!("{name}: {snr:.1} dB");
        assert!(snr >= min_db, "{name}: {snr:.1} dB < {min_db} dB");
    }
}

/// Normal separation is deterministic on the CPU (same input, same output)
#[test]
#[ignore = "downloads the htdemucs model on first run"]
fn normal_separation_is_deterministic() {
    let dir = temp_dir("sep-determinism");
    let track = Track::render(&Pattern::techno(), 128.0, 44100, 12.0, 0.3, false);
    let path = dir.join("mix.wav");
    write_stereo_wav(&path, &track.samples, 44100, 0.8);
    let config = SeparationConfig { use_gpu: false, ..SeparationConfig::default() };
    let mut a = SeparationService::with_config(config.clone()).unwrap();
    let mut b = SeparationService::with_config(config).unwrap();
    let first = a.separate(&path, None, None).unwrap();
    let second = b.separate(&path, None, None).unwrap();
    assert_eq!(first.drums, second.drums);
    assert_eq!(first.other, second.other);
    assert_eq!(first.samples_per_channel(), track.samples.len());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A mixed 48 kHz file goes through Normal separation and the shared import:
/// stored, gridded on the beat, at the right tempo
#[test]
#[ignore = "downloads the htdemucs model on first run, takes minutes on CPU"]
fn mixed_file_import_with_normal() {
    let root = temp_dir("sep-import");
    let import = root.join("import");
    let collection = root.join("collection");
    std::fs::create_dir_all(&import).unwrap();
    std::fs::create_dir_all(&collection).unwrap();
    let track = Track::render(&Pattern::house(), 124.0, 48000, 30.0, 0.5, false);
    write_stereo_wav(&import.join("mixed house.wav"), &track.samples, 48000, 0.9);

    let db = DatabaseService::new(&collection).unwrap();
    let config = ImportConfig {
        import_folder: import.clone(),
        collection_path: collection.clone(),
        db_service: db.clone(),
        bpm_config: BpmConfig { min_tempo: 100, max_tempo: 200, source: BpmSource::Drums },
        loudness_config: LoudnessConfig::default(),
        separation_config: Some(SeparationConfig { use_gpu: false, ..SeparationConfig::default() }),
    };
    let files = scan_mixed_audio_files(&import).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    run_batch_import_mixed(files, config, tx, Arc::new(AtomicBool::new(false)));
    for msg in rx.try_iter() {
        if let ImportProgress::TrackCompleted(r) = msg {
            assert!(r.success, "import failed: {:?}", r.error);
        }
    }

    let path = collection.join("tracks").join("mixed house.flac");
    let row = db.get_track_by_path(&path.to_string_lossy()).unwrap().expect("track row");
    assert_eq!(row.bpm, Some(124.0));
    let err = track.phase_error_ms(row.first_beat_sample as u64, 48000);
    println!("grid {err:+.2} ms");
    assert!(err.abs() <= 1.0, "grid {err:+.2} ms from the beat");
    let _ = std::fs::remove_dir_all(&root);
}
