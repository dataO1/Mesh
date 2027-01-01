//! The export pipeline
//!
//! 1. Open a local copy of the stick's database
//! 2. Copy presets and settings
//! 3. Copy new track files, one after the other
//! 4. Bring the database copy up to date and check it
//! 5. Write it to the stick, read it back, and swap it in
//! 6. Delete track files that are no longer needed
//! 7. Flush the stick
//!
//! `Complete` is only sent after step 7. Until the swap in step 5 the stick
//! keeps its old database, so an export that is cancelled or fails leaves a
//! stick that works as before.

use super::ExportProgress;
use crate::db::{DatabaseService, Track};
use crate::usb::cache::clear_usb_database;
use crate::usb::durable::{self, with_suffix, Stick, PART_SUFFIX};
use crate::usb::sync::{file_name, open_copy_of_database, StageError, SyncPlan, JOURNAL_SUFFIXES};
use crate::usb::{ExportableConfig, UsbError};

use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

/// The database is swapped in completely or not at all, whatever the user
/// clicks meanwhile
static NOT_CANCELLABLE: AtomicBool = AtomicBool::new(false);

/// What to export where
pub struct ExportRequest {
    pub plan: SyncPlan,
    pub local_db: Arc<DatabaseService>,
    /// The `mesh-collection` folder on the stick, with a `tracks` folder in it
    pub usb_root: PathBuf,
    /// Settings for the player
    pub config: Option<ExportableConfig>,
    /// Free space on the stick, if known
    pub available_bytes: Option<u64>,
}

/// Run an export in a thread of its own.
///
/// The last message is always `Complete`, `Cancelled` or `Failed`. Setting
/// `cancel` stops it at the next opportunity.
pub fn start_export(request: ExportRequest, cancel: Arc<AtomicBool>) -> Receiver<ExportProgress> {
    let (progress, receiver) = channel();
    std::thread::spawn(move || {
        let result = catch_unwind(AssertUnwindSafe(|| Export { request, cancel: &cancel, progress: &progress, failed: Vec::new() }.run()));
        let last = match result {
            Ok(Ok(complete)) => complete,
            Ok(Err(UsbError::Cancelled)) => ExportProgress::Cancelled,
            Ok(Err(e)) => ExportProgress::Failed(e),
            Err(_) => ExportProgress::Failed(UsbError::IoError("The export crashed, see the log".to_string())),
        };
        log::info!("[export] {}", last.description());
        let _ = progress.send(last);
    });
    receiver
}

struct Export<'a> {
    request: ExportRequest,
    cancel: &'a AtomicBool,
    progress: &'a Sender<ExportProgress>,
    /// What did not work, without being a reason to stop
    failed: Vec<(String, String)>,
}

impl Export<'_> {
    fn run(mut self) -> Result<ExportProgress, UsbError> {
        let start = Instant::now();
        let plan = std::mem::take(&mut self.request.plan);
        let root = self.request.usb_root.clone();
        self.failed.extend(plan.unavailable.iter().cloned());
        self.send(ExportProgress::Started { total_tracks: plan.tracks_to_copy.len(), total_bytes: plan.total_bytes });

        let stick = Stick::open(&root)?;
        // The file is about to be replaced, nobody may have it open
        clear_usb_database(&root);
        remove_unfinished_files(&root);

        // A folder in memory, if there is one: the database makes sure after
        // every change that it is on the disk, which is pointless for a copy
        let folder = tempfile::Builder::new()
            .prefix("mesh-export-")
            .tempdir_in(if Path::new("/dev/shm").is_dir() { PathBuf::from("/dev/shm") } else { std::env::temp_dir() })
            .or_else(|_| tempfile::tempdir())
            .map_err(|e| UsbError::IoError(format!("No temporary folder: {}", e)))?;
        let staging = if plan.rebuild_database {
            DatabaseService::new(folder.path()).map_err(|e| UsbError::IoError(e.to_string()))?
        } else {
            open_copy_of_database(&root, folder.path()).map_err(|e| match e {
                StageError::Unreadable(e) => e,
                StageError::Broken(e) => UsbError::IoError(format!("The database on the stick is damaged: {}", e)),
            })?
        };
        self.check_space(&plan, folder.path())?;

        self.copy_settings(&root);
        self.send(ExportProgress::PresetsCopied);

        let copied = self.copy_tracks(&plan, &stick)?;
        log::info!("[export] {} tracks copied after {:.1}s", copied.len(), start.elapsed().as_secs_f64());

        let tracks_exported = copied.len();
        let tracks_updated = self.update_database(&staging, &plan, copied)?;
        log::info!("[export] Database updated after {:.1}s", start.elapsed().as_secs_f64());
        drop(staging);

        self.check_cancelled()?;
        self.send(ExportProgress::Finalizing);
        stick.check()?;
        replace_database(&folder.path().join("mesh.db"), &root, plan.rebuild_database)?;

        // Only now, the old database needed them
        for filename in &plan.tracks_to_delete {
            match std::fs::remove_file(root.join("tracks").join(filename)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    self.failed.push((filename.clone(), format!("Could not be deleted: {}", e)));
                }
                _ => {}
            }
        }
        stick.flush()?;
        stick.check()?;

        Ok(ExportProgress::Complete { duration: start.elapsed(), tracks_exported, tracks_updated, failed_files: self.failed })
    }

    fn send(&self, message: ExportProgress) {
        let _ = self.progress.send(message);
    }

    fn check_cancelled(&self) -> Result<(), UsbError> {
        if self.cancel.load(Ordering::Relaxed) { Err(UsbError::Cancelled) } else { Ok(()) }
    }

    /// The old database and old tracks stay until the end, so everything new
    /// has to fit next to them
    fn check_space(&self, plan: &SyncPlan, staging: &Path) -> Result<(), UsbError> {
        let size = |path: PathBuf| std::fs::metadata(path).map_or(0, |m| m.len());
        let database = size(staging.join("mesh.db")).max(size(self.request.local_db.collection_root().join("mesh.db")));
        let required = plan.total_bytes + database;
        match self.request.available_bytes {
            Some(available) if available < required => Err(UsbError::InsufficientSpace { required, available }),
            _ => Ok(()),
        }
    }

    /// Effect chains and settings. A stick also works without them.
    fn copy_settings(&mut self, root: &Path) {
        let local = self.request.local_db.collection_root().to_path_buf();
        for name in [crate::fx::library::FOLDER, "slicer-presets.yaml"] {
            if let Err(e) = mirror(&local.join(name), &root.join(name)) {
                self.failed.push((name.to_string(), e.to_string()));
            }
        }
        if let Some(config) = &self.request.config {
            if let Err(e) = config.save(&root.join("player-config.yaml")) {
                self.failed.push(("player-config.yaml".to_string(), e.to_string()));
            }
        }
    }

    /// Copy new track files. Returns the local paths of those that are now on
    /// the stick.
    fn copy_tracks(&mut self, plan: &SyncPlan, stick: &Stick) -> Result<Vec<PathBuf>, UsbError> {
        let total_tracks = plan.tracks_to_copy.len();
        let mut copied = Vec::new();
        let mut bytes_complete = 0;
        for (track_index, track) in plan.tracks_to_copy.iter().enumerate() {
            let filename = file_name(&track.source.to_string_lossy());
            self.send(ExportProgress::TrackStarted { filename: filename.clone(), track_index });
            let destination = self.request.usb_root.join(&track.destination);
            match durable::replace_with_copy(&track.source, &destination, self.cancel) {
                Ok(bytes) => {
                    copied.push(track.source.clone());
                    bytes_complete += bytes;
                    self.send(ExportProgress::TrackComplete {
                        filename,
                        track_index,
                        total_tracks,
                        bytes_complete,
                        total_bytes: plan.total_bytes,
                    });
                }
                Err(UsbError::Cancelled) => return Err(UsbError::Cancelled),
                Err(e) => {
                    log::error!("[export] {}", e);
                    // Go on only if the problem is this one track
                    stick.check()?;
                    self.failed.push((filename.clone(), e.to_string()));
                    self.send(ExportProgress::TrackFailed { filename, track_index, error: e.to_string() });
                }
            }
        }
        Ok(copied)
    }

    /// Make the database copy what the stick should have. Returns how many
    /// tracks got new metadata without being copied.
    fn update_database(&mut self, staging: &DatabaseService, plan: &SyncPlan, copied: Vec<PathBuf>) -> Result<usize, UsbError> {
        let error = |e: crate::db::DbError| UsbError::IoError(format!("The database could not be updated: {}", e));

        // Tracks that are no longer in any playlist, and entries of old
        // versions with paths no player finds
        let wanted: HashSet<String> = plan.playlists.iter().flat_map(|p| &p.tracks).map(|t| format!("tracks/{t}")).collect();
        let obsolete: Vec<i64> = staging.get_all_tracks().map_err(error)?.iter()
            .filter(|t| !wanted.contains(t.path.to_string_lossy().as_ref()))
            .filter_map(|t| t.id)
            .collect();
        staging.delete_tracks_batch(&obsolete).map_err(error)?;

        // All rows first, stem links need the tracks they point to
        let copied_count = copied.len();
        let mut tracks = Vec::new();
        for (i, path) in copied.iter().chain(&plan.tracks_to_update).enumerate() {
            self.check_cancelled()?;
            let filename = file_name(&path.to_string_lossy());
            let local = match self.request.local_db.get_track_by_path(&path.to_string_lossy()) {
                Ok(Some(track)) => track,
                Ok(None) => {
                    self.failed.push((filename, "No longer in the collection".to_string()));
                    continue;
                }
                Err(e) => {
                    self.failed.push((filename, e.to_string()));
                    continue;
                }
            };
            let local_id = local.id.unwrap_or(0);
            // The id is made from the path on the stick
            let track = Track { id: None, path: format!("tracks/{filename}").into(), folder_path: "tracks".to_string(), ..local };
            staging.upsert_track_row(&track).map_err(error)?;
            tracks.push((filename, track, local_id, i >= copied_count));
        }

        let mut updated = 0;
        let total = tracks.len();
        for (i, (filename, track, local_id, only_metadata)) in tracks.into_iter().enumerate() {
            self.check_cancelled()?;
            match staging.sync_track_atomic(&track, &self.request.local_db, local_id) {
                Ok(_) => updated += only_metadata as usize,
                Err(e) => self.failed.push((filename, format!("Metadata is incomplete: {}", e))),
            }
            self.send(ExportProgress::UpdatingDatabase { completed: i + 1, total });
        }

        // Playlists, without the tracks that did not make it
        let on_stick: HashMap<String, i64> = staging.get_all_tracks().map_err(error)?.into_iter()
            .filter_map(|t| Some((t.path.to_str()?.strip_prefix("tracks/")?.to_string(), t.id?)))
            .collect();
        let playlists: Vec<_> = plan.playlists.iter()
            .map(|p| (p.playlist.clone(), p.tracks.iter().filter_map(|t| on_stick.get(t).copied()).collect::<Vec<_>>()))
            .collect();
        staging.replace_all_playlists(&playlists).map_err(error)?;

        // Read it back, this is what a player will see
        for (playlist, expected) in &playlists {
            let actual: Vec<i64> = staging.get_playlist_tracks(playlist.id).map_err(error)?.iter().filter_map(|t| t.id).collect();
            if actual != *expected {
                return Err(UsbError::IoError(format!(
                    "Playlist \"{}\" has {} instead of {} tracks in the new database",
                    playlist.name, actual.len(), expected.len()
                )));
            }
        }
        // A track without a row that nobody has reported yet
        for name in plan.playlists.iter().flat_map(|p| &p.tracks).filter(|t| !on_stick.contains_key(*t)) {
            if !self.failed.iter().any(|(failed, _)| failed == name) {
                self.failed.push((name.clone(), "Missing in the database of the stick".to_string()));
            }
        }
        let intensities = staging.get_all_intensity_scores().map_err(error)?.len();
        if intensities < on_stick.len() {
            log::warn!("[export] {} of {} tracks have an intensity, the others count as neutral", intensities, on_stick.len());
        }
        Ok(updated)
    }
}

/// Write the new database next to the old one, read it back, then swap it in
fn replace_database(new: &Path, root: &Path, keep_broken: bool) -> Result<(), UsbError> {
    let database = root.join("mesh.db");
    let part = with_suffix(&database, PART_SUFFIX);
    durable::write_copy(new, &part, &NOT_CANCELLABLE)?;
    if let Err(e) = durable::check_same_content(new, &part) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    if keep_broken && database.exists() {
        durable::rename(&database, &with_suffix(&database, ".broken"))?;
    }
    // Leftovers of the old one would be applied to the new one
    for suffix in JOURNAL_SUFFIXES {
        let journal = with_suffix(&database, suffix);
        if journal.exists() {
            std::fs::remove_file(&journal)
                .map_err(|e| UsbError::IoError(format!("Cannot delete {}: {}", journal.display(), e)))?;
        }
    }
    durable::rename(&part, &database)
}

/// Delete what an interrupted export left behind
fn remove_unfinished_files(root: &Path) {
    for folder in [root.to_path_buf(), root.join("tracks")] {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.to_string_lossy().ends_with(PART_SUFFIX) {
                log::info!("[export] Deleting unfinished {:?}", path);
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

/// Make a file or folder of small files the same as the local one, if there is
/// one. What is already the same is not written again. Files of a folder that
/// are gone locally are deleted.
fn mirror(source: &Path, destination: &Path) -> Result<(), UsbError> {
    if source.is_dir() {
        std::fs::create_dir_all(destination)?;
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            mirror(&entry.path(), &destination.join(entry.file_name()))?;
        }
        for entry in std::fs::read_dir(destination)? {
            let entry = entry?;
            if source.join(entry.file_name()).exists() {
                continue;
            }
            if entry.file_type()?.is_dir() {
                std::fs::remove_dir_all(entry.path())?;
            } else {
                std::fs::remove_file(entry.path())?;
            }
        }
    } else if source.exists() && std::fs::read(source).ok() != std::fs::read(destination).ok() {
        durable::replace_with_copy(source, destination, &NOT_CANCELLABLE)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
