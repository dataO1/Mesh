//! Settings files that survive a power cut
//!
//! [`save`] writes a new file next to the old one, waits until it is on the
//! disk and only then swaps it in. At any moment there is a complete file. The
//! previous version stays as `<name>.bak`.
//!
//! [`load`] falls back to that backup when the file cannot be read, and keeps
//! the broken file as `<name>.broken` instead of letting the next save
//! overwrite it.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Replace a file, or leave the old one untouched if that fails.
/// Creates missing folders.
pub fn write(path: &Path, content: &str) -> io::Result<()> {
    // Write through a link instead of replacing it
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;

    let new = with_suffix(&path, ".new");
    let written = File::create(&new).and_then(|mut file| {
        file.write_all(content.as_bytes())?;
        file.sync_all()
    });
    if let Err(e) = written.and_then(|()| fs::rename(&new, &path)) {
        let _ = fs::remove_file(&new);
        return Err(e);
    }
    // Make the swap itself permanent (not possible on Windows, not on every
    // file system)
    #[cfg(unix)]
    if let Ok(folder) = File::open(folder) {
        let _ = folder.sync_all();
    }
    Ok(())
}

/// Like [`write`], and keep the previous version as backup for [`load`]
pub fn save(path: &Path, content: &str) -> io::Result<()> {
    if let Ok(previous) = fs::read_to_string(path) {
        if previous == content {
            return Ok(());
        }
        // The settings themselves matter more than their backup
        if let Err(e) = write(&with_suffix(path, ".bak"), &previous) {
            log::warn!("No backup of {path:?}: {e}");
        }
    }
    write(path, content)
}

/// Read a file with `parse`, or its backup if that fails.
/// None: there is neither, use defaults.
pub fn load<T, E: std::fmt::Display>(path: &Path, parse: impl Fn(&str) -> Result<T, E>) -> Option<T> {
    let read = |path: &Path| {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        parse(&text).map(|value| (value, text)).map_err(|e| e.to_string())
    };
    if !path.exists() {
        return None;
    }
    let error = match read(path) {
        Ok((value, _)) => return Some(value),
        Err(e) => e,
    };
    let broken = with_suffix(path, ".broken");
    log::error!("Cannot use {path:?}: {error}. Keeping it as {broken:?}");
    // Not even readable: leave it alone, it may only be out of reach for now
    let kept = fs::copy(path, &broken).map_err(|e| log::error!("Could not keep it: {e}")).is_ok();
    match read(&with_suffix(path, ".bak")) {
        Ok((value, text)) => {
            log::warn!("Using the previous version of {path:?}");
            if kept {
                if let Err(e) = write(path, &text) {
                    log::error!("Could not restore {path:?}: {e}");
                }
            }
            Some(value)
        }
        Err(e) => {
            log::error!("No usable backup of {path:?}: {e}");
            // Otherwise the next save would make the broken file the backup
            if kept {
                let _ = fs::remove_file(path);
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> Result<i32, std::num::ParseIntError> {
        text.trim().parse()
    }

    #[test]
    fn saves_and_loads_and_keeps_the_previous_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new/folder/settings.yaml");
        assert_eq!(load(&path, number), None);
        save(&path, "1").unwrap();
        save(&path, "2").unwrap();
        // Saving the same again keeps the backup useful
        save(&path, "2").unwrap();
        assert_eq!(load(&path, number), Some(2));
        assert_eq!(fs::read_to_string(with_suffix(&path, ".bak")).unwrap(), "1");
        assert!(!with_suffix(&path, ".new").exists());
    }

    #[test]
    fn a_broken_file_falls_back_to_the_backup_and_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.yaml");
        save(&path, "1").unwrap();
        save(&path, "2").unwrap();
        // What an interrupted write used to leave behind
        for broken in ["", "2x"] {
            fs::write(&path, broken).unwrap();
            assert_eq!(load(&path, number), Some(1));
            assert_eq!(fs::read_to_string(&path).unwrap(), "1");
            assert_eq!(fs::read_to_string(with_suffix(&path, ".broken")).unwrap(), broken);
        }
    }

    #[test]
    fn a_broken_file_without_backup_gives_defaults_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.yaml");
        fs::write(&path, "x").unwrap();
        assert_eq!(load(&path, number), None);
        assert_eq!(fs::read_to_string(with_suffix(&path, ".broken")).unwrap(), "x");
        save(&path, "3").unwrap();
        assert!(!with_suffix(&path, ".bak").exists());
        assert_eq!(load(&path, number), Some(3));
    }

    #[test]
    fn a_failed_write_leaves_the_old_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.yaml");
        save(&path, "1").unwrap();
        // Something is in the way of the new file
        fs::create_dir(with_suffix(&path, ".new")).unwrap();
        assert!(write(&path, "2").is_err());
        assert_eq!(load(&path, number), Some(1));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_stays_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let (real, link) = (dir.path().join("real.yaml"), dir.path().join("link.yaml"));
        fs::write(&real, "1").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        save(&link, "2").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "2");
    }
}
