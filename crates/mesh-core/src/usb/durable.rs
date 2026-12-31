//! Writing to a stick so that "done" means done
//!
//! An operating system reports a write as finished once the data is in its own
//! memory. It reaches the stick later, and an error at that point is not
//! reported to anybody who does not ask. So a file is written under a temporary
//! name, flushed to the device, and only then given its real name. At any
//! moment there is either the complete old file or the complete new one.
//!
//! Flushing goes through the handle that wrote the file, which works on Linux,
//! macOS and Windows. Linux additionally flushes the whole file system at the
//! end ([`Stick::flush`]).

use super::UsbError;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const BUFFER_SIZE: usize = 1024 * 1024;

/// Ending of files that are not complete yet
pub const PART_SUFFIX: &str = ".part";

/// `path` with something added to its name
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn io_error(action: &str, path: &Path, e: io::Error) -> UsbError {
    UsbError::IoError(format!("{} {}: {}", action, path.display(), e))
}

/// Write a copy of `source` to `destination` and wait until it is on the
/// device. Replaces `destination`. An unfinished copy is removed again.
///
/// Returns the number of bytes.
pub fn write_copy(source: &Path, destination: &Path, cancel: &AtomicBool) -> Result<u64, UsbError> {
    let result = write_and_sync(source, destination, cancel);
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}

fn write_and_sync(source: &Path, destination: &Path, cancel: &AtomicBool) -> Result<u64, UsbError> {
    let mut input = File::open(source).map_err(|e| io_error("Cannot read", source, e))?;
    let expected = input.metadata().map_err(|e| io_error("Cannot read", source, e))?.len();
    #[cfg(target_os = "linux")]
    advise(&input, libc::POSIX_FADV_SEQUENTIAL);

    let mut output = File::create(destination).map_err(|e| io_error("Cannot write", destination, e))?;
    let mut buffer = vec![0u8; BUFFER_SIZE];
    let mut written = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(UsbError::Cancelled);
        }
        let n = match input.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(io_error("Cannot read", source, e)),
        };
        output.write_all(&buffer[..n]).map_err(|e| io_error("Cannot write", destination, e))?;
        written += n as u64;
    }
    sync_file(&output, destination)?;

    let actual = output.metadata().map_err(|e| io_error("Cannot check", destination, e))?.len();
    if written != expected || actual != expected {
        return Err(UsbError::SizeMismatch { path: destination.to_path_buf(), expected, actual });
    }
    Ok(written)
}

/// Like [`write_copy`], but `destination` keeps its old content until the new
/// one is complete
pub fn replace_with_copy(source: &Path, destination: &Path, cancel: &AtomicBool) -> Result<u64, UsbError> {
    let part = with_suffix(destination, PART_SUFFIX);
    let written = write_copy(source, &part, cancel)?;
    rename(&part, destination)?;
    Ok(written)
}

/// Give a completely written file its real name, replacing what is there
pub fn rename(from: &Path, to: &Path) -> Result<(), UsbError> {
    #[cfg(test)]
    faults::check("rename", to).map_err(|e| io_error("Cannot replace", to, e))?;
    fs::rename(from, to).map_err(|e| io_error("Cannot replace", to, e))?;
    if let Some(folder) = to.parent() {
        sync_folder(folder);
    }
    Ok(())
}

/// Wait until a file is on the device. `file` must be open for writing, which
/// Windows requires.
fn sync_file(file: &File, path: &Path) -> Result<(), UsbError> {
    #[cfg(test)]
    faults::check("sync", path).map_err(|e| io_error("Cannot flush", path, e))?;
    file.sync_all().map_err(|e| io_error("Cannot flush", path, e))
}

/// Make changed names in a folder permanent. Not possible on Windows, which
/// has no such call, and not on every file system.
fn sync_folder(folder: &Path) {
    #[cfg(unix)]
    if let Ok(folder) = File::open(folder) {
        let _ = folder.sync_all();
    }
    #[cfg(not(unix))]
    let _ = folder;
}

/// Read both files and compare them. On Linux the second one is read from the
/// device, not from memory.
pub fn check_same_content(expected: &Path, written: &Path) -> Result<(), UsbError> {
    let mut a = File::open(expected).map_err(|e| io_error("Cannot read", expected, e))?;
    let mut b = File::open(written).map_err(|e| io_error("Cannot read back", written, e))?;
    #[cfg(target_os = "linux")]
    advise(&b, libc::POSIX_FADV_DONTNEED);
    let (mut left, mut right) = (vec![0u8; BUFFER_SIZE], vec![0u8; BUFFER_SIZE]);
    loop {
        let n = read_full(&mut a, &mut left).map_err(|e| io_error("Cannot read", expected, e))?;
        let m = read_full(&mut b, &mut right).map_err(|e| io_error("Cannot read back", written, e))?;
        if left[..n] != right[..m] {
            return Err(UsbError::IoError(format!(
                "{} is not what was written. The stick may be defective",
                written.display()
            )));
        }
        if n == 0 {
            return Ok(());
        }
    }
}

/// Fill the buffer, except at the end of the file
fn read_full(file: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}

#[cfg(target_os = "linux")]
fn advise(file: &File, advice: libc::c_int) {
    use std::os::unix::io::AsRawFd;
    // SAFETY: only a hint about a file that is open
    unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, advice) };
}

/// The collection folder on a stick, for the time of one export
pub struct Stick {
    root: PathBuf,
    /// Opened before the first write, so that `flush` hears of every write
    /// error since then
    #[cfg(target_os = "linux")]
    folder: File,
    #[cfg(unix)]
    device: u64,
}

impl Stick {
    pub fn open(root: &Path) -> Result<Self, UsbError> {
        let stick = Self {
            root: root.to_path_buf(),
            #[cfg(target_os = "linux")]
            folder: File::open(root).map_err(|e| io_error("Cannot open", root, e))?,
            #[cfg(unix)]
            device: device_id(root).map_err(|e| io_error("Cannot open", root, e))?,
        };
        stick.check()?;
        Ok(stick)
    }

    /// Whether the stick is still there and can be written to.
    ///
    /// Without this, everything would be written to the folder the stick was
    /// mounted in, or every track would fail one after the other.
    pub fn check(&self) -> Result<(), UsbError> {
        #[cfg(unix)]
        if device_id(&self.root).ok() != Some(self.device) {
            return Err(UsbError::DeviceDisconnected);
        }
        let probe = self.root.join(".mesh-write-check");
        let written = File::create(&probe).and_then(|mut file| {
            #[cfg(test)]
            faults::check("probe", &probe)?;
            file.write_all(b"mesh")?;
            file.sync_all()
        });
        let _ = fs::remove_file(&probe);
        written.map_err(|e| UsbError::IoError(format!("The stick cannot be written to: {}", e)))
    }

    /// Wait until everything written since `open` is on the stick
    pub fn flush(&self) -> Result<(), UsbError> {
        #[cfg(test)]
        faults::check("flush", &self.root).map_err(|e| io_error("Cannot flush", &self.root, e))?;
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::io::AsRawFd;
            // SAFETY: the folder is open
            if unsafe { libc::syncfs(self.folder.as_raw_fd()) } != 0 {
                return Err(io_error("Cannot flush", &self.root, io::Error::last_os_error()));
            }
        }
        // Elsewhere every file was flushed when it was written
        sync_folder(&self.root);
        Ok(())
    }
}

#[cfg(unix)]
fn device_id(path: &Path) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    Ok(fs::metadata(path)?.dev())
}

/// Lets tests make single steps fail, and see in which order they happened
#[cfg(test)]
pub(crate) mod faults {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    /// Step, path, and how often it still works
    static FAILING: Mutex<Vec<(&str, PathBuf, usize)>> = Mutex::new(Vec::new());
    static STEPS: Mutex<Vec<(&str, PathBuf)>> = Mutex::new(Vec::new());

    /// Tests run at the same time, each has a folder of its own
    pub fn fail(step: &'static str, path: PathBuf) {
        fail_after(0, step, path);
    }

    pub fn fail_after(successes: usize, step: &'static str, path: PathBuf) {
        FAILING.lock().unwrap().push((step, path, successes));
    }

    pub fn repair(root: &Path) {
        FAILING.lock().unwrap().retain(|(_, path, _)| !path.starts_with(root));
    }

    /// Steps under `root` so far, as "sync mesh.db.part"
    pub fn steps(root: &Path) -> Vec<String> {
        let name = |path: &Path| path.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).ok();
        STEPS.lock().unwrap().iter()
            .filter_map(|(step, path)| Some(format!("{} {}", step, name(path)?).trim().to_string()))
            .collect()
    }

    pub(super) fn check(step: &'static str, path: &Path) -> io::Result<()> {
        for (s, p, successes) in FAILING.lock().unwrap().iter_mut() {
            if *s == step && p == path {
                if *successes == 0 {
                    return Err(io::Error::other("Input/output error (test)"));
                }
                *successes -= 1;
            }
        }
        STEPS.lock().unwrap().push((step, path.to_path_buf()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static GO: AtomicBool = AtomicBool::new(false);

    #[test]
    fn copies_and_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("a"), dir.path().join("b"));
        // More than one buffer, not a multiple of it
        let content: Vec<u8> = (0..BUFFER_SIZE * 2 + 17).map(|i| (i % 251) as u8).collect();
        fs::write(&from, &content).unwrap();
        fs::write(&to, "old").unwrap();
        assert_eq!(replace_with_copy(&from, &to, &GO).unwrap(), content.len() as u64);
        assert_eq!(fs::read(&to).unwrap(), content);
        assert!(!with_suffix(&to, PART_SUFFIX).exists());
        check_same_content(&from, &to).unwrap();
    }

    #[test]
    fn a_failed_flush_leaves_the_old_file() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("a"), dir.path().join("b"));
        fs::write(&from, "new").unwrap();
        fs::write(&to, "old").unwrap();
        faults::fail("sync", with_suffix(&to, PART_SUFFIX));
        assert!(replace_with_copy(&from, &to, &GO).is_err());
        assert_eq!(fs::read_to_string(&to).unwrap(), "old");
        assert!(!with_suffix(&to, PART_SUFFIX).exists());
    }

    #[test]
    fn cancelling_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("a"), dir.path().join("b"));
        fs::write(&from, "new").unwrap();
        assert!(matches!(replace_with_copy(&from, &to, &AtomicBool::new(true)), Err(UsbError::Cancelled)));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn notices_different_content() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a"), dir.path().join("b"));
        fs::write(&a, "12345").unwrap();
        for wrong in ["12344", "1234", "123456", ""] {
            fs::write(&b, wrong).unwrap();
            assert!(check_same_content(&a, &b).is_err(), "{wrong}");
        }
    }

    #[test]
    fn notices_a_stick_that_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("stick");
        fs::create_dir(&root).unwrap();
        let stick = Stick::open(&root).unwrap();
        stick.check().unwrap();
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0, "the check cleans up");
        fs::remove_dir(&root).unwrap();
        assert!(stick.check().is_err());
    }
}
