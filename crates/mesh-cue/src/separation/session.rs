//! Shared ONNX Runtime session handling for all splitters
//!
//! Splitters never build sessions themselves. They ask `SplitContext` for
//! one with a GPU policy, and the session stays open for the whole batch.

use std::path::Path;
use std::sync::OnceLock;

use ort::session::{builder::GraphOptimizationLevel, Session};

use super::error::{Result, SeparationError};

/// How a splitter uses the GPU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuPolicy {
    /// Try the compiled-in GPU providers, fall back to the CPU if they fail
    Prefer,
    /// GPU only. A provider that fails to register is an error, never a
    /// silent CPU fallback.
    Require,
}

/// Initialize ONNX Runtime for runtime library loading
///
/// When built with `load-dynamic` feature, this sets the ORT_DYLIB_PATH environment
/// variable so ort can find the library at runtime. This enables:
/// - Windows: MinGW builds using MSVC DirectML binaries from Microsoft
/// - Linux: Builds using bundled ONNX Runtime with compatible glibc
///
/// The library is searched for in the following locations:
/// 1. Same directory as executable (bundled with app)
/// 2. /usr/lib/mesh/ (Debian package install location)
#[cfg(feature = "load-dynamic")]
fn init_ort_runtime() {
    use std::sync::Once;
    static ORT_INIT: Once = Once::new();

    ORT_INIT.call_once(|| {
        // Skip if ORT_DYLIB_PATH is already set
        if std::env::var("ORT_DYLIB_PATH").is_ok() {
            log::info!("ORT_DYLIB_PATH already set, using existing value");
            return;
        }

        // Platform-specific library name
        #[cfg(target_os = "windows")]
        let lib_name = "onnxruntime.dll";
        #[cfg(target_os = "linux")]
        let lib_name = "libonnxruntime.so";
        #[cfg(target_os = "macos")]
        let lib_name = "libonnxruntime.dylib";

        // Try multiple locations
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|p| p.to_path_buf()));

        let search_paths: Vec<std::path::PathBuf> = [
            // 1. Same directory as executable (Windows zip distribution)
            exe_dir.as_ref().map(|d| d.join(lib_name)),
            // 2. /usr/lib/mesh/ (Debian package location)
            #[cfg(target_os = "linux")]
            Some(std::path::PathBuf::from("/usr/lib/mesh").join(lib_name)),
            #[cfg(not(target_os = "linux"))]
            None,
        ]
        .into_iter()
        .flatten()
        .collect();

        // Find the first path that exists
        for lib_path in &search_paths {
            if lib_path.exists() {
                log::info!("Setting ORT_DYLIB_PATH to {:?}", lib_path);
                std::env::set_var("ORT_DYLIB_PATH", lib_path);
                return;
            } else {
                log::debug!("ONNX Runtime not found at {:?}", lib_path);
            }
        }

        log::warn!(
            "Could not find ONNX Runtime library. Searched: {:?}. \
             Will try system library paths.",
            search_paths
        );
    });
}

/// Make sure ONNX Runtime can be found before the first `ort` call
pub fn init_runtime() {
    #[cfg(feature = "load-dynamic")]
    init_ort_runtime();
}

/// Name of the GPU execution provider compiled into this build, if any
pub fn gpu_provider_name() -> Option<&'static str> {
    #[cfg(feature = "cuda")]
    {
        return Some("CUDA");
    }
    #[cfg(feature = "directml")]
    {
        return Some("DirectML");
    }
    #[allow(unreachable_code)]
    None
}

/// Open an ONNX session for `model_path`. Returns the session and the name
/// of the provider it runs on.
pub fn open_session(model_path: &Path, policy: GpuPolicy) -> Result<(Session, &'static str)> {
    init_runtime();
    log::info!("Loading ONNX model from {:?} ({:?} GPU)", model_path, policy);
    match policy {
        GpuPolicy::Prefer => open_prefer_gpu(model_path),
        GpuPolicy::Require => {
            let session = open_gpu_only(model_path, |b| b.commit_from_file(model_path))?;
            Ok((session, gpu_provider_name().unwrap_or("GPU")))
        }
    }
}

/// GPU providers in order, CPU fallback. This is the session setup htdemucs
/// always used, moved here unchanged.
fn open_prefer_gpu(model_path: &Path) -> Result<(Session, &'static str)> {
    // Try GPU execution providers first, fall back to CPU if they fail
    // Some models (like HTDemucs hybrid) use operators not supported by DirectML/CUDA
    #[allow(unused_mut)]
    let mut session: Option<Session> = None;
    #[allow(unused_mut, unused_assignments)]
    let mut used_provider = "CPU";

    // CUDA for NVIDIA GPUs (Linux/Windows with CUDA 12+ installed)
    #[cfg(feature = "cuda")]
    if session.is_none() {
        use ort::execution_providers::CUDAExecutionProvider;
        log::info!("Trying CUDA execution provider...");
        match Session::builder()
            .and_then(|b| b.with_execution_providers([CUDAExecutionProvider::default().build()]))
            .and_then(|b| b.with_optimization_level(GraphOptimizationLevel::Level3))
            .and_then(|b| b.commit_from_file(model_path))
        {
            Ok(s) => {
                log::info!("CUDA execution provider initialized successfully");
                session = Some(s);
                used_provider = "CUDA";
            }
            Err(e) => {
                log::warn!("CUDA execution provider failed, will try fallback: {}", e);
            }
        }
    }

    // DirectML for DirectX 12 GPUs (Windows - AMD/NVIDIA/Intel)
    // Note: DirectML has compatibility issues with HTDemucs model (InstanceNorm 3D tensors,
    // ScatterND operators). It will attempt GPU but gracefully fall back to CPU if needed.
    #[cfg(feature = "directml")]
    if session.is_none() {
        use ort::execution_providers::DirectMLExecutionProvider;
        log::info!("Trying DirectML execution provider...");
        match Session::builder()
            .and_then(|b| {
                b.with_execution_providers([DirectMLExecutionProvider::default().build()])
            })
            .and_then(|b| b.with_optimization_level(GraphOptimizationLevel::Level3))
            .and_then(|b| b.commit_from_file(model_path))
        {
            Ok(s) => {
                log::info!("DirectML execution provider initialized successfully");
                session = Some(s);
                used_provider = "DirectML";
            }
            Err(e) => {
                log::warn!("DirectML execution provider failed, falling back to CPU: {}", e);
            }
        }
    }

    // CPU fallback is always available
    let session = match session {
        Some(s) => s,
        None => {
            use ort::execution_providers::CPUExecutionProvider;
            log::info!("Using CPU execution provider");
            used_provider = "CPU";
            Session::builder()
                .map_err(|e| SeparationError::BackendInitFailed(e.to_string()))?
                .with_execution_providers([CPUExecutionProvider::default().build()])
                .map_err(|e| SeparationError::BackendInitFailed(e.to_string()))?
                .with_optimization_level(GraphOptimizationLevel::Level3)
                .map_err(|e| SeparationError::BackendInitFailed(e.to_string()))?
                .commit_from_file(model_path)
                .map_err(|e| {
                    SeparationError::BackendInitFailed(format!("Failed to load ONNX model: {}", e))
                })?
        }
    };

    log::info!("ONNX session created with {} execution provider", used_provider);
    Ok((session, used_provider))
}

/// Build a session on the compiled-in GPU provider with `error_on_failure`,
/// so a provider that cannot register fails instead of running on the CPU.
#[allow(unused_variables)]
fn open_gpu_only(
    model_path: &Path,
    commit: impl FnOnce(ort::session::builder::SessionBuilder) -> ort::Result<Session>,
) -> Result<Session> {
    #[cfg(feature = "cuda")]
    // Grow the memory arena only by what is requested (the default doubles
    // it), so video memory use stays close to what the model needs
    let provider = ort::execution_providers::CUDAExecutionProvider::default()
        .with_arena_extend_strategy(ort::ep::ArenaExtendStrategy::SameAsRequested)
        .build()
        .error_on_failure();
    #[cfg(all(feature = "directml", not(feature = "cuda")))]
    let provider = ort::execution_providers::DirectMLExecutionProvider::default()
        .build()
        .error_on_failure();

    #[cfg(any(feature = "cuda", feature = "directml"))]
    {
        let builder = Session::builder()
            .and_then(|b| b.with_execution_providers([provider]))
            .and_then(|b| b.with_optimization_level(GraphOptimizationLevel::Level3))
            .map_err(|e| SeparationError::GpuUnavailable(e.to_string()))?;
        return commit(builder).map_err(|e| classify_gpu_error(&e.to_string()));
    }

    #[allow(unreachable_code)]
    Err(SeparationError::GpuUnavailable(
        "this build of Mesh has no GPU support".to_string(),
    ))
}

/// Turn a GPU error message into out-of-memory or general GPU failure
pub fn classify_gpu_error(message: &str) -> SeparationError {
    let lower = message.to_lowercase();
    let out_of_memory = [
        "out of memory",
        "failed to allocate",
        "bfcarena",
        "e_outofmemory",
        "8007000e",
        "cudaerrormemoryallocation",
    ]
    .iter()
    .any(|pattern| lower.contains(pattern));
    let reason = short_gpu_reason(message);
    if out_of_memory {
        SeparationError::GpuOutOfMemory(reason)
    } else {
        SeparationError::GpuUnavailable(reason)
    }
}

/// The readable part of an ONNX Runtime GPU error. The raw text carries C++
/// signatures and source paths. The useful part is the CUDA failure text or
/// the library loading error.
fn short_gpu_reason(message: &str) -> String {
    if let Some((_, rest)) = message.rsplit_once("CUDA failure ") {
        // "100: no CUDA-capable device is detected ; GPU=-1 ; ..."
        let text = rest.split(" ; ").next().unwrap_or(rest);
        let text = text.split_once(": ").map_or(text, |(_, t)| t);
        return text.trim().to_string();
    }
    if let Some((_, err)) = message.split_once("with error: ") {
        return err.lines().next().unwrap_or(err).trim().to_string();
    }
    let first_line = message.lines().next().unwrap_or(message).trim();
    if first_line.chars().count() > 200 {
        format!("{}...", first_line.chars().take(200).collect::<String>())
    } else {
        first_line.to_string()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// GPU probe
// ─────────────────────────────────────────────────────────────────────────────

static GPU_PROBE: OnceLock<std::result::Result<&'static str, String>> = OnceLock::new();

/// Result of the GPU check, or None while it has not finished.
/// `Ok` holds the provider name, `Err` the reason no GPU can be used.
pub fn gpu_status() -> Option<std::result::Result<&'static str, String>> {
    GPU_PROBE.get().cloned()
}

/// Check for real whether a GPU session can be opened and run: build a tiny
/// model on the GPU provider with `error_on_failure` and run it once. The
/// result is cached for the life of the process. Blocks for up to a few
/// seconds on first call.
pub fn probe_gpu() -> std::result::Result<&'static str, String> {
    GPU_PROBE
        .get_or_init(|| {
            init_runtime();
            let result = run_gpu_probe();
            match &result {
                Ok(provider) => log::info!("GPU check: {} works", provider),
                Err(reason) => log::info!("GPU check: no usable GPU ({})", reason),
            }
            result
        })
        .clone()
}

fn run_gpu_probe() -> std::result::Result<&'static str, String> {
    let provider = gpu_provider_name().ok_or_else(|| "this build of Mesh has no GPU support".to_string())?;
    let model = probe_model();
    let mut session = open_gpu_only(Path::new("<gpu probe>"), |b| b.commit_from_memory(&model))
        .map_err(|e| match e {
            SeparationError::GpuUnavailable(reason) | SeparationError::GpuOutOfMemory(reason) => reason,
            other => other.to_string(),
        })?;

    let input = ort::value::Tensor::from_array(([4usize], vec![1.0f32, 2.0, 3.0, 4.0]))
        .map_err(|e| e.to_string())?;
    let outputs = session
        .run(ort::inputs!["x" => input])
        .map_err(|e| short_gpu_reason(&e.to_string()))?;
    let (_, y) = outputs["y"].try_extract_tensor::<f32>().map_err(|e| e.to_string())?;
    if y != [2.0, 4.0, 6.0, 8.0] {
        return Err(format!("GPU returned wrong values: {:?}", y));
    }
    Ok(provider)
}

/// A minimal ONNX model, `y = x + x` for a float tensor of 4 elements,
/// encoded by hand (protobuf) so no model file is needed.
fn probe_model() -> Vec<u8> {
    fn varint(mut v: u64, out: &mut Vec<u8>) {
        while v >= 0x80 {
            out.push((v as u8) | 0x80);
            v >>= 7;
        }
        out.push(v as u8);
    }
    fn int_field(field: u64, v: u64, out: &mut Vec<u8>) {
        varint(field << 3, out);
        varint(v, out);
    }
    fn bytes_field(field: u64, bytes: &[u8], out: &mut Vec<u8>) {
        varint((field << 3) | 2, out);
        varint(bytes.len() as u64, out);
        out.extend_from_slice(bytes);
    }
    fn value_info(name: &str) -> Vec<u8> {
        let mut dim = Vec::new();
        int_field(1, 4, &mut dim); // dim_value
        let mut shape = Vec::new();
        bytes_field(1, &dim, &mut shape); // dim
        let mut tensor = Vec::new();
        int_field(1, 1, &mut tensor); // elem_type FLOAT
        bytes_field(2, &shape, &mut tensor); // shape
        let mut ty = Vec::new();
        bytes_field(1, &tensor, &mut ty); // tensor_type
        let mut info = Vec::new();
        bytes_field(1, name.as_bytes(), &mut info); // name
        bytes_field(2, &ty, &mut info); // type
        info
    }

    let mut node = Vec::new();
    bytes_field(1, b"x", &mut node); // input
    bytes_field(1, b"x", &mut node); // input
    bytes_field(2, b"y", &mut node); // output
    bytes_field(4, b"Add", &mut node); // op_type

    let mut graph = Vec::new();
    bytes_field(1, &node, &mut graph); // node
    bytes_field(2, b"gpu_probe", &mut graph); // name
    bytes_field(11, &value_info("x"), &mut graph); // input
    bytes_field(12, &value_info("y"), &mut graph); // output

    let mut opset = Vec::new();
    int_field(2, 17, &mut opset); // version

    let mut model = Vec::new();
    int_field(1, 8, &mut model); // ir_version
    bytes_field(7, &graph, &mut model); // graph
    bytes_field(8, &opset, &mut model); // opset_import
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_model_runs_on_cpu() {
        init_runtime();
        let mut session = Session::builder().unwrap().commit_from_memory(&probe_model()).unwrap();
        let input = ort::value::Tensor::from_array(([4usize], vec![1.0f32, 2.0, 3.0, 4.0])).unwrap();
        let outputs = session.run(ort::inputs!["x" => input]).unwrap();
        let (_, y) = outputs["y"].try_extract_tensor::<f32>().unwrap();
        assert_eq!(y, [2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn out_of_memory_is_recognised() {
        assert!(matches!(
            classify_gpu_error("CUDA failure 2: out of memory ; GPU=0"),
            SeparationError::GpuOutOfMemory(_)
        ));
        assert!(matches!(
            classify_gpu_error("DirectML: E_OUTOFMEMORY (0x8007000E)"),
            SeparationError::GpuOutOfMemory(_)
        ));
        assert!(matches!(
            classify_gpu_error("Failed to load library libonnxruntime_providers_cuda.so"),
            SeparationError::GpuUnavailable(_)
        ));
    }
}

#[cfg(test)]
mod reason_tests {
    use super::short_gpu_reason;

    #[test]
    fn extracts_cuda_failure_text() {
        let raw = "/src/cuda_call.cc:121 std::conditional_t<...> CUDA failure 100: no CUDA-capable device is detected ; GPU=-1 ; hostname=x ; file=y";
        assert_eq!(short_gpu_reason(raw), "no CUDA-capable device is detected");
    }

    #[test]
    fn extracts_library_error() {
        let raw = "provider_bridge_ort.cc:1844 [ONNXRuntimeError] : 1 : FAIL : Failed to load library libonnxruntime_providers_cuda.so with error: libcublasLt.so.12: cannot open shared object file: No such file or directory\n";
        assert_eq!(short_gpu_reason(raw), "libcublasLt.so.12: cannot open shared object file: No such file or directory");
    }
}
