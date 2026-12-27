//! Time stretcher that can start at an exact position
//!
//! A block-based stretcher is always late: what it puts out now belongs to
//! input it got some 120 ms ago. Tracks are in memory, so the input can be
//! read that much ahead. [`AlignedStretcher::prime`] fills the stretcher with
//! the audio around a position. The next output sample is then exactly that
//! position.

use signalsmith_stretch::Stretch;

use crate::types::SAMPLE_RATE;

/// Longest stretch of output or input handled at once, in frames
const CHUNK: usize = 1024;

/// Time stretcher for interleaved audio with any number of channels
pub struct AlignedStretcher {
    stretch: Stretch,
    channels: usize,
    /// Past input the library wants before a start: one block and one interval
    preroll: usize,
    input: Vec<f32>,
    output: Vec<f32>,
    transpose: f32,
}

impl AlignedStretcher {
    /// Full quality. The work is spread evenly over the callbacks.
    pub fn new(channels: usize) -> Self {
        let stretch = Stretch::preset_default_split(channels as u32, SAMPLE_RATE);
        Self::with(stretch, channels, 0.120 + 0.030)
    }

    /// Cheaper preset for background work
    pub fn new_cheaper(channels: usize) -> Self {
        let stretch = Stretch::preset_cheaper(channels as u32, SAMPLE_RATE);
        Self::with(stretch, channels, 0.100 + 0.040)
    }

    fn with(stretch: Stretch, channels: usize, preroll_secs: f64) -> Self {
        let preroll = (preroll_secs * SAMPLE_RATE as f64).ceil() as usize;
        Self {
            stretch,
            channels,
            preroll,
            input: vec![0.0; preroll.max(CHUNK * 2 + 1) * channels],
            output: vec![0.0; CHUNK * channels],
            transpose: 0.0,
        }
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Input frames between the read position and the current block's centre
    pub fn input_latency(&self) -> usize {
        self.stretch.input_latency()
    }

    /// Output frames between the current block's centre and the output
    pub fn output_latency(&self) -> usize {
        self.stretch.output_latency()
    }

    /// Pitch shift in semitones. Cheap when nothing changes.
    pub fn set_transpose(&mut self, semitones: f32) {
        if semitones != self.transpose {
            self.transpose = semitones;
            self.stretch.set_transpose_factor_semitones(semitones, None);
        }
    }

    /// Fill the stretcher so that the next output frame is `position`.
    ///
    /// `read(offset, frames)` fills `frames` with audio starting `offset`
    /// frames after `position` (negative = before it).
    ///
    /// Returns the offset of the next input frame that [`Self::process`]
    /// expects. No allocation.
    pub fn prime(&mut self, ratio: f64, mut read: impl FnMut(i64, &mut [f32])) -> usize {
        let ch = self.channels;
        self.stretch.reset();

        let mut next = self.input_latency();
        let past = &mut self.input[..self.preroll * ch];
        read(next as i64 - self.preroll as i64, past);
        self.stretch.seek(&*past, ratio);

        // Run through the output latency. This output belongs to the time
        // before `position`.
        let mut remaining = self.output_latency();
        let mut fraction = 0.0;
        while remaining > 0 {
            let frames = remaining.min(CHUNK);
            fraction += frames as f64 * ratio;
            let take = fraction as usize;
            fraction -= take as f64;
            let input = &mut self.input[..take * ch];
            read(next as i64, input);
            self.stretch.process(&*input, &mut self.output[..frames * ch]);
            next += take;
            remaining -= frames;
        }
        next
    }

    /// Stretch or compress `input` to the length of `output` (interleaved)
    pub fn process(&mut self, input: &[f32], output: &mut [f32]) {
        self.stretch.process(input, output);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two short bursts far apart, in every channel
    fn source(channels: usize, bursts: &[usize]) -> Vec<f32> {
        let mut x = vec![0.0; 48_000 * 6 * channels];
        for (i, s) in x.iter_mut().enumerate() {
            *s = 1e-3 * ((i * 7919 % 1000) as f32 / 500.0 - 1.0);
        }
        for &b in bursts {
            for j in 0..200 {
                let v = (-(j as f32) / 40.0).exp() * (j as f32 * 0.8).sin();
                for c in 0..channels {
                    x[(b + j) * channels + c] += v;
                }
            }
        }
        x
    }

    #[test]
    fn output_starts_at_the_primed_position() {
        for channels in [2, 8] {
            let burst = 150_000;
            let x = source(channels, &[burst]);
            for ratio in [1.0, 1.03, 0.97, 1.25] {
                for lead in [0, 5_000] {
                    let position = burst - (lead as f64 * ratio) as usize;
                    let mut s = AlignedStretcher::new(channels);
                    // Old content must not leak into the new start
                    s.prime(1.0, |_, out| out.fill(0.4));
                    let next = s.prime(ratio, |o, out| {
                        let at = (position as i64 + o) as usize * channels;
                        out.copy_from_slice(&x[at..at + out.len()]);
                    });
                    let (mut read, mut frac) = (position + next, 0.0);
                    let mut out = Vec::new();
                    for _ in 0..40 {
                        frac += 256.0 * ratio;
                        let take = frac as usize;
                        frac -= take as f64;
                        let mut block = vec![0.0; 256 * channels];
                        s.process(&x[read * channels..(read + take) * channels], &mut block);
                        read += take;
                        out.extend(block.iter().skip(channels - 1).step_by(channels).copied());
                    }
                    let heard = out.iter().position(|s| s.abs() > 0.3).expect("burst not heard");
                    // The burst itself is smeared a little when stretched
                    assert!(
                        (heard as i64 - lead as i64).abs() <= 48,
                        "{channels} channels, ratio {ratio}: expected at {lead}, heard at {heard}"
                    );
                }
            }
        }
    }

    #[test]
    fn is_transparent_at_original_speed() {
        let x: Vec<f32> = (0..48_000 * 2)
            .flat_map(|i| {
                let t = i as f32 / 48_000.0;
                let v = 0.4 * (t * 440.0 * 6.283).sin() + 0.3 * (t * 61.0 * 6.283).sin();
                [v, -v]
            })
            .collect();
        let mut s = AlignedStretcher::new(2);
        let position = 20_000;
        let mut read = position + s.prime(1.0, |o, out| {
            let at = (position as i64 + o) as usize * 2;
            out.copy_from_slice(&x[at..at + out.len()]);
        });
        let (mut err, mut sig) = (0.0_f64, 0.0_f64);
        for b in 0..100 {
            let mut out = vec![0.0; 512];
            s.process(&x[read * 2..(read + 256) * 2], &mut out);
            read += 256;
            for (i, v) in out.iter().enumerate() {
                let want = x[(position + b * 256) * 2 + i];
                err += ((v - want) as f64).powi(2);
                sig += (want as f64).powi(2);
            }
        }
        let snr = 10.0 * (sig / err).log10();
        assert!(snr > 45.0, "{snr:.1} dB");
    }
}
