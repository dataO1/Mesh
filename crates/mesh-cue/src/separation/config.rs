//! Separation configuration types

use serde::{Deserialize, Deserializer, Serialize};

use super::splitter::{splitter, DEFAULT_SPLITTER};

/// Configuration for audio stem separation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeparationConfig {
    /// Which backend to use for separation
    pub backend: BackendType,

    /// Id of the splitter to use (see `splitter::splitters`). Old configs
    /// stored `model: demucs4-stems` or `demucs4-stems-ft`, which load as
    /// Normal. Unknown values also load as Normal, with a warning.
    #[serde(alias = "model", default = "default_splitter", deserialize_with = "deserialize_splitter")]
    pub splitter: String,

    /// Whether to attempt GPU acceleration
    pub use_gpu: bool,

    /// Segment length in seconds for processing (affects memory usage)
    pub segment_length_secs: f64,

    /// Number of random time shifts for improved quality (1-5)
    /// Higher values improve separation quality (~0.2 SDR per shift) but
    /// increase processing time proportionally. Set to 1 to disable.
    #[serde(default = "default_shifts")]
    pub shifts: u8,
}

fn default_shifts() -> u8 {
    1
}

fn default_splitter() -> String {
    DEFAULT_SPLITTER.to_string()
}

/// Map a stored splitter id to a known one
pub fn resolve_splitter_id(stored: &str) -> String {
    match stored {
        // Before splitters: htdemucs, and the removed fine-tuned htdemucs
        "demucs4-stems" | "demucs4-stems-ft" => DEFAULT_SPLITTER.to_string(),
        id if splitter(id).is_some() => id.to_string(),
        unknown => {
            log::warn!("Unknown separation splitter \"{}\" in config, using Normal", unknown);
            DEFAULT_SPLITTER.to_string()
        }
    }
}

fn deserialize_splitter<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let stored = String::deserialize(deserializer)?;
    Ok(resolve_splitter_id(&stored))
}

impl Default for SeparationConfig {
    fn default() -> Self {
        Self {
            backend: BackendType::OnnxRuntime, // ORT is currently the only working backend
            splitter: default_splitter(),
            use_gpu: true, // Try GPU, fall back to CPU
            segment_length_secs: 10.0,
            shifts: 1, // Disabled by default (1 = no averaging)
        }
    }
}

impl SeparationConfig {
    /// Validate configuration values
    pub fn validate(&mut self) {
        // Clamp segment length to reasonable range
        self.segment_length_secs = self.segment_length_secs.clamp(5.0, 60.0);
        // Clamp shifts to reasonable range (1-5)
        self.shifts = self.shifts.clamp(1, 5);
    }

    /// Display name for shifts value
    pub fn shifts_display_name(shifts: u8) -> &'static str {
        match shifts {
            1 => "Off (1×)",
            2 => "Low (2×)",
            3 => "Medium (3×)",
            4 => "High (4×)",
            5 => "Maximum (5×)",
            _ => "Unknown",
        }
    }

    /// Description for shifts value
    pub fn shifts_description(shifts: u8) -> &'static str {
        match shifts {
            1 => "Fastest - no shift averaging",
            2 => "2× slower, slightly better quality",
            3 => "3× slower, better quality",
            4 => "4× slower, high quality",
            5 => "5× slower, best quality (~0.2 SDR improvement)",
            _ => "",
        }
    }
}

/// Available separation backends
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum BackendType {
    /// charon-audio crate - pure Rust implementation
    /// Available when compiled with --features charon-backend
    Charon,

    /// Direct ONNX Runtime via ort crate (recommended)
    #[default]
    OnnxRuntime,
}

impl BackendType {
    /// Display name for UI
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Charon => "Charon (not ready)",
            Self::OnnxRuntime => "ONNX Runtime",
        }
    }

    /// Description for UI
    pub fn description(&self) -> &'static str {
        match self {
            // charon-audio v0.1.0 has placeholder inference - not usable
            Self::Charon => "charon-audio v0.1.0 inference not implemented yet",
            Self::OnnxRuntime => "Direct ONNX Runtime inference - recommended",
        }
    }

    /// Check if this backend is currently available
    pub fn is_available(&self) -> bool {
        match self {
            // charon-audio v0.1.0 has placeholder inference (returns input copies)
            // Real inference not implemented yet - use OrtBackend instead
            Self::Charon => false,
            Self::OnnxRuntime => true,
        }
    }

    /// All backend types (for UI enumeration)
    pub fn all() -> &'static [Self] {
        &[Self::OnnxRuntime, Self::Charon]
    }

    /// Only available backends (for UI selection)
    pub fn available() -> Vec<Self> {
        Self::all().iter().copied().filter(|b| b.is_available()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(model_line: &str) -> SeparationConfig {
        let yaml = format!(
            "backend: onnxruntime\n{}\nuse_gpu: true\nsegment_length_secs: 10.0\nshifts: 1\n",
            model_line
        );
        serde_yaml::from_str(&yaml).unwrap()
    }

    #[test]
    fn old_model_values_load_as_normal() {
        assert_eq!(load("model: demucs4-stems").splitter, "htdemucs");
        assert_eq!(load("model: demucs4-stems-ft").splitter, "htdemucs");
    }

    #[test]
    fn unknown_value_loads_as_normal() {
        assert_eq!(load("splitter: something-new").splitter, "htdemucs");
        assert_eq!(load("model: whatever").splitter, "htdemucs");
    }

    #[test]
    fn missing_value_is_normal_and_known_value_is_kept() {
        assert_eq!(load("").splitter, "htdemucs");
        assert_eq!(load("splitter: htdemucs").splitter, "htdemucs");
    }

    #[test]
    fn roundtrip_writes_splitter() {
        let yaml = serde_yaml::to_string(&SeparationConfig::default()).unwrap();
        assert!(yaml.contains("splitter: htdemucs"), "{yaml}");
    }
}
