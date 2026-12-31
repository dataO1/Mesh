//! Making a stick safe to unplug, with the means of each operating system

use super::UsbError;
use std::path::Path;

/// Write everything that is still in memory to the stick and unmount it.
///
/// Fails if a program still uses a file on it. The stick stays usable then.
pub fn eject(mount_point: &Path) -> Result<(), UsbError> {
    log::info!("Ejecting {}", mount_point.display());
    platform::eject(mount_point).map_err(|reason| {
        log::warn!("Could not eject {}: {reason}", mount_point.display());
        UsbError::UnmountFailed(reason)
    })
}

/// Run a system tool. The error is what it printed.
#[cfg(any(unix, test))]
fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let output = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    // diskutil prints some of its errors to the standard output
    let printed = [output.stderr, output.stdout].map(|text| String::from_utf8_lossy(&text).trim().to_string());
    let reason = printed.into_iter().find(|text| !text.is_empty());
    Err(reason.unwrap_or_else(|| format!("{program} failed ({})", output.status)))
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use crate::usb::mount::resolve_block_device;

    pub fn eject(mount_point: &Path) -> Result<(), String> {
        let device = resolve_block_device(mount_point).ok_or("it is not mounted")?;
        // The desktop's own way, which needs no root rights for a stick
        run("udisksctl", &["unmount".as_ref(), "--no-user-interaction".as_ref(), "-b".as_ref(), device.as_ref()]).map_err(|e| {
            if e.contains("busy") { format!("a program still uses it ({e})") } else { e }
        })?;
        // Still there if it was mounted twice at the same place
        match resolve_block_device(mount_point) {
            None => Ok(()),
            Some(_) => Err("it is still mounted".to_string()),
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;

    pub fn eject(mount_point: &Path) -> Result<(), String> {
        run("diskutil", &["eject".as_ref(), mount_point.as_ref()])
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::os::windows::io::AsRawHandle;
    use std::time::Duration;
    use windows_sys::Win32::System::Ioctl::{FSCTL_DISMOUNT_VOLUME, FSCTL_LOCK_VOLUME, IOCTL_STORAGE_EJECT_MEDIA};
    use windows_sys::Win32::System::IO::DeviceIoControl;

    pub fn eject(mount_point: &Path) -> Result<(), String> {
        let name = volume_name(mount_point).ok_or("it has no drive letter")?;
        let volume = OpenOptions::new().read(true).write(true).open(name).map_err(|e| e.to_string())?;
        // The lock writes everything to the stick. It is refused while a file
        // is open, which a virus scanner may do for a moment.
        let mut locked = control(&volume, FSCTL_LOCK_VOLUME);
        for _ in 0..20 {
            if locked.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
            locked = control(&volume, FSCTL_LOCK_VOLUME);
        }
        locked.map_err(|e| format!("a program still uses it ({e})"))?;
        control(&volume, FSCTL_DISMOUNT_VOLUME).map_err(|e| e.to_string())?;
        control(&volume, IOCTL_STORAGE_EJECT_MEDIA).map_err(|e| e.to_string())
    }

    /// Send a command without data to the volume
    fn control(volume: &File, code: u32) -> std::io::Result<()> {
        let mut returned = 0;
        // SAFETY: the handle is open, and the command has no input or output
        let ok = unsafe {
            DeviceIoControl(
                volume.as_raw_handle(),
                code,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod platform {
    use super::*;

    pub fn eject(_mount_point: &Path) -> Result<(), String> {
        Err("not supported on this system".to_string())
    }
}

/// The name Windows has for the volume behind a drive letter, `\\.\E:` for `E:\`
#[cfg(any(windows, test))]
fn volume_name(mount_point: &Path) -> Option<String> {
    let path = mount_point.to_str()?.trim_end_matches('\\');
    match path.as_bytes() {
        [letter, b':'] if letter.is_ascii_alphabetic() => Some(format!(r"\\.\{path}")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_is_no_stick_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        assert!(matches!(eject(folder.path()), Err(UsbError::UnmountFailed(_))));
    }

    #[test]
    fn volumes_are_named_after_their_letter() {
        assert_eq!(volume_name(Path::new("E:\\")).as_deref(), Some(r"\\.\E:"));
        assert_eq!(volume_name(Path::new("E:")).as_deref(), Some(r"\\.\E:"));
        assert_eq!(volume_name(Path::new("C:\\sticks\\one")), None);
        assert_eq!(volume_name(Path::new("")), None);
    }

    #[cfg(unix)]
    #[test]
    fn errors_say_what_the_tool_printed() {
        assert_eq!(run("sh", &["-c".as_ref(), "echo target is busy >&2; exit 1".as_ref()]).unwrap_err(), "target is busy");
        assert_eq!(run("sh", &["-c".as_ref(), "echo in use; exit 1".as_ref()]).unwrap_err(), "in use");
        assert!(run("no-such-tool", &[]).unwrap_err().contains("no-such-tool"));
        assert!(run("true", &[]).is_ok());
    }
}
