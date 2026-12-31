//! Cross-platform mount utilities
//!
//! On modern desktop operating systems, USB drives are typically auto-mounted.
//! This module provides utilities for:
//! - Refreshing device info (mount status, available space)
//! - Initializing the mesh-collection directory structure
//!
//! Mounting is left to the desktop environment. Unmounting is in `eject`.

use super::{FilesystemType, UsbDevice, UsbError};
use std::path::{Path, PathBuf};
use sysinfo::Disks;

/// Refresh device info using sysinfo
///
/// Updates mount status, available space, and mesh-collection presence.
/// This is cross-platform and works on Linux, macOS, and Windows.
pub fn refresh_device_info(device: &UsbDevice) -> UsbDevice {
    let disks = Disks::new_with_refreshed_list()
        .inspect_err(|e| log::warn!("Could not list the disks: {e}"));

    // Find the disk by mount point
    for disk in disks.iter().flatten() {
        let mount_point = disk.mount_point().to_path_buf();

        // Match by mount point (our primary identifier in cross-platform mode)
        if Some(&mount_point) == device.mount_point.as_ref()
            || mount_point == device.device_path
        {
            let has_collection = mount_point.join("mesh-collection").exists();
            return UsbDevice {
                mount_point: Some(mount_point),
                available_bytes: disk.available_space(),
                has_mesh_collection: has_collection,
                ..device.clone()
            };
        }
    }

    // Device not found - might have been unmounted
    UsbDevice {
        mount_point: None,
        available_bytes: 0,
        has_mesh_collection: false,
        ..device.clone()
    }
}

/// Check if a device is currently mounted
pub fn is_mounted(device: &UsbDevice) -> bool {
    let disks = Disks::new_with_refreshed_list()
        .inspect_err(|e| log::warn!("Could not list the disks: {e}"));

    for disk in disks.iter().flatten() {
        let mount_point = disk.mount_point().to_path_buf();
        if Some(&mount_point) == device.mount_point.as_ref()
            || mount_point == device.device_path
        {
            return true;
        }
    }

    false
}

/// Initialize mesh-collection directory structure on a USB device
///
/// Creates the necessary directories if they don't exist:
/// - mesh-collection/
/// - mesh-collection/tracks/
///
/// Playlists are stored in mesh.db (same as local collection).
pub fn init_collection_structure(device: &UsbDevice) -> Result<PathBuf, UsbError> {
    let mount_point = device
        .mount_point
        .as_ref()
        .ok_or(UsbError::MountFailed("Device not mounted".to_string()))?;

    let collection_root = mount_point.join("mesh-collection");
    let tracks_dir = collection_root.join("tracks");

    // Create directories with helpful permission error
    if let Err(e) = std::fs::create_dir_all(&tracks_dir) {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            return Err(UsbError::PermissionDenied(format!(
                "Cannot write to USB device at {}",
                mount_point.display()
            )));
        }
        return Err(e.into());
    }

    Ok(collection_root)
}

/// Resolve the actual block device path (e.g. `/dev/sda1`) from a mount point.
///
/// Reads `/proc/mounts` to find which block device is mounted at the given path.
/// This is needed because `UsbDevice.device_path` is set to the mount point,
/// not the real block device, and tools like `e2label`/`fatlabel` need `/dev/sdX`.
#[cfg(target_os = "linux")]
pub fn resolve_block_device(mount_point: &Path) -> Option<PathBuf> {
    block_device_in(&std::fs::read_to_string("/proc/mounts").ok()?, mount_point)
}

#[cfg(target_os = "linux")]
fn block_device_in(mounts: &str, mount_point: &Path) -> Option<PathBuf> {
    // The kernel writes these characters as numbers, a label may have a space
    let escaped = mount_point
        .to_str()?
        .replace('\\', r"\134")
        .replace(' ', r"\040")
        .replace('\t', r"\011")
        .replace('\n', r"\012");
    mounts.lines().find_map(|line| {
        let mut parts = line.split(' ');
        let (device, mounted_at) = (parts.next()?, parts.next()?);
        (mounted_at == escaped && device.starts_with("/dev/")).then(|| PathBuf::from(device))
    })
}

#[cfg(not(target_os = "linux"))]
pub fn resolve_block_device(_mount_point: &Path) -> Option<PathBuf> {
    None
}

/// The first `max` bytes of a label, without cutting a character in half
#[cfg(any(target_os = "linux", test))]
fn truncate(label: &str, max: usize) -> String {
    let end = (0..=max.min(label.len())).rev().find(|&i| label.is_char_boundary(i)).unwrap_or(0);
    label[..end].to_string()
}

/// Set the filesystem label on a USB device.
///
/// Strategy (Linux):
/// 1. Try `FS_IOC_SETFSLABEL` ioctl — works on mounted ext4 (kernel 5.17+),
///    btrfs, xfs, f2fs, and FAT (kernel 7.0+). No unmount needed.
/// 2. Try udisks2 D-Bus `SetLabel` via `busctl` — works for regular users on
///    removable devices (polkit auto-authorizes). udisks2 daemon runs as root
///    and calls the appropriate label tool internally.
#[cfg(target_os = "linux")]
pub fn set_filesystem_label(
    mount_point: &Path,
    label: &str,
    filesystem: FilesystemType,
) -> Result<(), UsbError> {
    // Truncate label per filesystem limits
    let truncated = match filesystem {
        FilesystemType::Ext4 => truncate(label, 16),
        FilesystemType::Fat32 => truncate(&label.to_uppercase(), 11),
        FilesystemType::ExFat => truncate(label, 15),
        FilesystemType::Unknown => {
            return Err(UsbError::IoError(
                "Unsupported filesystem for labeling".to_string(),
            ));
        }
    };

    // Strategy 1: Try FS_IOC_SETFSLABEL ioctl (works on mounted filesystems)
    match set_label_via_ioctl(mount_point, &truncated) {
        Ok(()) => {
            log::info!("Set filesystem label to '{}' via ioctl", truncated);
            return Ok(());
        }
        Err(e) => {
            log::info!("ioctl SETFSLABEL not supported ({}), trying udisks2", e);
        }
    }

    // Strategy 2: udisks2 SetLabel via busctl (no root needed for removable devices)
    let block_dev = resolve_block_device(mount_point).ok_or_else(|| {
        UsbError::IoError(format!(
            "Cannot resolve block device for {}",
            mount_point.display()
        ))
    })?;

    // Convert /dev/sdb1 → sdb1 → D-Bus object path
    let dev_name = block_dev
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| UsbError::IoError("Invalid block device path".to_string()))?;
    let dbus_path = format!("/org/freedesktop/UDisks2/block_devices/{}", dev_name);

    log::info!(
        "Setting label to '{}' via udisks2 on {}",
        truncated,
        dbus_path,
    );

    let output = std::process::Command::new("busctl")
        .args([
            "call",
            "org.freedesktop.UDisks2",
            &dbus_path,
            "org.freedesktop.UDisks2.Filesystem",
            "SetLabel",
            "sa{sv}",
            &truncated,
            "0",
        ])
        .output()
        .map_err(|e| UsbError::IoError(format!("Failed to run busctl: {}", e)))?;

    if output.status.success() {
        log::info!("Set filesystem label to '{}' via udisks2", truncated);
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        log::warn!("udisks2 SetLabel failed: {}", stderr.trim());
        Err(UsbError::IoError(format!(
            "Failed to set label (ioctl unsupported, udisks2 failed: {})",
            stderr.trim()
        )))
    }
}

/// Try setting a filesystem label via the `FS_IOC_SETFSLABEL` ioctl.
///
/// This works on mounted filesystems for ext4 (kernel 5.17+), btrfs, xfs,
/// f2fs, and FAT/vfat (kernel 7.0+). Returns `Err` with ENOTTY if the
/// filesystem doesn't support the ioctl.
#[cfg(target_os = "linux")]
fn set_label_via_ioctl(mount_point: &Path, label: &str) -> Result<(), std::io::Error> {
    use std::os::unix::io::AsRawFd;

    // FS_IOC_SETFSLABEL = _IOW(0x94, 50, char[FSLABEL_MAX])
    // _IOW(type=0x94, nr=50, size=256) = (1<<30)|(256<<16)|(0x94<<8)|50
    const FS_IOC_SETFSLABEL: libc::c_ulong = 0x4100_9432;
    const FSLABEL_MAX: usize = 256;

    let file = std::fs::File::open(mount_point)?;
    let mut buf = [0u8; FSLABEL_MAX];
    let bytes = label.as_bytes();
    if bytes.len() >= FSLABEL_MAX {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Label too long",
        ));
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    // buf is already zero-terminated since initialized to 0

    let ret = unsafe { libc::ioctl(file.as_raw_fd(), FS_IOC_SETFSLABEL, buf.as_ptr()) };
    if ret < 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(target_os = "linux"))]
pub fn set_filesystem_label(
    _mount_point: &Path,
    _label: &str,
    _filesystem: FilesystemType,
) -> Result<(), UsbError> {
    log::warn!("Filesystem label setting not supported on this platform");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_the_device_of_a_stick_with_a_space_in_its_name() {
        let mounts = "proc /proc proc rw 0 0\n/dev/sda1 /media/dj/MESH\\040DJ exfat rw 0 0\n/dev/sdb /media/dj/B exfat rw 0 0\n";
        let device = |path: &str| block_device_in(mounts, Path::new(path));
        assert_eq!(device("/media/dj/MESH DJ"), Some("/dev/sda1".into()));
        assert_eq!(device("/media/dj/B"), Some("/dev/sdb".into()));
        assert_eq!(device("/media/dj"), None);
        assert_eq!(device("/proc"), None);
    }

    #[test]
    fn long_labels_are_cut_between_characters() {
        assert_eq!(truncate("short", 15), "short");
        assert_eq!(truncate("0123456789abcdefg", 15), "0123456789abcde");
        // The umlaut takes the 15th and 16th byte
        assert_eq!(truncate("0123456789abcd\u{e4}x", 15), "0123456789abcd");
    }

    #[test]
    fn test_refresh_finds_disks() {
        // Just verify we can enumerate disks without panicking
        let disks = Disks::new_with_refreshed_list().unwrap();
        println!("Found {} disks", disks.len());
        for disk in &disks {
            println!(
                "  - {:?} at {:?} ({} bytes available)",
                disk.name(),
                disk.mount_point(),
                disk.available_space()
            );
        }
    }
}
