//! 8-channel FLAC export (audio-only, lossless compression)
//!
//! Exports stem buffers to the mesh format:
//! - 8 channels (4 stereo stems interleaved)
//! - 48 kHz, 16-bit (professional audio standard)
//! - FLAC lossless compression (~58% size reduction vs WAV)
//!
//! All metadata (BPM, key, cue points, loops, etc.) is stored in the database,
//! NOT in the audio file.
//!
//! The import converts stems to SAMPLE_RATE and applies headroom gain before
//! calling this, so samples above full scale should not reach it.

use anyhow::{bail, Context, Result};
use flacenc::component::BitRepr;
use flacenc::error::Verify;
use mesh_core::audio_file::StemBuffers;
use mesh_core::types::SAMPLE_RATE;
use std::path::Path;

/// Bit depth of stored stem files. `flacenc` encodes 24-bit too, and the
/// reader accepts it, so changing this is enough to store 24-bit files.
pub const STORED_BIT_DEPTH: u32 = 16;

/// Export stem buffers to an 8-channel FLAC file (audio only)
///
/// # Arguments
/// * `path` - Output file path
/// * `buffers` - Stem buffers at SAMPLE_RATE (48 kHz)
/// * `sample_rate` - Sample rate of `buffers`; must equal SAMPLE_RATE
///
/// All metadata (BPM, key, cue points, loops) should be stored in the database.
pub fn export_stem_file(path: &Path, buffers: &StemBuffers, sample_rate: u32) -> Result<()> {
    log::info!("export_stem_file: Starting FLAC export to {:?}", path);
    log::info!("  Buffer length: {} samples @ {} Hz", buffers.len(), sample_rate);

    if sample_rate != SAMPLE_RATE {
        bail!(
            "export_stem_file: stems must be converted to {} Hz before export (got {} Hz)",
            SAMPLE_RATE,
            sample_rate
        );
    }

    let num_samples = buffers.len();
    let num_channels = 8usize;

    // Interleave f32 stems into i32 buffer (STORED_BIT_DEPTH range)
    // Order: Vocals L, Vocals R, Drums L, Drums R, Bass L, Bass R, Other L, Other R
    log::info!("  Interleaving {} samples x {} channels...", num_samples, num_channels);
    let mut quantizer = Quantizer::new(STORED_BIT_DEPTH);
    let mut interleaved = vec![0i32; num_samples * num_channels];
    for i in 0..num_samples {
        let base = i * num_channels;
        interleaved[base]     = quantizer.quantize(buffers.vocals[i].left);
        interleaved[base + 1] = quantizer.quantize(buffers.vocals[i].right);
        interleaved[base + 2] = quantizer.quantize(buffers.drums[i].left);
        interleaved[base + 3] = quantizer.quantize(buffers.drums[i].right);
        interleaved[base + 4] = quantizer.quantize(buffers.bass[i].left);
        interleaved[base + 5] = quantizer.quantize(buffers.bass[i].right);
        interleaved[base + 6] = quantizer.quantize(buffers.other[i].left);
        interleaved[base + 7] = quantizer.quantize(buffers.other[i].right);
    }
    if quantizer.clipped > 0 {
        log::warn!(
            "export_stem_file: {} samples above full scale were clipped (peak {:.3}); \
             the import's headroom gain should have prevented this",
            quantizer.clipped,
            quantizer.peak
        );
    }

    // Configure FLAC encoder
    let config = flacenc::config::Encoder::default()
        .into_verified()
        .map_err(|e| anyhow::anyhow!("FLAC encoder config error: {:?}", e))?;

    // Pad to block-size boundary to work around flacenc bug:
    // encode_with_fixed_block_size() produces malformed final frames when
    // sample count isn't a multiple of block_size (flacenc-rs#242)
    let block_size = config.block_size;
    let remainder = num_samples % block_size;
    if remainder != 0 {
        let padding = block_size - remainder;
        interleaved.extend(std::iter::repeat(0i32).take(padding * num_channels));
        log::info!("  Padded {} silence samples to align to block_size={}", padding, block_size);
    }

    // Create source from interleaved samples
    let source = flacenc::source::MemSource::from_samples(
        &interleaved,
        num_channels,
        STORED_BIT_DEPTH as usize,
        SAMPLE_RATE as usize,
    );

    // Encode
    log::info!("  Encoding FLAC (block_size={})...", config.block_size);
    let flac_stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
        .map_err(|e| anyhow::anyhow!("FLAC encoding failed: {:?}", e))?;

    // Write to bytes
    let mut sink = flacenc::bitsink::ByteSink::new();
    flac_stream.write(&mut sink)
        .map_err(|e| anyhow::anyhow!("FLAC stream write failed: {:?}", e))?;

    // Write to file
    std::fs::write(path, sink.as_slice())
        .with_context(|| format!("Failed to write FLAC file: {:?}", path))?;

    let file_size = sink.as_slice().len();
    let raw_size = num_samples * num_channels * (STORED_BIT_DEPTH as usize / 8);
    log::info!(
        "export_stem_file: FLAC export complete, {} samples, {:.1} MB ({:.1}% of raw)",
        num_samples,
        file_size as f64 / (1024.0 * 1024.0),
        file_size as f64 / raw_size as f64 * 100.0
    );
    Ok(())
}

/// Converts f32 samples to integers of a given bit depth, rounding to the
/// nearest value. Full scale 1.0 maps to the largest positive code, so a
/// track normalised to peak 1.0 is never clipped. Values beyond the integer
/// range are clamped and counted.
struct Quantizer {
    scale: f32,
    min: i32,
    max: i32,
    clipped: u64,
    peak: f32,
}

impl Quantizer {
    fn new(bits: u32) -> Self {
        let max = (1i32 << (bits - 1)) - 1;
        Self { scale: max as f32, min: -max - 1, max, clipped: 0, peak: 0.0 }
    }

    #[inline]
    fn quantize(&mut self, sample: f32) -> i32 {
        let value = (sample * self.scale).round();
        if value > self.max as f32 || value < self.min as f32 {
            self.clipped += 1;
            self.peak = self.peak.max(sample.abs());
        }
        // `as` saturates at the i32 range; clamp to the bit depth
        (value as i32).clamp(self.min, self.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_to_nearest() {
        let mut q = Quantizer::new(16);
        // 0.6 LSB rounds up, truncation would give 0
        assert_eq!(q.quantize(0.6 / 32767.0), 1);
        assert_eq!(q.quantize(-0.6 / 32767.0), -1);
        assert_eq!(q.quantize(0.4 / 32767.0), 0);
        assert_eq!(q.quantize(1.0), 32767);
        assert_eq!(q.quantize(-1.0), -32767);
        assert_eq!(q.clipped, 0);
    }

    #[test]
    fn clamps_and_counts_overs() {
        let mut q = Quantizer::new(16);
        assert_eq!(q.quantize(1.5), 32767);
        assert_eq!(q.quantize(-1.5), -32768);
        assert_eq!(q.clipped, 2);
        assert!((q.peak - 1.5).abs() < 1e-6);
    }
}
