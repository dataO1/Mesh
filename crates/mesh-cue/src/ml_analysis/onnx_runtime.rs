//! Finds the ONNX Runtime library in builds that load it at runtime
//!
//! The Windows and Debian packages are built with the `load-dynamic` feature
//! and ship Microsoft's library, because the one `ort` would link needs a
//! newer system. `ort` reads its path from `ORT_DYLIB_PATH`.

/// Make sure ONNX Runtime can be found. Call this before the first `ort` call.
pub fn init() {
    #[cfg(feature = "load-dynamic")]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(set_library_path);
    }
}

#[cfg(feature = "load-dynamic")]
fn set_library_path() {
    use std::path::PathBuf;

    if std::env::var_os("ORT_DYLIB_PATH").is_some() {
        return;
    }
    #[cfg(target_os = "windows")]
    const LIBRARY: &str = "onnxruntime.dll";
    #[cfg(target_os = "macos")]
    const LIBRARY: &str = "libonnxruntime.dylib";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    const LIBRARY: &str = "libonnxruntime.so";

    // Next to the program: Windows zip, Debian package (/usr/lib/mesh)
    let mut folders: Vec<PathBuf> =
        std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from)).into_iter().collect();
    if cfg!(target_os = "linux") {
        folders.push(PathBuf::from("/usr/lib/mesh"));
    }
    match folders.iter().map(|dir| dir.join(LIBRARY)).find(|path| path.exists()) {
        Some(path) => {
            log::info!("ONNX Runtime: {:?}", path);
            std::env::set_var("ORT_DYLIB_PATH", path);
        }
        None => log::warn!("{} not found in {:?}, trying the system's", LIBRARY, folders),
    }
}
