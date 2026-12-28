//! Linkwitz-Riley Crossover Filter
//!
//! Splits audio into multiple frequency bands using Linkwitz-Riley 24dB/oct
//! crossover filters. LR24 crossovers sum to unity gain with no phase issues
//! at the crossover frequency.
//!
//! ## How it works
//!
//! A Linkwitz-Riley filter is created by cascading two Butterworth filters.
//! For LR24 (24dB/octave slope), we cascade two 12dB/oct (2-pole) Butterworth
//! filters with Q=0.707 (1/√2).
//!
//! For N bands, we need N-1 crossover frequencies. Each crossover point
//! creates a lowpass and highpass split. Each split also turns the phase of
//! what it splits, so the bands below it get an allpass with the same phase.
//! Without it, three or more bands do not add up to a flat response.

use super::svf::SvfFilter;
use crate::types::{StereoBuffer, StereoSample};

/// Maximum number of bands supported
pub const MAX_BANDS: usize = 8;

/// A single LR24 crossover point (splits into low and high)
///
/// Uses two cascaded 12dB Butterworth filters to achieve 24dB/oct slopes.
#[derive(Clone)]
struct CrossoverPoint {
    /// First stage lowpass
    lp1: SvfFilter,
    /// Second stage lowpass (cascade)
    lp2: SvfFilter,
    /// First stage highpass
    hp1: SvfFilter,
    /// Second stage highpass (cascade)
    hp2: SvfFilter,
    /// Allpass for every band below this crossover
    phase: [SvfFilter; MAX_BANDS - 2],
    /// Crossover frequency in Hz
    frequency: f32,
}

impl CrossoverPoint {
    fn new(frequency: f32) -> Self {
        let mut point = Self {
            lp1: SvfFilter::new(),
            lp2: SvfFilter::new(),
            hp1: SvfFilter::new(),
            hp2: SvfFilter::new(),
            phase: std::array::from_fn(|_| SvfFilter::new()),
            frequency,
        };
        point.set_frequency(frequency);
        point
    }

    fn set_frequency(&mut self, freq: f32) {
        self.frequency = freq.clamp(20.0, 20000.0);
        self.lp1.set_frequency(self.frequency);
        self.lp2.set_frequency(self.frequency);
        self.hp1.set_frequency(self.frequency);
        self.hp2.set_frequency(self.frequency);
        for phase in &mut self.phase {
            phase.set_frequency(self.frequency);
        }
    }

    /// Process and split into (low_band, high_band)
    #[inline]
    fn process(&mut self, input: StereoSample) -> (StereoSample, StereoSample) {
        // Lowpass path: input → LP1 → LP2 (24dB/oct total)
        let lp1 = self.lp1.process(input.left, input.right);
        let low = self.lp2.process(lp1.low_l, lp1.low_r);

        // Highpass path: input → HP1 → HP2 (24dB/oct total)
        let hp1 = self.hp1.process(input.left, input.right);
        let high = self.hp2.process(hp1.high_l, hp1.high_r);

        (
            StereoSample::new(low.low_l, low.low_r),
            StereoSample::new(high.high_l, high.high_r),
        )
    }

    fn reset(&mut self) {
        self.lp1.reset();
        self.lp2.reset();
        self.hp1.reset();
        self.hp2.reset();
        for phase in &mut self.phase {
            phase.reset();
        }
    }
}

/// Linkwitz-Riley 24dB/oct multiband crossover
///
/// Splits audio into 2-8 bands using LR24 crossover filters.
/// The bands sum back to the original signal (unity gain, phase coherent).
///
/// ## Usage
///
/// ```ignore
/// let mut crossover = LinkwitzRileyCrossover::new();
/// crossover.set_band_count(3);
/// crossover.set_frequency(0, 200.0);  // Low/Mid split at 200Hz
/// crossover.set_frequency(1, 2000.0); // Mid/High split at 2kHz
///
/// // Process audio
/// let bands = crossover.process(input_sample);
/// // bands[0] = 20-200Hz, bands[1] = 200-2000Hz, bands[2] = 2000-20kHz
/// ```
pub struct LinkwitzRileyCrossover {
    /// Crossover points (N-1 for N bands)
    crossovers: [CrossoverPoint; MAX_BANDS - 1],
    /// Number of active bands (2-8)
    band_count: usize,
    /// Whether the crossover is enabled
    enabled: bool,
}

impl LinkwitzRileyCrossover {
    /// Create a new crossover with default frequencies
    pub fn new() -> Self {
        // Default crossover frequencies for up to 8 bands
        // These are typical multiband mastering frequencies
        let default_freqs = [100.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];

        let crossovers = std::array::from_fn(|i| {
            CrossoverPoint::new(default_freqs.get(i).copied().unwrap_or(1000.0))
        });

        Self {
            crossovers,
            band_count: 1, // Single band = passthrough (no splitting)
            enabled: false,
        }
    }

    /// Set the number of bands (1-8)
    ///
    /// - 1 band = no splitting (passthrough)
    /// - 2 bands = 1 crossover point
    /// - N bands = N-1 crossover points
    pub fn set_band_count(&mut self, count: usize) {
        self.band_count = count.clamp(1, MAX_BANDS);
        self.enabled = self.band_count > 1;
    }

    /// Get the number of active bands
    pub fn band_count(&self) -> usize {
        self.band_count
    }

    /// Set crossover frequency for a specific crossover point
    ///
    /// Index 0 is between band 0 and band 1, etc.
    pub fn set_frequency(&mut self, crossover_index: usize, frequency: f32) {
        if crossover_index < self.band_count.saturating_sub(1) {
            self.crossovers[crossover_index].set_frequency(frequency);
        }
    }

    /// Get crossover frequency for a specific point
    pub fn frequency(&self, crossover_index: usize) -> f32 {
        self.crossovers
            .get(crossover_index)
            .map(|c| c.frequency)
            .unwrap_or(1000.0)
    }

    /// Check if crossover is enabled (more than 1 band)
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Process a single stereo sample and return band outputs
    ///
    /// Returns an array where only the first `band_count` elements are valid.
    /// If band_count is 1, returns the input unchanged in band 0.
    #[inline]
    pub fn process(&mut self, input: StereoSample) -> [StereoSample; MAX_BANDS] {
        let mut bands = [StereoSample::default(); MAX_BANDS];

        if !self.enabled || self.band_count <= 1 {
            // Passthrough mode
            bands[0] = input;
            return bands;
        }

        // For N bands, we process through N-1 crossover points
        // Each crossover splits into low and high
        //
        // Example for 3 bands with crossovers at 200Hz and 2kHz:
        // 1. Split input at 200Hz → low0, high0
        // 2. Split high0 at 2kHz → low1, high1
        // 3. Band 0 = low0, Band 1 = low1, Band 2 = high1

        let mut current = input;

        for i in 0..(self.band_count - 1) {
            let (low, high) = self.crossovers[i].process(current);
            for (below, phase) in bands[..i].iter_mut().zip(&mut self.crossovers[i].phase) {
                *below = phase.allpass(*below);
            }
            bands[i] = low;
            current = high;
        }

        // Last band gets the remaining high frequencies
        bands[self.band_count - 1] = current;

        bands
    }

    /// Process an entire buffer, writing results to band buffers
    ///
    /// `band_buffers` should have at least `band_count` elements,
    /// each with the same length as `input`.
    pub fn process_buffer(
        &mut self,
        input: &StereoBuffer,
        band_buffers: &mut [StereoBuffer],
    ) {
        let band_count = self.band_count.min(band_buffers.len());

        for (i, sample) in input.iter().enumerate() {
            let bands = self.process(*sample);

            for (b, band_buf) in band_buffers.iter_mut().enumerate().take(band_count) {
                if i < band_buf.len() {
                    band_buf.as_mut_slice()[i] = bands[b];
                }
            }
        }
    }

    /// Reset all filter states (call when starting new audio or after silence)
    pub fn reset(&mut self) {
        for crossover in &mut self.crossovers {
            crossover.reset();
        }
    }
}

impl Default for LinkwitzRileyCrossover {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for LinkwitzRileyCrossover {
    fn clone(&self) -> Self {
        Self {
            crossovers: self.crossovers.clone(),
            band_count: self.band_count,
            enabled: self.enabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::SAMPLE_RATE;

    #[test]
    fn test_crossover_creation() {
        let crossover = LinkwitzRileyCrossover::new();
        assert_eq!(crossover.band_count(), 1);
        assert!(!crossover.is_enabled());
    }

    #[test]
    fn test_crossover_band_count() {
        let mut crossover = LinkwitzRileyCrossover::new();

        crossover.set_band_count(3);
        assert_eq!(crossover.band_count(), 3);
        assert!(crossover.is_enabled());

        crossover.set_band_count(1);
        assert_eq!(crossover.band_count(), 1);
        assert!(!crossover.is_enabled());

        // Clamp to max
        crossover.set_band_count(100);
        assert_eq!(crossover.band_count(), MAX_BANDS);
    }

    #[test]
    fn test_passthrough_mode() {
        let mut crossover = LinkwitzRileyCrossover::new();
        crossover.set_band_count(1);

        let input = StereoSample::new(0.5, -0.5);
        let bands = crossover.process(input);

        assert_eq!(bands[0].left, input.left);
        assert_eq!(bands[0].right, input.right);
    }

    #[test]
    fn test_two_band_split() {
        let mut crossover = LinkwitzRileyCrossover::new();
        crossover.set_band_count(2);
        crossover.set_frequency(0, 1000.0);

        // Process samples to let the filter settle (need many samples for LR24)
        let mut last_sum = 0.0;
        for _ in 0..10000 {
            let input = StereoSample::new(1.0, 1.0);
            let bands = crossover.process(input);
            last_sum = bands[0].left + bands[1].left;
        }

        // After settling, sum should be close to 1.0 (unity gain)
        // LR24 crossovers sum to unity for steady-state DC input
        assert!(
            (last_sum - 1.0).abs() < 0.01,
            "LR24 should sum to unity after settling, got {}",
            last_sum
        );
    }

    #[test]
    fn bands_add_up_flat() {
        for (count, freqs) in [(2, &[250.0][..]), (3, &[200.0, 500.0]), (5, &[100.0, 200.0, 400.0, 3_000.0])] {
            let mut crossover = LinkwitzRileyCrossover::new();
            crossover.set_band_count(count);
            for (i, &f) in freqs.iter().enumerate() {
                crossover.set_frequency(i, f);
            }
            for hz in [50.0_f32, 100.0, 200.0, 300.0, 400.0, 500.0, 1_000.0, 3_000.0, 9_000.0] {
                crossover.reset();
                let mut power = 0.0;
                for i in 0..48_000 {
                    let x = (i as f32 * hz * std::f32::consts::TAU / SAMPLE_RATE as f32).sin();
                    let sum: f32 = crossover.process(StereoSample::new(x, x)).iter().map(|b| b.left).sum();
                    if i >= 24_000 {
                        power += sum * sum / 12_000.0;
                    }
                }
                let db = 10.0 * power.log10();
                assert!(db.abs() < 0.05, "{count} bands: {hz} Hz at {db:.2} dB");
            }
        }
    }

    #[test]
    fn test_frequency_response() {
        let mut crossover = LinkwitzRileyCrossover::new();
        crossover.set_band_count(2);
        crossover.set_frequency(0, 1000.0); // 1kHz crossover

        // Test with DC (0 Hz) - should go entirely to low band
        crossover.reset();
        let mut low_energy = 0.0;
        let mut high_energy = 0.0;

        for _ in 0..10000 {
            let input = StereoSample::new(1.0, 1.0);
            let bands = crossover.process(input);
            low_energy += bands[0].left.abs();
            high_energy += bands[1].left.abs();
        }

        // DC should be mostly in the low band
        assert!(
            low_energy > high_energy * 10.0,
            "DC should be in low band: low={}, high={}",
            low_energy,
            high_energy
        );
    }

    #[test]
    fn test_three_band_frequencies() {
        let mut crossover = LinkwitzRileyCrossover::new();
        crossover.set_band_count(3);
        crossover.set_frequency(0, 200.0);
        crossover.set_frequency(1, 2000.0);

        assert_eq!(crossover.frequency(0), 200.0);
        assert_eq!(crossover.frequency(1), 2000.0);
    }
}
