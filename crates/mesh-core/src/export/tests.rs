//! Whole exports from one folder to another
//!
//! Most of these are about one rule: an export is only reported as complete
//! if a player finds everything on the stick.

use super::*;
use crate::db::{CuePoint, Playlist, SavedLoop, StemLink, TrackPlayRecord};
use crate::usb::durable::faults;
use crate::usb::sync::{build_sync_plan, scan_local_collection, scan_usb_collection};
use std::fs;

/// A local collection and a stick
struct Setup {
    db: Arc<DatabaseService>,
    local: tempfile::TempDir,
    stick: tempfile::TempDir,
}

/// Last message and how many tracks were copied and updated
struct Outcome {
    messages: Vec<ExportProgress>,
}

impl Outcome {
    fn last(&self) -> &ExportProgress {
        self.messages.last().unwrap()
    }

    /// (copied, updated, problems) of a complete export
    fn complete(&self) -> (usize, usize, Vec<(String, String)>) {
        match self.last() {
            ExportProgress::Complete { tracks_exported, tracks_updated, failed_files, .. } => {
                (*tracks_exported, *tracks_updated, failed_files.clone())
            }
            other => panic!("not complete: {other:?}"),
        }
    }

    fn error(&self) -> String {
        match self.last() {
            ExportProgress::Failed(e) => e.to_string(),
            other => panic!("should have failed: {other:?}"),
        }
    }
}

const TRACKS: [&str; 5] = ["Ä - Öl.flac", "b.flac", "c.flac", "d.wav", "e.flac"];

impl Setup {
    /// Five tracks with everything a track can have. Playlist "Set" has the
    /// first four in reverse, "Set/Late" the last two, "Set/Late/Encore" one.
    fn new() -> Self {
        let _ = env_logger::builder().is_test(true).try_init();
        let (local, stick) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let db = DatabaseService::new(local.path()).unwrap();
        fs::create_dir(local.path().join("tracks")).unwrap();
        fs::create_dir(stick.path().join("tracks")).unwrap();
        let setup = Self { db, local, stick };
        for (i, name) in TRACKS.iter().enumerate() {
            setup.add_track(name, i);
        }
        // To a track that comes later and one that comes earlier
        for (from, to) in [(0, 4), (3, 1)] {
            let link = StemLink { track_id: setup.id(TRACKS[from]), stem_index: 1, source_track_id: setup.id(TRACKS[to]), source_stem: 2 };
            setup.db.save_stem_link(&link).unwrap();
        }
        setup.set_playlists(&[
            (1, None, "Set", 3, &[3, 2, 1, 0]),
            (2, Some(1), "Late", 1, &[4, 3]),
            (3, Some(2), "Encore", 0, &[0]),
        ]);
        setup
    }

    fn add_track(&self, name: &str, i: usize) {
        let path = self.path(name);
        fs::write(&path, vec![i as u8; 1000 + i]).unwrap();
        let mut track = Track::new(path, format!("Title {i}"));
        track.artist = Some("Artist".to_string());
        track.bpm = Some(174.0 + i as f64 / 3.0);
        track.key = Some("Fm".to_string());
        track.lufs = Some(-9.1 - i as f32 / 7.0);
        track.first_beat_sample = 100 + i as i64;
        track.duration_seconds = 60.5;
        track.cue_points = vec![CuePoint { track_id: 0, index: 2, sample_position: 5000, label: None, color: Some("#fff".into()) }];
        track.saved_loops = vec![SavedLoop { track_id: 0, index: 0, start_sample: 1, end_sample: 9, label: Some("Loop".into()), color: None }];
        let id = self.db.save_track(&track).unwrap();
        self.db.add_tag(id, "Techno", Some("#123456")).unwrap();
        self.db.store_ml_embedding(id, &vec![0.1 + i as f32; 512]).unwrap();
        self.db.store_pca_embedding(id, &[0.3, i as f32]).unwrap();
        self.db.store_stem_energy(id, 0.1, 0.2, 0.3, i as f32).unwrap();
        self.db.store_intensity_score(id, 0.7, "V1").unwrap();
    }

    fn path(&self, name: &str) -> PathBuf {
        self.local.path().join("tracks").join(name)
    }

    fn id(&self, name: &str) -> i64 {
        self.track(name).id.unwrap()
    }

    fn track(&self, name: &str) -> Track {
        self.db.get_track_by_path(self.path(name).to_str().unwrap()).unwrap().unwrap()
    }

    fn set_playlists(&self, playlists: &[(i64, Option<i64>, &str, i32, &[usize])]) {
        let playlists: Vec<_> = playlists.iter().map(|(id, parent_id, name, sort_order, tracks)| {
            let playlist = Playlist { id: *id, parent_id: *parent_id, name: name.to_string(), sort_order: *sort_order };
            (playlist, tracks.iter().map(|&t| self.id(TRACKS[t])).collect())
        }).collect();
        self.db.replace_all_playlists(&playlists).unwrap();
    }

    fn on_stick(&self, name: &str) -> PathBuf {
        self.stick.path().join(name)
    }

    fn plan(&self, playlists: &[&str]) -> SyncPlan {
        let names: Vec<String> = playlists.iter().map(|p| p.to_string()).collect();
        let local = scan_local_collection(&self.db, &names, None).unwrap();
        build_sync_plan(&local, &scan_usb_collection(self.stick.path(), None).unwrap())
    }

    fn run(&self, plan: SyncPlan, change: impl FnOnce(&mut ExportRequest), cancel: bool) -> Outcome {
        let mut request = ExportRequest {
            plan,
            local_db: self.db.clone(),
            usb_root: self.stick.path().to_path_buf(),
            config: None,
            available_bytes: None,
        };
        change(&mut request);
        let messages: Vec<_> = start_export(request, Arc::new(AtomicBool::new(cancel))).iter().collect();
        assert!(messages.last().unwrap().is_terminal());
        assert_eq!(messages.iter().filter(|m| m.is_terminal()).count(), 1);
        Outcome { messages }
    }

    fn export(&self) -> Outcome {
        self.run(self.plan(&["Set"]), |_| {}, false)
    }

    /// What a player sees: opens the file on the stick itself.
    /// "Playlist: title title", sorted.
    fn playlists_on_stick(&self) -> Vec<String> {
        let copy = tempfile::tempdir().unwrap();
        fs::copy(self.on_stick("mesh.db"), copy.path().join("mesh.db")).unwrap();
        let db = DatabaseService::new(copy.path()).unwrap();
        fn walk(db: &DatabaseService, parent: Option<(i64, String)>, out: &mut Vec<String>) {
            let playlists = match &parent {
                Some((id, _)) => db.get_child_playlists(*id).unwrap(),
                None => db.get_root_playlists().unwrap(),
            };
            for p in playlists {
                let name = match &parent {
                    Some((_, parent)) => format!("{parent}/{}", p.name),
                    None => p.name.clone(),
                };
                let titles: Vec<_> = db.get_playlist_tracks(p.id).unwrap().iter().map(|t| t.title.clone()).collect();
                out.push(format!("{name}: {}", titles.join(" ")).replace("Title ", ""));
                walk(db, Some((p.id, name)), out);
            }
        }
        let mut out = Vec::new();
        walk(&db, None, &mut out);
        out.sort();
        out
    }

    fn database_on_stick(&self) -> Vec<u8> {
        fs::read(self.on_stick("mesh.db")).unwrap()
    }

    /// The stick is exactly as it should be, and nothing is left to do
    fn assert_up_to_date(&self) {
        let plan = self.plan(&["Set"]);
        assert!(plan.is_empty(), "{plan:?}");
        for file in fs::read_dir(self.stick.path()).unwrap().chain(fs::read_dir(self.on_stick("tracks")).unwrap()) {
            let name = file.unwrap().file_name().into_string().unwrap();
            assert!(!name.ends_with(PART_SUFFIX) && !name.contains("mesh.db-") && !name.starts_with(".mesh"), "{name}");
        }
    }
}

const EXPECTED: [&str; 3] = ["Set/Late/Encore: 0", "Set/Late: 4 3", "Set: 3 2 1 0"];

impl Drop for Setup {
    fn drop(&mut self) {
        faults::repair(self.stick.path());
    }
}

#[test]
fn a_new_stick_gets_everything() {
    let s = Setup::new();
    assert_eq!(s.export().complete(), (5, 0, vec![]));
    assert_eq!(s.playlists_on_stick(), EXPECTED);
    for name in TRACKS {
        assert_eq!(fs::read(s.path(name)).unwrap(), fs::read(s.on_stick("tracks").join(name)).unwrap());
    }

    // Every bit of metadata, read from the stick itself
    let stick = DatabaseService::new(s.stick.path()).unwrap();
    for (i, name) in TRACKS.iter().enumerate() {
        let (ours, theirs) = (s.track(name), stick.get_track_by_path(&format!("tracks/{name}")).unwrap().unwrap());
        assert_eq!((&ours.title, &ours.artist, ours.bpm, &ours.key, ours.lufs), (&theirs.title, &theirs.artist, theirs.bpm, &theirs.key, theirs.lufs));
        assert_eq!(theirs.first_beat_sample, 100 + i as i64);
        assert_eq!(theirs.cue_points[0].color.as_deref(), Some("#fff"));
        assert_eq!(theirs.saved_loops[0].end_sample, 9);
        let id = theirs.id.unwrap();
        assert_eq!(stick.get_tags(id).unwrap(), [("Techno".to_string(), Some("#123456".to_string()))]);
        assert_eq!(stick.get_ml_embedding_raw(id).unwrap().unwrap()[0], 0.1 + i as f32);
        assert_eq!(stick.get_pca_embedding_raw(id).unwrap().unwrap(), [0.3, i as f32]);
        assert_eq!(stick.get_stem_energy(id).unwrap().unwrap().3, i as f32);
        assert_eq!(stick.get_intensity_score(id).unwrap().unwrap(), (0.7, "V1".to_string()));
    }
    // Stem links work, whichever of the two tracks was written first
    for (from, to) in [(0, 4), (3, 1)] {
        let links = stick.get_track_by_path(&format!("tracks/{}", TRACKS[from])).unwrap().unwrap().stem_links;
        let target = stick.get_track_by_path(&format!("tracks/{}", TRACKS[to])).unwrap().unwrap();
        assert_eq!((links.len(), Some(links[0].source_track_id), links[0].source_stem), (1, target.id, 2));
    }
    drop(stick);
    s.assert_up_to_date();
}

/// What happened on 31 December 2026: all tracks were on the stick, but its
/// database had never arrived. A player then made an empty one.
#[test]
fn a_stick_that_lost_its_database_is_repaired_without_copying_tracks() {
    for lost in ["gone", "empty database", "empty file"] {
        let s = Setup::new();
        s.export().complete();
        fs::remove_file(s.on_stick("mesh.db")).unwrap();
        match lost {
            "empty database" => drop(DatabaseService::new(s.stick.path()).unwrap()),
            "empty file" => fs::write(s.on_stick("mesh.db"), "").unwrap(),
            _ => {}
        }
        let plan = s.plan(&["Set"]);
        assert_eq!((plan.tracks_to_copy.len(), plan.tracks_to_update.len()), (0, 5), "{lost}");
        assert_eq!(s.export().complete(), (0, 5, vec![]), "{lost}");
        assert_eq!(s.playlists_on_stick(), EXPECTED, "{lost}");
        s.assert_up_to_date();
    }
}

#[test]
fn a_damaged_database_is_replaced() {
    for damage in ["other content", "cut off", "overwritten"] {
        let s = Setup::new();
        s.export().complete();
        let mut content = s.database_on_stick();
        match damage {
            "other content" => content = b"this is no database at all".repeat(1000),
            "cut off" => content.truncate(28672),
            _ => content[4096..].fill(0xa5),
        }
        fs::write(s.on_stick("mesh.db"), &content).unwrap();
        assert!(s.plan(&["Set"]).rebuild_database, "{damage}");
        assert_eq!(s.export().complete(), (0, 5, vec![]), "{damage}");
        assert_eq!(s.playlists_on_stick(), EXPECTED, "{damage}");
        assert_eq!(fs::read(s.on_stick("mesh.db.broken")).unwrap(), content, "the old one is kept");
        s.assert_up_to_date();
    }
}

#[test]
fn everything_is_flushed_before_the_export_is_complete() {
    let s = Setup::new();
    s.export().complete();
    let steps = faults::steps(s.stick.path());
    let position = |step: &str| steps.iter().position(|s| s == step).unwrap_or_else(|| panic!("no {step} in {steps:?}"));
    for name in TRACKS {
        assert!(position(&format!("sync tracks/{name}.part")) < position(&format!("rename tracks/{name}")));
        assert!(position(&format!("rename tracks/{name}")) < position("sync mesh.db.part"));
    }
    assert!(position("sync mesh.db.part") < position("rename mesh.db"));
    assert!(position("rename mesh.db") < position("flush"));
    // Nothing is written after the flush, except for the check itself
    assert!(steps[position("flush") + 1..].iter().all(|s| s.starts_with("probe")), "{steps:?}");
}

#[test]
fn an_error_writing_the_database_is_never_a_success() {
    for (step, path) in [("sync", "mesh.db.part"), ("rename", "mesh.db"), ("flush", "")] {
        let s = Setup::new();
        s.export().complete();
        let before = s.database_on_stick();
        s.set_playlists(&[(1, None, "Set", 0, &[0])]);
        faults::fail(step, if path.is_empty() { s.stick.path().into() } else { s.on_stick(path) });

        assert!(s.export().error().contains("Input/output error"), "{step}");
        if step != "flush" {
            assert!(s.database_on_stick() == before, "{step}: the old database is untouched");
            assert!(TRACKS.iter().all(|t| s.on_stick("tracks").join(t).exists()), "{step}: and so are its tracks");
        }
        // The next export works
        faults::repair(s.stick.path());
        s.export().complete();
        assert_eq!(s.playlists_on_stick(), ["Set: 0"]);
        s.assert_up_to_date();
    }
}

#[test]
fn a_track_that_fails_is_reported_and_left_out() {
    let s = Setup::new();
    faults::fail("sync", s.on_stick("tracks").join("c.flac.part"));
    let (copied, _, failed) = s.export().complete();
    assert_eq!((copied, failed.len()), (4, 1));
    assert_eq!(failed[0].0, "c.flac");
    assert_eq!(s.playlists_on_stick(), ["Set/Late/Encore: 0", "Set/Late: 4 3", "Set: 3 1 0"]);
    assert!(!s.on_stick("tracks/c.flac").exists());

    // It is tried again, and only this one
    faults::repair(s.stick.path());
    assert_eq!(s.export().complete().0, 1);
    assert_eq!(s.playlists_on_stick(), EXPECTED);
    s.assert_up_to_date();
}

#[test]
fn a_stick_that_goes_away_stops_the_export() {
    let s = Setup::new();
    faults::fail("sync", s.on_stick("tracks").join("b.flac.part"));
    // Works when the export starts, but not after the first error
    faults::fail_after(1, "probe", s.on_stick(".mesh-write-check"));
    let outcome = s.export();
    assert!(outcome.error().contains("cannot be written"));
    let started = outcome.messages.iter().filter(|m| matches!(m, ExportProgress::TrackStarted { .. })).count();
    assert_eq!(started, 1, "the other tracks are not tried");
    assert!(!s.on_stick("mesh.db").exists());
}

#[test]
fn a_missing_stick_is_an_error() {
    let s = Setup::new();
    let outcome = s.run(s.plan(&["Set"]), |r| r.usb_root = "/nowhere/mesh-collection".into(), false);
    outcome.error();
    assert!(!Path::new("/nowhere").exists());
}

#[test]
fn cancelling_leaves_the_stick_as_it_was() {
    let s = Setup::new();
    s.export().complete();
    let before = s.database_on_stick();
    s.set_playlists(&[(1, None, "Set", 0, &[0])]);
    let outcome = s.run(s.plan(&["Set"]), |_| {}, true);
    assert!(matches!(outcome.last(), ExportProgress::Cancelled));
    assert!(s.database_on_stick() == before);
    assert!(TRACKS.iter().all(|t| s.on_stick("tracks").join(t).exists()));
}

#[test]
fn space_is_checked_before_anything_is_copied() {
    let s = Setup::new();
    let plan = s.plan(&["Set"]);
    let database = fs::metadata(s.local.path().join("mesh.db")).unwrap().len();
    let needed = plan.total_bytes + database;
    let outcome = s.run(plan.clone(), |r| r.available_bytes = Some(needed - 1), false);
    assert!(matches!(outcome.last(), ExportProgress::Failed(UsbError::InsufficientSpace { .. })), "{:?}", outcome.last());
    assert_eq!(fs::read_dir(s.on_stick("tracks")).unwrap().count(), 0);
    s.run(plan, |r| r.available_bytes = Some(needed), false).complete();
}

#[test]
fn every_change_of_a_track_reaches_the_stick() {
    let changes: [(&str, fn(&Setup, &mut Track)); 16] = [
        ("title", |_, t| t.title = "New".into()),
        ("artist", |_, t| t.artist = None),
        ("grid", |_, t| t.first_beat_sample += 1),
        ("bpm", |_, t| t.bpm = Some(170.0)),
        ("key", |_, t| t.key = Some("E".into())),
        ("loudness", |_, t| t.lufs = Some(-7.0)),
        ("integrated loudness", |_, t| t.integrated_lufs = Some(-7.0)),
        ("drop", |_, t| t.drop_marker = Some(77)),
        ("cue position", |_, t| t.cue_points[0].sample_position += 1),
        ("cue color", |_, t| t.cue_points[0].color = None),
        ("loop", |_, t| t.saved_loops.clear()),
        ("tag", |s, t| s.db.add_tag(t.id.unwrap(), "Dark", None).unwrap()),
        ("embedding", |s, t| s.db.store_ml_embedding(t.id.unwrap(), &[0.5; 512]).unwrap()),
        ("similarity index", |s, t| s.db.store_pca_embedding(t.id.unwrap(), &[0.5, 0.5]).unwrap()),
        ("stem energy", |s, t| s.db.store_stem_energy(t.id.unwrap(), 0.5, 0.5, 0.5, 0.5).unwrap()),
        ("intensity", |s, t| s.db.store_intensity_score(t.id.unwrap(), 0.2, "V1").unwrap()),
    ];
    let s = Setup::new();
    s.export().complete();
    for (what, change) in changes {
        let mut track = s.track("b.flac");
        change(&s, &mut track);
        s.db.save_track(&track).unwrap();
        let plan = s.plan(&["Set"]);
        assert_eq!(plan.tracks_to_update, [s.path("b.flac")], "{what}");
        assert_eq!(s.export().complete(), (0, 1, vec![]), "{what}");
        s.assert_up_to_date();
    }
}

#[test]
fn every_change_of_a_playlist_reaches_the_stick() {
    let s = Setup::new();
    let changes: [(&str, &[(i64, Option<i64>, &str, i32, &[usize])], &[&str]); 6] = [
        ("other order", &[(1, None, "Set", 0, &[0, 1, 2, 3, 4])], &["Set: 0 1 2 3 4"]),
        ("renamed child", &[(1, None, "Set", 0, &[0]), (2, Some(1), "Early", 0, &[1, 2, 3, 4])], &["Set/Early: 1 2 3 4", "Set: 0"]),
        ("moved below", &[(1, None, "Set", 0, &[0]), (3, Some(1), "Encore", 0, &[]), (2, Some(3), "Early", 0, &[1, 2, 3, 4])],
            &["Set/Encore/Early: 1 2 3 4", "Set/Encore: ", "Set: 0"]),
        ("child with the parent's name", &[(1, None, "Set", 0, &[0]), (2, Some(1), "Set", 0, &[1, 2, 3, 4])], &["Set/Set: 1 2 3 4", "Set: 0"]),
        ("new position", &[(1, None, "Set", 9, &[0]), (2, Some(1), "Set", 5, &[1, 2, 3, 4])], &["Set/Set: 1 2 3 4", "Set: 0"]),
        ("empty", &[(1, None, "Set", 0, &[])], &["Set: "]),
    ];
    s.export().complete();
    for (what, playlists, expected) in changes {
        s.set_playlists(playlists);
        assert!(s.plan(&["Set"]).playlists_changed, "{what}");
        let (copied, _, failed) = s.export().complete();
        assert_eq!((copied, failed), (0, vec![]), "{what}");
        assert_eq!(s.playlists_on_stick(), expected, "{what}");
        s.assert_up_to_date();
    }
}

#[test]
fn a_child_can_be_exported_without_its_parent() {
    let s = Setup::new();
    s.run(s.plan(&["Set/Late"]), |_| {}, false).complete();
    assert_eq!(s.playlists_on_stick(), ["Late/Encore: 0", "Late: 4 3"]);
    assert!(s.plan(&["Set/Late"]).is_empty());
}

#[test]
fn tracks_that_are_no_longer_needed_are_deleted_last() {
    let s = Setup::new();
    s.export().complete();
    s.set_playlists(&[(1, None, "Set", 0, &[1, 2])]);
    s.export().complete();
    let mut files: Vec<_> = fs::read_dir(s.on_stick("tracks")).unwrap().map(|f| f.unwrap().file_name()).collect();
    files.sort();
    assert_eq!(files, ["b.flac", "c.flac"]);
    assert_eq!(DatabaseService::new(s.stick.path()).unwrap().track_count().unwrap(), 2);
}

#[test]
fn the_play_history_on_the_stick_survives() {
    let s = Setup::new();
    s.export().complete();
    let stick = DatabaseService::new(s.stick.path()).unwrap();
    stick.create_session(42).unwrap();
    stick.insert_track_play(&TrackPlayRecord {
        session_id: 42,
        loaded_at: 43,
        track_path: "tracks/b.flac".into(),
        track_name: "b".into(),
        track_id: None,
        deck_index: 0,
        load_source: "browser".into(),
        suggestion_score: None,
        suggestion_tags_json: None,
        suggestion_energy_dir: None,
    }).unwrap();
    stick.update_play_started(42, 43, 44, 0, None).unwrap();
    assert!(stick.get_session_played_paths(42).unwrap().contains("tracks/b.flac"), "before the export");
    drop(stick);
    s.set_playlists(&[(1, None, "Set", 0, &[0])]);
    s.export().complete();
    let stick = DatabaseService::new(s.stick.path()).unwrap();
    assert!(stick.get_session_played_paths(42).unwrap().contains("tracks/b.flac"));
}

#[test]
fn a_missing_local_file_does_not_stop_the_others() {
    let s = Setup::new();
    s.export().complete();
    fs::remove_file(s.path("b.flac")).unwrap();
    s.set_playlists(&[(1, None, "Set", 0, &[1, 2])]);
    let (_, _, failed) = s.export().complete();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].0, "b.flac");
    // The stick still has it
    assert!(s.on_stick("tracks/b.flac").exists());
    assert_eq!(s.playlists_on_stick(), ["Set: 1 2"]);

    // Not even there: it is left out
    let s = Setup::new();
    fs::remove_file(s.path("b.flac")).unwrap();
    let (copied, _, failed) = s.export().complete();
    assert_eq!((copied, failed.len()), (4, 1));
    assert_eq!(s.playlists_on_stick()[2], "Set: 3 2 0");
}

#[test]
fn names_that_only_differ_in_case_are_not_mixed_up() {
    let s = Setup::new();
    let other = s.local.path().join("other");
    fs::create_dir(&other).unwrap();
    let path = other.join("B.flac");
    fs::write(&path, "another track").unwrap();
    let id = s.db.save_track(&Track::new(&path, "Other")).unwrap();
    let playlist = Playlist { id: 1, parent_id: None, name: "Set".into(), sort_order: 0 };
    s.db.replace_all_playlists(&[(playlist, vec![s.id("b.flac"), id])]).unwrap();
    let (copied, _, failed) = s.export().complete();
    assert_eq!((copied, failed.len()), (1, 1));
    assert!(failed[0].1.contains("same file name"));
    assert_eq!(fs::read(s.on_stick("tracks/b.flac")).unwrap(), fs::read(s.path("b.flac")).unwrap());
}

#[test]
fn a_changed_or_truncated_file_is_copied_again() {
    let s = Setup::new();
    s.export().complete();
    fs::write(s.on_stick("tracks/c.flac"), "half").unwrap();
    assert_eq!(s.export().complete().0, 1);
    assert_eq!(fs::read(s.on_stick("tracks/c.flac")).unwrap(), fs::read(s.path("c.flac")).unwrap());
}

#[test]
fn leftovers_of_an_interrupted_export_do_no_harm() {
    let s = Setup::new();
    s.export().complete();
    fs::write(s.on_stick("tracks/c.flac.part"), "half").unwrap();
    fs::write(s.on_stick("mesh.db.part"), "half").unwrap();
    for suffix in JOURNAL_SUFFIXES {
        fs::write(s.on_stick(&format!("mesh.db{suffix}")), "old").unwrap();
    }
    // Written by macOS
    fs::write(s.on_stick("tracks/._c.flac"), "finder").unwrap();
    s.set_playlists(&[(1, None, "Set", 0, &[2])]);
    s.export().complete();
    assert_eq!(s.playlists_on_stick(), ["Set: 2"]);
    s.assert_up_to_date();
}

/// Windows versions stored "tracks\name", which no other system finds
#[test]
fn entries_with_other_paths_are_replaced() {
    let s = Setup::new();
    s.export().complete();
    let stick = DatabaseService::new(s.stick.path()).unwrap();
    let old = stick.get_track_by_path("tracks/b.flac").unwrap().unwrap();
    stick.delete_track(old.id.unwrap()).unwrap();
    stick.upsert_track_row(&Track { id: Some(5), path: "tracks\\b.flac".into(), ..old }).unwrap();
    drop(stick);
    // d.wav has a stem link to it
    assert_eq!(s.plan(&["Set"]).tracks_to_update, [s.path("b.flac"), s.path("d.wav")]);
    s.export().complete();
    assert_eq!(s.playlists_on_stick(), EXPECTED);
    assert_eq!(DatabaseService::new(s.stick.path()).unwrap().track_count().unwrap(), 5);
}

#[test]
fn settings_and_effects_are_exported() {
    let s = Setup::new();
    let library = crate::fx::Library::open(s.local.path());
    let mut settings = library.settings();
    settings.mode = crate::fx::Mode::Deck;
    settings.knobs[1] = Some(crate::fx::Neutral::Zero);
    settings.global[2] = Some("mine".into());
    library.save_settings(&settings).unwrap();
    library.save("mine", &library.load("build-up").unwrap()).unwrap();
    for folder in ["tables", "impulses"] {
        fs::create_dir_all(library.root().join(folder)).unwrap();
        fs::write(library.root().join(folder).join("own.wav"), folder).unwrap();
    }
    fs::write(s.local.path().join("slicer-presets.yaml"), "b: 1").unwrap();
    let config = Some(ExportableConfig::default());
    s.run(s.plan(&["Set"]), |r| r.config = config.clone(), false).complete();
    // The player finds everything as it was defined
    let on_stick = crate::fx::Library::existing(s.on_stick("").as_path()).unwrap();
    assert_eq!(on_stick.settings(), settings);
    assert_eq!(on_stick.files(), library.files());
    for file in library.files() {
        assert_eq!(on_stick.load(&file).unwrap(), library.load(&file).unwrap());
    }
    for folder in ["tables", "impulses"] {
        assert_eq!(fs::read_to_string(on_stick.root().join(folder).join("own.wav")).unwrap(), folder);
    }

    // Deleted chains are deleted on the stick too
    library.delete("mine").unwrap();
    fs::remove_dir_all(library.root().join("tables")).unwrap();
    s.run(s.plan(&["Set"]), |r| r.config = config.clone(), false).complete();
    assert_eq!(on_stick.files(), library.files());
    assert!(!on_stick.root().join("tables").exists() && on_stick.root().join("impulses/own.wav").exists());
    ExportableConfig::load(&s.on_stick("player-config.yaml")).unwrap();

    // If they cannot be written, the user hears about it
    fs::remove_file(s.on_stick("slicer-presets.yaml")).unwrap();
    fs::create_dir_all(s.on_stick("slicer-presets.yaml/x")).unwrap();
    fs::remove_file(s.on_stick("player-config.yaml")).unwrap();
    fs::create_dir_all(s.on_stick("player-config.yaml/x")).unwrap();
    let (_, _, failed) = s.run(s.plan(&["Set"]), |r| r.config = config, false).complete();
    let names: Vec<_> = failed.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["slicer-presets.yaml", "player-config.yaml"]);
}

#[test]
fn looking_at_a_stick_does_not_change_it() {
    let s = Setup::new();
    s.plan(&["Set"]);
    assert!(crate::usb::get_or_open_usb_database(s.stick.path()).is_none());
    assert!(!s.on_stick("mesh.db").exists(), "an empty database would hide that there is none");

    s.export().complete();
    let before = s.database_on_stick();
    s.plan(&["Set"]);
    assert!(s.database_on_stick() == before);
}

/// The database may be open, because its playlists were just shown
#[test]
fn an_open_database_is_closed_before_it_is_replaced() {
    let s = Setup::new();
    s.export().complete();
    let open = crate::usb::get_or_open_usb_database(s.stick.path()).unwrap();
    assert_eq!(open.track_count().unwrap(), 5);
    drop(open);
    s.set_playlists(&[(1, None, "Set", 0, &[0])]);
    s.export().complete();
    assert_eq!(crate::usb::get_or_open_usb_database(s.stick.path()).unwrap().track_count().unwrap(), 1);
    crate::usb::clear_usb_database(s.stick.path());
}
