//! Separated stem data returned by every splitter

/// Represents separated audio stems (mono, not interleaved)
#[derive(Debug, Clone)]
pub struct StemData {
    /// Sample rate of all stems
    pub sample_rate: u32,
    /// Number of channels (1 = mono, 2 = stereo)
    pub channels: u16,
    /// Vocals stem (lead vocals, backing vocals) - interleaved if stereo
    pub vocals: Vec<f32>,
    /// Drums stem (kick, snare, hats, cymbals) - interleaved if stereo
    pub drums: Vec<f32>,
    /// Bass stem (bass guitar, sub-bass, bass synths) - interleaved if stereo
    pub bass: Vec<f32>,
    /// Other stem (everything else - synths, guitars, FX) - interleaved if stereo
    pub other: Vec<f32>,
}

impl StemData {
    /// Create empty stem data
    pub fn empty(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            channels: 2,
            vocals: Vec::new(),
            drums: Vec::new(),
            bass: Vec::new(),
            other: Vec::new(),
        }
    }

    /// Get the number of samples per channel
    pub fn samples_per_channel(&self) -> usize {
        self.vocals.len() / self.channels as usize
    }

    /// Get total sample count (all channels)
    pub fn len(&self) -> usize {
        self.vocals.len()
    }

    /// Check if stems are empty
    pub fn is_empty(&self) -> bool {
        self.vocals.is_empty()
    }

    /// Duration in seconds
    pub fn duration_secs(&self) -> f64 {
        self.samples_per_channel() as f64 / self.sample_rate as f64
    }

    /// Write all stems to WAV files in a directory
    ///
    /// Creates files named: `{base_name}_(Vocals).wav`, etc.
    /// Returns paths to the created files: (vocals, drums, bass, other)
    pub fn write_to_wav_files(
        &self,
        dir: &std::path::Path,
        base_name: &str,
    ) -> std::io::Result<(
        std::path::PathBuf,
        std::path::PathBuf,
        std::path::PathBuf,
        std::path::PathBuf,
    )> {
        use hound::{SampleFormat, WavSpec, WavWriter};

        let spec = WavSpec {
            channels: self.channels,
            sample_rate: self.sample_rate,
            bits_per_sample: 32,
            sample_format: SampleFormat::Float,
        };

        let write_stem = |stem: &[f32], suffix: &str| -> std::io::Result<std::path::PathBuf> {
            let path = dir.join(format!("{}_({}).wav", base_name, suffix));
            let mut writer = WavWriter::create(&path, spec).map_err(|e| {
                std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
            })?;
            for &sample in stem {
                writer.write_sample(sample).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                })?;
            }
            writer.finalize().map_err(|e| {
                std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
            })?;
            Ok(path)
        };

        let vocals_path = write_stem(&self.vocals, "Vocals")?;
        let drums_path = write_stem(&self.drums, "Drums")?;
        let bass_path = write_stem(&self.bass, "Bass")?;
        let other_path = write_stem(&self.other, "Other")?;

        Ok((vocals_path, drums_path, bass_path, other_path))
    }
}
