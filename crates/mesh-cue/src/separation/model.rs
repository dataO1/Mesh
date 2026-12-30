//! Model management for stem separation
//!
//! Downloads the model files a splitter lists on first use and caches them
//! in `~/.cache/mesh-cue/models/`. Downloads are checked against
//! Content-Length, the file's known size and its SHA-256 when given.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::error::{Result, SeparationError};
use super::splitter::ModelFile;

/// Download progress callback (0.0 to 1.0)
pub type DownloadProgress = Box<dyn Fn(f32) + Send + Sync>;

/// Manages model downloads and caching
pub struct ModelManager {
    /// Directory where models are cached
    cache_dir: PathBuf,
}

impl ModelManager {
    /// Create a new ModelManager with the default cache directory
    ///
    /// Default location: `~/.cache/mesh-cue/models/`
    pub fn new() -> Result<Self> {
        let cache_dir = Self::default_cache_dir()?;
        Ok(Self { cache_dir })
    }

    /// Create a ModelManager with a custom cache directory
    pub fn with_cache_dir(cache_dir: PathBuf) -> Self {
        Self { cache_dir }
    }

    /// Get the default cache directory
    fn default_cache_dir() -> Result<PathBuf> {
        let base = dirs::cache_dir().ok_or_else(|| {
            SeparationError::InvalidConfig("Could not determine cache directory".to_string())
        })?;
        Ok(base.join("mesh-cue").join("models"))
    }

    /// Local path of a model file
    pub fn path(&self, file: &ModelFile) -> PathBuf {
        self.cache_dir.join(file.name)
    }

    /// Whether all files are in the cache
    pub fn is_available(&self, files: &[ModelFile]) -> bool {
        files.iter().all(|f| self.path(f).exists())
    }

    /// Download the files that are missing and return the local paths of
    /// all of them, in the same order. Progress covers the files to download,
    /// weighted by size where sizes are known.
    pub fn ensure(&self, files: &[ModelFile], progress: Option<DownloadProgress>) -> Result<Vec<PathBuf>> {
        let paths: Vec<PathBuf> = files.iter().map(|f| self.path(f)).collect();
        let missing: Vec<(&ModelFile, &PathBuf)> =
            files.iter().zip(&paths).filter(|(_, p)| !p.exists()).collect();

        if missing.is_empty() {
            log::debug!("Model files present: {:?}", paths);
            self.remove_replaced(files);
            if let Some(cb) = &progress {
                cb(1.0);
            }
            return Ok(paths);
        }

        // Weight each file by its size, or equally when a size is unknown
        let weights: Vec<f64> = missing
            .iter()
            .map(|(f, _)| f.size.map(|s| s as f64).unwrap_or(0.0))
            .collect();
        let total: f64 = weights.iter().sum();
        let weights: Vec<f64> = if total > 0.0 && weights.iter().all(|&w| w > 0.0) {
            weights.iter().map(|w| w / total).collect()
        } else {
            vec![1.0 / missing.len() as f64; missing.len()]
        };

        let progress = progress.map(std::sync::Arc::new);
        let mut done = 0.0f64;
        for ((file, path), weight) in missing.iter().zip(&weights) {
            log::info!("Downloading model file {} from {}", file.name, file.url);
            let file_progress: Option<DownloadProgress> = progress.clone().map(|cb| {
                let start = done;
                let weight = *weight;
                Box::new(move |p: f32| cb((start + p as f64 * weight) as f32)) as DownloadProgress
            });
            self.download_file(file, path, file_progress)?;
            done += weight;
        }
        self.remove_replaced(files);

        if let Some(cb) = &progress {
            cb(1.0);
        }
        Ok(paths)
    }

    /// Delete the files of earlier versions that `files` take the place of
    fn remove_replaced(&self, files: &[ModelFile]) {
        for name in files.iter().flat_map(|f| f.replaces) {
            let path = self.cache_dir.join(name);
            if path.is_file() {
                match fs::remove_file(&path) {
                    Ok(()) => log::info!("Deleted {:?}, a newer model file is in use", path),
                    Err(e) => log::warn!("Could not delete the old model file {:?}: {}", path, e),
                }
            }
        }
    }

    /// Download one file to the cache, checking size and hash
    fn download_file(&self, file: &ModelFile, target_path: &Path, progress: Option<DownloadProgress>) -> Result<()> {
        fs::create_dir_all(&self.cache_dir).map_err(SeparationError::Io)?;

        let temp_path = target_path.with_extension("tmp");
        log::info!("Downloading {} to {:?}", file.url, target_path);

        let response = ureq::get(file.url)
            .call()
            .map_err(|e| SeparationError::ModelDownloadFailed(format!("{}: {}", file.name, e)))?;

        let content_length: Option<u64> = response
            .header("Content-Length")
            .and_then(|s| s.parse().ok());
        let expected_len = file.size.or(content_length);

        let mut out = fs::File::create(&temp_path).map_err(SeparationError::Io)?;
        let mut reader = response.into_reader();
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 64 * 1024];
        let mut downloaded: u64 = 0;

        loop {
            let n = reader.read(&mut buffer).map_err(SeparationError::Io)?;
            if n == 0 {
                break;
            }
            out.write_all(&buffer[..n]).map_err(SeparationError::Io)?;
            hasher.update(&buffer[..n]);
            downloaded += n as u64;

            if let (Some(cb), Some(total)) = (&progress, expected_len) {
                cb((downloaded as f32 / total as f32).min(0.99)); // 99% until verified
            }
        }
        out.flush().map_err(SeparationError::Io)?;
        drop(out);

        let fail = |reason: String| {
            fs::remove_file(&temp_path).ok();
            Err(SeparationError::ModelDownloadFailed(format!("{}: {}", file.name, reason)))
        };

        if let Some(expected) = content_length {
            if downloaded != expected {
                return fail(format!("download incomplete: expected {} bytes, got {}", expected, downloaded));
            }
        }
        if let Some(expected) = file.size {
            if downloaded != expected {
                return fail(format!("wrong size: expected {} bytes, got {}", expected, downloaded));
            }
        }
        if let Some(expected) = file.sha256 {
            let actual = format!("{:x}", hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected) {
                return fail(format!("SHA-256 mismatch: expected {}, got {}", expected, actual));
            }
            log::info!("SHA-256 verified for {}", file.name);
        }

        fs::rename(&temp_path, target_path).map_err(SeparationError::Io)?;
        log::info!("Downloaded {} ({} bytes)", file.name, downloaded);

        if let Some(cb) = progress {
            cb(1.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;

    const FILE: ModelFile = ModelFile {
        name: "model.gguf",
        url: "https://example.invalid/model.gguf",
        size: None,
        sha256: None,
        replaces: &["model.onnx"],
    };

    #[test]
    fn test_model_path() {
        let cache_dir = temp_dir().join("mesh-test-models");
        let manager = ModelManager::with_cache_dir(cache_dir.clone());
        assert_eq!(manager.path(&FILE), cache_dir.join("model.gguf"));
    }

    #[test]
    fn test_is_available_false() {
        let manager = ModelManager::with_cache_dir(temp_dir().join("mesh-test-models-nonexistent"));
        assert!(!manager.is_available(&[FILE]));
    }

    #[test]
    fn old_files_go_only_when_the_new_one_is_there() {
        let dir = temp_dir().join(format!("mesh-test-models-replace-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let old = dir.join("model.onnx");
        let other = dir.join("something-else.onnx");
        fs::write(&old, b"old").unwrap();
        fs::write(&other, b"other").unwrap();
        let manager = ModelManager::with_cache_dir(dir.clone());

        assert!(manager.ensure(&[FILE], None).is_err(), "nothing to download from");
        assert!(old.exists());

        fs::write(manager.path(&FILE), b"new").unwrap();
        assert_eq!(manager.ensure(&[FILE], None).unwrap(), vec![dir.join("model.gguf")]);
        assert!(!old.exists());
        assert!(other.exists());
        fs::remove_dir_all(&dir).ok();
    }
}
