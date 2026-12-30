//! Separation engine: stems.cpp (ggml), loaded at runtime
//!
//! One engine for every system. It runs on the graphics card through Vulkan
//! (AMD, NVIDIA, Intel) and on the processor when there is none, so there
//! are no separate builds per card. The library and its parts sit next to
//! the program (Windows) or in `/usr/lib/mesh/` (Debian package):
//!
//! ```text
//! libstems.so / stems.dll        this interface (libstems_v1.h)
//! stems-ggml, stems-ggml-base    calculation library
//! stems-ggml-cpu-*               one per processor generation
//! stems-ggml-vulkan              graphics cards, skipped without a driver
//! ```
//!
//! Splitters do not use this directly, they ask `SplitContext`.

use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use super::error::{Result, SeparationError};
use super::splitter::{ProgressFn, StereoAudio};

/// Where a model runs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    /// The best graphics card, or the processor if there is none
    Best,
    Cpu,
}

/// How to run a model over a track
#[derive(Debug, Clone, Copy)]
pub struct Passes {
    /// Random time shifts to average (0 = one pass without a shift)
    pub shifts: i32,
    /// Part of a segment that overlaps with the next one (0 to below 1)
    pub overlap: f32,
}

// ─────────────────────────────────────────────────────────────────────────────
// C interface (stems.cpp src/libstems_v1.h, version 1)
// ─────────────────────────────────────────────────────────────────────────────

mod ffi {
    use super::{c_char, c_void};

    pub const ABI_VERSION: u32 = 1;
    pub const MAX_SOURCES: usize = 8;

    pub const OK: i32 = 0;
    pub const CANCELLED: i32 = 3;
    pub const OUT_OF_MEMORY: i32 = 6;

    pub const INTERLEAVED: i32 = 1;

    #[repr(C)]
    pub struct Error {
        pub size: u32,
        pub code: i32,
        pub message: [c_char; 1024],
    }

    #[repr(C)]
    pub struct ContextConfig {
        pub size: u32,
        pub model_path: *const c_char,
        pub device: *const c_char,
        pub cpu_threads: i32,
    }

    #[repr(C)]
    pub struct AudioView {
        pub size: u32,
        pub samples: *const f32,
        pub n_samples: u64,
        pub n_channels: u32,
        pub sample_rate: u32,
        pub layout: i32,
        pub reserved: u32,
    }

    #[repr(C)]
    pub struct Progress {
        pub size: u32,
        pub pass: i32,
        pub total: i32,
        pub fraction: f32,
    }

    pub type ProgressCallback = unsafe extern "C" fn(*mut c_void, *const Progress);
    pub type CancelCallback = unsafe extern "C" fn(*mut c_void) -> i32;

    #[repr(C)]
    pub struct Request {
        pub size: u32,
        pub input: AudioView,
        pub shifts: i32,
        pub overlap: f32,
        pub seed: u32,
        pub on_progress: Option<ProgressCallback>,
        pub should_cancel: Option<CancelCallback>,
        pub callback_user: *mut c_void,
    }

    #[repr(C)]
    pub struct Output {
        pub size: u32,
        pub samples: *mut f32,
        pub n_sources: u32,
        pub n_channels: u32,
        pub n_samples: u64,
        pub sample_rate: u32,
        pub reserved: u32,
    }

    #[repr(C)]
    pub struct ModelInfo {
        pub size: u32,
        pub name: *const c_char,
        pub backend: *const c_char,
        pub n_sources: u32,
        pub source_names: [*const c_char; MAX_SOURCES],
        pub sample_rate: u32,
        pub audio_channels: u32,
        pub n_models: u32,
        pub segment_samples: u32,
        pub architecture: *const c_char,
    }

    #[repr(C)]
    pub struct Api {
        pub size: u32,
        pub abi_version: u32,
        pub runtime_version: unsafe extern "C" fn() -> *const c_char,
        pub error_init: unsafe extern "C" fn(*mut Error),
        pub context_config_init: unsafe extern "C" fn(*mut ContextConfig),
        pub audio_view_init: unsafe extern "C" fn(*mut AudioView),
        pub request_init: unsafe extern "C" fn(*mut Request),
        pub result_init: unsafe extern "C" fn(*mut Output),
        pub model_info_init: unsafe extern "C" fn(*mut ModelInfo),
        pub context_create: unsafe extern "C" fn(*const ContextConfig, *mut *mut c_void, *mut Error) -> i32,
        pub context_destroy: unsafe extern "C" fn(*mut c_void),
        pub model_info: unsafe extern "C" fn(*mut c_void, *mut ModelInfo, *mut Error) -> i32,
        pub separate: unsafe extern "C" fn(*mut c_void, *const Request, *mut Output, *mut Error) -> i32,
        pub result_free: unsafe extern "C" fn(*mut Output),
    }

    /// The interface's rule for its structs: zero it, set `size`, then let
    /// the library fill in the defaults
    macro_rules! init {
        ($type:ty, $init:expr) => {{
            let mut value: $type = std::mem::zeroed();
            value.size = std::mem::size_of::<$type>() as u32;
            $init(&mut value);
            value
        }};
    }
    pub(super) use init;
}

// ─────────────────────────────────────────────────────────────────────────────
// Loading the library
// ─────────────────────────────────────────────────────────────────────────────

/// The loaded engine library. It stays loaded for the life of the process.
struct Engine {
    api: &'static ffi::Api,
}

// The table is constant, and its functions may be called from any thread
unsafe impl Send for Engine {}
unsafe impl Sync for Engine {}

#[cfg(target_os = "windows")]
const LIBRARY: &str = "stems.dll";
#[cfg(target_os = "macos")]
const LIBRARY: &str = "libstems.dylib";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const LIBRARY: &str = "libstems.so";

/// Folders the library is looked for in, in this order
fn library_folders() -> Vec<PathBuf> {
    let mut folders = Vec::new();
    // Development shell and tests
    if let Some(dir) = std::env::var_os("MESH_STEMS_DIR") {
        folders.push(PathBuf::from(dir));
    }
    // Next to the program: Windows zip, Debian package (/usr/lib/mesh)
    if let Some(dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)) {
        folders.push(dir);
    }
    #[cfg(target_os = "linux")]
    folders.push(PathBuf::from("/usr/lib/mesh"));
    // Set by the Nix package at build time
    if let Some(dir) = option_env!("MESH_STEMS_DIR") {
        folders.push(PathBuf::from(dir));
    }
    folders
}

fn load_engine() -> std::result::Result<Engine, String> {
    let folders = library_folders();
    let path = folders
        .iter()
        .map(|dir| dir.join(LIBRARY))
        .find(|path| path.is_file())
        .ok_or_else(|| format!("{LIBRARY} is missing (looked in {folders:?})"))?;

    // SAFETY: this is the library Mesh ships. Loading it runs only its and
    // ggml's own initialisers, and the function has the declared type.
    unsafe {
        #[cfg(target_os = "windows")]
        let library = {
            use libloading::os::windows::{Library, LOAD_WITH_ALTERED_SEARCH_PATH};
            // Finds the engine's other parts in its own folder
            Library::load_with_flags(&path, LOAD_WITH_ALTERED_SEARCH_PATH).map(libloading::Library::from)
        };
        #[cfg(not(target_os = "windows"))]
        let library = libloading::Library::new(&path);
        let library = library.map_err(|e| format!("{} could not be loaded: {}", path.display(), e))?;

        let get_api = *library
            .get::<unsafe extern "C" fn(u32) -> *const ffi::Api>(b"stems_get_api\0")
            .map_err(|e| format!("{} is not a separation engine: {}", path.display(), e))?;
        let api = get_api(ffi::ABI_VERSION);
        if api.is_null() || (*api).abi_version != ffi::ABI_VERSION {
            return Err(format!("{} has an unsupported version", path.display()));
        }
        // Never unloaded: graphics drivers do not survive that reliably
        std::mem::forget(library);
        let engine = Engine { api: &*api };
        log::info!("Separation engine: {} from {}", text((engine.api.runtime_version)()), path.display());
        Ok(engine)
    }
}

fn engine() -> Result<&'static Engine> {
    static ENGINE: OnceLock<std::result::Result<Engine, String>> = OnceLock::new();
    ENGINE.get_or_init(load_engine).as_ref().map_err(|reason| {
        SeparationError::BackendInitFailed(format!("the separation engine is not usable: {reason}"))
    })
}

/// A C string from the library as owned text
unsafe fn text(s: *const c_char) -> String {
    if s.is_null() {
        String::new()
    } else {
        CStr::from_ptr(s).to_string_lossy().into_owned()
    }
}

/// A failed call as Mesh's error
unsafe fn to_error(status: i32, error: &ffi::Error, on_gpu: bool) -> SeparationError {
    let message = text(error.message.as_ptr());
    // Not every graphics driver error reaches the engine as "out of memory"
    let lower = message.to_lowercase();
    let out_of_memory = status == ffi::OUT_OF_MEMORY
        || ["out of memory", "outofdevicememory", "failed to allocate"].iter().any(|p| lower.contains(p));
    match status {
        ffi::CANCELLED => SeparationError::Cancelled,
        _ if on_gpu && out_of_memory => SeparationError::GpuOutOfMemory(message),
        _ if on_gpu => SeparationError::GpuUnavailable(message),
        _ if out_of_memory => SeparationError::SeparationFailed(format!("not enough memory: {message}")),
        _ => SeparationError::SeparationFailed(message),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Models
// ─────────────────────────────────────────────────────────────────────────────

/// An open model on one device
pub struct Model {
    engine: &'static Engine,
    context: *mut c_void,
    backend: String,
    sources: Vec<String>,
}

// A context may move between threads, but only one may use it at a time.
// `separate` takes `&mut self`, so it cannot be used twice at once.
unsafe impl Send for Model {}

impl Model {
    /// Open a GGUF model file
    pub fn open(path: &Path, device: Device) -> Result<Self> {
        let engine = engine()?;
        let path_text = path
            .to_str()
            .and_then(|p| CString::new(p).ok())
            .ok_or_else(|| SeparationError::BackendInitFailed(format!("unusable model path {path:?}")))?;
        let api = engine.api;
        // SAFETY: the structs are set up the way the interface asks for, and
        // everything they point to outlives the calls
        unsafe {
            let mut config = ffi::init!(ffi::ContextConfig, (api.context_config_init));
            config.model_path = path_text.as_ptr();
            config.device = match device {
                Device::Best => std::ptr::null(),
                Device::Cpu => c"cpu".as_ptr(),
            };
            let mut error = ffi::init!(ffi::Error, (api.error_init));
            let mut context = std::ptr::null_mut();
            let status = (api.context_create)(&config, &mut context, &mut error);
            if status != ffi::OK {
                return Err(match to_error(status, &error, device == Device::Best) {
                    SeparationError::SeparationFailed(m) => SeparationError::BackendInitFailed(m),
                    other => other,
                });
            }
            // From here on, dropping it closes the context
            let mut model = Self { engine, context, backend: String::new(), sources: Vec::new() };
            let mut info = ffi::init!(ffi::ModelInfo, (api.model_info_init));
            let status = (api.model_info)(context, &mut info, &mut error);
            if status != ffi::OK {
                return Err(SeparationError::BackendInitFailed(text(error.message.as_ptr())));
            }
            model.backend = text(info.backend);
            let count = (info.n_sources as usize).min(ffi::MAX_SOURCES);
            model.sources = info.source_names[..count].iter().map(|&s| text(s)).collect();
            log::info!("Opened {} on {} (stems: {})", text(info.name), model.backend, model.sources.join(", "));
            Ok(model)
        }
    }

    /// Name of the device it runs on, such as "Vulkan0" or "CPU"
    pub fn backend(&self) -> &str {
        &self.backend
    }

    pub fn on_gpu(&self) -> bool {
        !self.backend.to_ascii_uppercase().starts_with("CPU")
    }

    /// Separate a track. The stems have its rate and length.
    pub fn separate(
        &mut self,
        audio: &StereoAudio,
        passes: Passes,
        progress: Option<&ProgressFn>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Stems> {
        struct Callbacks<'a> {
            progress: Option<&'a ProgressFn>,
            cancel: Option<&'a AtomicBool>,
        }
        unsafe extern "C" fn on_progress(user: *mut c_void, progress: *const ffi::Progress) {
            let callbacks = &*(user as *const Callbacks);
            let fraction = (*progress).fraction;
            if let Some(cb) = callbacks.progress {
                // A panic must not run through the library's own code
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cb(fraction)));
            }
        }
        unsafe extern "C" fn should_cancel(user: *mut c_void) -> i32 {
            let callbacks = &*(user as *const Callbacks);
            callbacks.cancel.is_some_and(|c| c.load(Ordering::Relaxed)) as i32
        }

        if audio.frames() == 0 {
            return Err(SeparationError::SeparationFailed("the file has no audio".to_string()));
        }
        let callbacks = Callbacks { progress, cancel };
        let api = self.engine.api;
        // SAFETY: as in `open`. The callbacks are only called during `separate`.
        unsafe {
            let mut request = ffi::init!(ffi::Request, (api.request_init));
            request.input = ffi::init!(ffi::AudioView, (api.audio_view_init));
            request.input.samples = audio.samples.as_ptr();
            request.input.n_samples = audio.frames() as u64;
            request.input.n_channels = 2;
            request.input.sample_rate = audio.sample_rate;
            request.input.layout = ffi::INTERLEAVED;
            request.shifts = passes.shifts;
            request.overlap = passes.overlap;
            request.on_progress = Some(on_progress);
            request.should_cancel = Some(should_cancel);
            request.callback_user = &callbacks as *const Callbacks as *mut c_void;

            let mut error = ffi::init!(ffi::Error, (api.error_init));
            let output = ffi::init!(ffi::Output, (api.result_init));
            let mut stems = Stems { engine: self.engine, output, sources: self.sources.clone() };
            let status = (api.separate)(self.context, &request, &mut stems.output, &mut error);
            if status != ffi::OK {
                return Err(to_error(status, &error, self.on_gpu()));
            }
            let output = &stems.output;
            if output.samples.is_null()
                || output.n_channels != 2
                || output.n_samples != audio.frames() as u64
                || output.n_sources as usize != stems.sources.len()
            {
                return Err(SeparationError::SeparationFailed(format!(
                    "the engine returned {} stems with {} channels and {} samples for {} samples",
                    output.n_sources,
                    output.n_channels,
                    output.n_samples,
                    audio.frames()
                )));
            }
            Ok(stems)
        }
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        // SAFETY: created by context_create, closed once
        unsafe { (self.engine.api.context_destroy)(self.context) }
    }
}

/// A separated track, in the library's memory
pub struct Stems {
    engine: &'static Engine,
    output: ffi::Output,
    sources: Vec<String>,
}

impl Stems {
    /// The sum of the model's stems with these names, interleaved L/R
    pub fn mix(&self, names: &[&str]) -> Result<Vec<f32>> {
        let frames = self.output.n_samples as usize;
        let mut out = vec![0.0f32; frames * 2];
        for name in names {
            let source = self.sources.iter().position(|s| s == name).ok_or_else(|| {
                SeparationError::SeparationFailed(format!("the model has no stem \"{name}\" ({:?})", self.sources))
            })?;
            for channel in 0..2 {
                // SAFETY: `separate` checked the sizes this index comes from
                let samples = unsafe {
                    std::slice::from_raw_parts(self.output.samples.add((source * 2 + channel) * frames), frames)
                };
                for (frame, &v) in out.chunks_exact_mut(2).zip(samples) {
                    frame[channel] += v;
                }
            }
        }
        Ok(out)
    }
}

impl Drop for Stems {
    fn drop(&mut self) {
        // SAFETY: safe for an empty result too, says the interface
        unsafe { (self.engine.api.result_free)(&mut self.output) }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// GPU check
// ─────────────────────────────────────────────────────────────────────────────

/// A tiny model (untrained, 64 kB) with the steps of the High quality model.
/// Made by tools/separation-models/make_probe.py.
const PROBE_MODEL: &[u8] = include_bytes!("gpu_probe.gguf");

/// What a processor makes of `PROBE_MODEL` and `probe_audio`: every fifth
/// sample as a 32-bit float. Calculating it takes a processor that is busy half
/// a minute. Made by the test `write_the_expected_sound`.
const PROBE_EXPECTED: &[u8] = include_bytes!("gpu_probe_expected.f32");
const PROBE_EXPECTED_STEP: usize = 5;
const PROBE_PASSES: Passes = Passes { shifts: 0, overlap: 0.5 };

static GPU_PROBE: OnceLock<std::result::Result<String, String>> = OnceLock::new();

/// Result of the GPU check, or None while it has not finished.
/// `Ok` holds the device name, `Err` the reason no GPU can be used.
pub fn gpu_status() -> Option<std::result::Result<String, String>> {
    GPU_PROBE.get().cloned()
}

/// Check for real whether separation works on the graphics card: run a tiny
/// model on it and compare the sound with the one from a processor. The result
/// is kept for the life of the process. Takes up to a few seconds.
pub fn probe_gpu() -> std::result::Result<String, String> {
    GPU_PROBE
        .get_or_init(|| {
            let result = run_gpu_probe();
            match &result {
                Ok(device) => log::info!("GPU check: {} works", device),
                Err(reason) => log::info!("GPU check: no usable GPU ({})", reason),
            }
            result
        })
        .clone()
}

fn run_gpu_probe() -> std::result::Result<String, String> {
    // The engine opens models by path only
    let path = std::env::temp_dir().join(format!("mesh-gpu-probe-{}.gguf", std::process::id()));
    std::fs::write(&path, PROBE_MODEL).map_err(|e| format!("could not write {}: {}", path.display(), e))?;
    let result = check_device(&path);
    std::fs::remove_file(&path).ok();
    result
}

fn check_device(model: &Path) -> std::result::Result<String, String> {
    let reason = |e: SeparationError| match e {
        SeparationError::GpuUnavailable(m)
        | SeparationError::GpuOutOfMemory(m)
        | SeparationError::BackendInitFailed(m)
        | SeparationError::SeparationFailed(m) => m,
        other => other.to_string(),
    };
    let mut gpu = Model::open(model, Device::Best).map_err(reason)?;
    if !gpu.on_gpu() {
        return Err("none found. It needs a driver with Vulkan 1.2 or newer".to_string());
    }
    let actual = gpu.separate(&probe_audio(), PROBE_PASSES, None, None).and_then(|s| s.mix(&["probe"])).map_err(reason)?;
    let distance = distance_to_expected(&actual);
    log::debug!("GPU check: {:.0} dB between a processor and {}", distance, gpu.backend());
    // Rounding alone is far below this, wrong calculations are far above
    if distance < 40.0 {
        return Err(format!("{} calculates wrong values. A newer driver may help", gpu.backend()));
    }
    Ok(gpu.backend().to_string())
}

/// `snr_db` between the stored sound and this one
fn distance_to_expected(actual: &[f32]) -> f64 {
    let expected: Vec<f32> = PROBE_EXPECTED.as_chunks::<4>().0.iter().map(|&b| f32::from_le_bytes(b)).collect();
    let actual: Vec<f32> = actual.iter().step_by(PROBE_EXPECTED_STEP).copied().collect();
    snr_db(&expected, &actual)
}

/// Half a second of noise, the same every time
fn probe_audio() -> StereoAudio {
    let mut state = 1u32;
    let samples = (0..44_100)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1u32 << 24) as f32 - 0.5
        })
        .collect();
    StereoAudio { sample_rate: 44_100, samples }
}

/// How far the difference between two signals lies below the first one.
/// Not a number counts as no match at all.
fn snr_db(expected: &[f32], actual: &[f32]) -> f64 {
    let signal: f64 = expected.iter().map(|&x| (x as f64).powi(2)).sum();
    let noise: f64 = expected.iter().zip(actual).map(|(&e, &a)| ((a - e) as f64).powi(2)).sum();
    if expected.len() != actual.len() || !noise.is_finite() || signal <= 0.0 {
        return f64::NEG_INFINITY;
    }
    10.0 * (signal / noise.max(1e-30)).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The struct sizes of libstems_v1.h on 64-bit systems. The library
    /// refuses structs that are smaller than it expects.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn structs_match_the_header() {
        use std::mem::{offset_of, size_of};
        assert_eq!(size_of::<ffi::Error>(), 1032);
        assert_eq!(size_of::<ffi::ContextConfig>(), 32);
        assert_eq!(size_of::<ffi::AudioView>(), 40);
        assert_eq!(size_of::<ffi::Progress>(), 16);
        assert_eq!(size_of::<ffi::Request>(), 88);
        assert_eq!(offset_of!(ffi::Request, on_progress), 64);
        assert_eq!(size_of::<ffi::Output>(), 40);
        assert_eq!(size_of::<ffi::ModelInfo>(), 120);
        assert_eq!(offset_of!(ffi::Api, result_free), 96);
    }

    #[test]
    fn wrong_or_missing_sound_is_no_match() {
        let a = [0.5f32, -0.25, 0.125, 0.0];
        assert!(snr_db(&a, &a) > 200.0);
        assert!(snr_db(&a, &[0.0; 4]) <= 0.0);
        assert!(snr_db(&a, &[f32::NAN; 4]) < 0.0);
        assert!(snr_db(&a, &a[..3]) < 0.0);
        assert!(snr_db(&[0.0; 4], &[0.0; 4]) < 0.0);
    }

    /// Runs wherever the engine is installed (development shell, CI)
    fn probe_file(name: &str) -> Option<PathBuf> {
        if let Err(e) = engine() {
            assert!(std::env::var_os("MESH_STEMS_DIR").is_none(), "{e}");
            eprintln!("skipped: {e}");
            return None;
        }
        // Also a path that is not plain ASCII
        let path = std::env::temp_dir().join(format!("mesh-prüfung-{}-{}.gguf", name, std::process::id()));
        std::fs::write(&path, PROBE_MODEL).unwrap();
        Some(path)
    }

    #[test]
    fn the_engine_separates_reports_and_cancels() {
        let Some(path) = probe_file("engine") else { return };
        let mut model = Model::open(&path, Device::Cpu).unwrap();
        assert!(!model.on_gpu());
        let audio = probe_audio();
        let passes = PROBE_PASSES;

        let last = std::sync::Arc::new(std::sync::Mutex::new(0.0f32));
        let seen = last.clone();
        let progress = move |p: f32| *seen.lock().unwrap() = p;
        let first = model.separate(&audio, passes, Some(&progress), None).unwrap().mix(&["probe"]).unwrap();
        assert_eq!(*last.lock().unwrap(), 1.0);
        assert_eq!(first.len(), audio.samples.len());
        assert!(first.iter().any(|&v| v != 0.0) && first.iter().all(|v| v.is_finite()));
        // Same input, same output
        let second = model.separate(&audio, passes, None, None).unwrap().mix(&["probe"]).unwrap();
        assert_eq!(first, second);

        assert!(model.separate(&audio, passes, None, None).unwrap().mix(&["drums"]).is_err());
        let cancel = AtomicBool::new(true);
        let cancelled = model.separate(&audio, passes, None, Some(&cancel));
        assert!(matches!(cancelled, Err(SeparationError::Cancelled)));
        std::fs::remove_file(&path).ok();
    }

    /// The check is only as good as the sound it compares with
    #[test]
    fn a_processor_makes_the_expected_sound() {
        let Some(path) = probe_file("expected") else { return };
        let mut model = Model::open(&path, Device::Cpu).unwrap();
        let sound = model.separate(&probe_audio(), PROBE_PASSES, None, None).unwrap().mix(&["probe"]).unwrap();
        std::fs::remove_file(&path).ok();
        let distance = distance_to_expected(&sound);
        assert!(distance > 60.0, "{distance} dB");
    }

    /// For a new version of the engine or of the model
    #[test]
    #[ignore = "writes a file"]
    fn write_the_expected_sound() {
        let path = probe_file("write").expect("needs the engine, set MESH_STEMS_DIR");
        let mut model = Model::open(&path, Device::Cpu).unwrap();
        let sound = model.separate(&probe_audio(), PROBE_PASSES, None, None).unwrap().mix(&["probe"]).unwrap();
        std::fs::remove_file(&path).ok();
        let bytes: Vec<u8> = sound.iter().step_by(PROBE_EXPECTED_STEP).flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/separation/gpu_probe_expected.f32"), bytes).unwrap();
    }

    #[test]
    fn a_damaged_model_is_an_error() {
        let Some(path) = probe_file("damaged") else { return };
        std::fs::write(&path, &PROBE_MODEL[..PROBE_MODEL.len() / 2]).unwrap();
        assert!(matches!(Model::open(&path, Device::Cpu), Err(SeparationError::BackendInitFailed(_))));
        std::fs::remove_file(&path).ok();
        assert!(Model::open(&path, Device::Cpu).is_err());
    }

    /// With MESH_TEST_GPU set (CI has a Vulkan device made of software), the
    /// check must find a device that calculates correctly
    #[test]
    fn gpu_check_gives_a_clear_answer() {
        if engine().is_err() {
            return;
        }
        let result = probe_gpu();
        println!("GPU check: {result:?}");
        assert_eq!(gpu_status(), Some(result.clone()));
        if std::env::var_os("MESH_TEST_GPU").is_some() {
            assert!(result.is_ok(), "{result:?}");
        }
    }
}
