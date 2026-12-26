//! Musical key detection using Essentia
//!
//! This module detects the musical key of a track using Essentia's
//! KeyExtractor algorithm, which internally handles HPCP computation
//! and key correlation in one convenient package.

use anyhow::{Context, Result};
use essentia::algorithm::tonal::key_extractor::KeyExtractor;
use essentia::data::GetFromDataContainer;
use essentia::essentia::Essentia;

/// Detect the musical key from audio samples
///
/// Uses Essentia's KeyExtractor algorithm which combines HPCP (Harmonic
/// Pitch Class Profile) computation with key correlation in a single step.
/// The "edma" profile type is used, which is optimized for Electronic Dance Music.
///
/// # Arguments
/// * `samples` - Mono audio samples at 44100 Hz, the rate every caller
///   (import and re-analysis) converts analysis audio to
///
/// # Returns
/// Key string in format like "Am", "C", "F#m", "Bb"
pub fn detect_key(samples: &[f32]) -> Result<String> {
    /// Rate of the analysis audio. KeyExtractor turns FFT bins into Hz with
    /// it, so a wrong value shifts every pitch (48000 for 44.1 kHz audio reads
    /// +1.47 semitones).
    const ANALYSIS_RATE: f32 = 44100.0;
    log::info!("Starting key detection on {} samples", samples.len());

    // Create Essentia instance
    let essentia = Essentia::new();

    // Create and configure KeyExtractor
    // - profile_type: "edma" (Electronic Dance Music Average) for EDM tracks
    // - sample_rate: rate of the analysis audio (44.1 kHz)
    let mut key_algo = essentia
        .create::<KeyExtractor>()
        .profile_type("edma")
        .context("Failed to set profile_type")?
        .sample_rate(ANALYSIS_RATE)
        .context("Failed to set sample_rate")?
        .configure()
        .context("Failed to configure KeyExtractor")?;

    // Run the algorithm with input signal
    let result = key_algo
        .compute(samples)
        .context("KeyExtractor computation failed")?;

    // Extract outputs from result struct
    // key() returns the root note (e.g., "A", "C#", "Bb")
    // scale() returns "major" or "minor"
    let key: String = result
        .key()
        .context("Failed to get key output")?
        .get();

    let scale: String = result
        .scale()
        .context("Failed to get scale output")?
        .get();

    let strength: f32 = result
        .strength()
        .context("Failed to get strength output")?
        .get();

    log::info!(
        "Key detection complete: {} {} (strength: {:.2})",
        key,
        scale,
        strength
    );

    // Format as standard key notation: "Am", "C", "F#m", "Bb", etc.
    let suffix = if scale == "minor" { "m" } else { "" };
    Ok(format!("{}{}", key, suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chords from MIDI notes, 2 s each, with a few harmonics, at 44.1 kHz
    fn chords_44k(chords: &[&[f32]]) -> Vec<f32> {
        let sr = 44100.0f32;
        let mut out = Vec::new();
        for _ in 0..3 {
            for chord in chords {
                for n in 0..(2.0 * sr) as usize {
                    let t = n as f32 / sr;
                    let mut v = 0.0;
                    for (i, &note) in chord.iter().enumerate() {
                        let f = 440.0 * 2f32.powf((note - 69.0) / 12.0);
                        let level = if i == 0 { 1.5 } else { 1.0 };
                        for h in 1..6 {
                            v += (2.0 * std::f32::consts::PI * f * h as f32 * t).sin() / h as f32 * level;
                        }
                    }
                    out.push(v * 0.05);
                }
            }
        }
        out
    }

    #[test]
    fn detects_key_of_44k_audio_at_pitch() {
        // i - iv - v - i in A minor: Am, Dm, Em, Am (bass note first)
        let audio = chords_44k(&[&[45., 57., 60., 64.], &[50., 57., 62., 65.], &[52., 59., 64., 67.], &[45., 57., 60., 64.]]);
        let key = detect_key(&audio).unwrap();
        // A minor or its relative major share the key signature; a pitch
        // shift from a wrong sample rate lands on Bb/B instead
        assert!(key == "Am" || key == "C", "detected {key}");
    }
}
