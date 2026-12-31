//! Runs the engine for a sound card callback
//!
//! Everything inside Mesh runs at 48 kHz ([`SAMPLE_RATE`]): stored tracks,
//! positions, effects and plugins. When the sound card runs at 48 kHz too,
//! the engine's output goes straight to it. For any other rate, master and
//! cue are converted here, at the very end.

use rubato::audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{Async, FixedAsync, Resampler, SincInterpolationParameters, SincInterpolationType, WindowFunction};

use super::config::MAX_BUFFER_SIZE;
use super::error::{AudioError, AudioResult};
use crate::engine::{AudioEngine, EngineCommand};
use crate::types::{StereoBuffer, StereoSample, SAMPLE_RATE};

/// Engine buffer size when the output is converted
const ENGINE_BLOCK: usize = 256;
/// Length of the conversion filter in samples
const FILTER_LEN: usize = 128;
/// Master and cue, left and right
const CHANNELS: usize = 4;

/// The engine with its command queues and output buffers
pub(super) struct EngineOutput {
    engine: AudioEngine,
    command_rx: rtrb::Consumer<EngineCommand>,
    /// Timing-critical MIDI commands that bypass the UI
    direct_command_rx: rtrb::Consumer<EngineCommand>,
    master: StereoBuffer,
    cue: StereoBuffer,
    converter: Option<Converter>,
    device_rate: u32,
}

impl EngineOutput {
    /// `device_rate`: sample rate of the sound card
    pub fn new(
        engine: AudioEngine,
        command_rx: rtrb::Consumer<EngineCommand>,
        direct_command_rx: rtrb::Consumer<EngineCommand>,
        device_rate: u32,
    ) -> AudioResult<Self> {
        let converter = if device_rate == SAMPLE_RATE {
            None
        } else {
            log::info!("Sound card runs at {device_rate} Hz, converting from {SAMPLE_RATE} Hz at the output");
            Some(Converter::new(device_rate)?)
        };
        Ok(Self {
            engine,
            command_rx,
            direct_command_rx,
            master: StereoBuffer::silence(MAX_BUFFER_SIZE),
            cue: StereoBuffer::silence(MAX_BUFFER_SIZE),
            converter,
            device_rate,
        })
    }

    /// Latency of the conversion in engine samples
    pub fn latency(&self) -> u64 {
        self.converter.as_ref().map_or(0, Converter::latency)
    }

    /// Produce the next `frames` for the sound card, see [`Self::master`] and
    /// [`Self::cue`]
    pub fn process(&mut self, frames: usize) {
        crate::rt::pin_audio_callback();
        let begin = std::time::Instant::now();
        self.produce(frames);
        self.engine.end_callback(begin, std::time::Duration::from_secs_f64(frames as f64 / self.device_rate as f64));
    }

    fn produce(&mut self, frames: usize) {
        let Some(mut converter) = self.converter.take() else {
            self.run_engine(frames);
            return;
        };
        while converter.available() < frames {
            self.run_engine(ENGINE_BLOCK);
            converter.push(&self.master, &self.cue);
        }
        self.master.set_len_from_capacity(frames);
        self.cue.set_len_from_capacity(frames);
        converter.pop(&mut self.master, &mut self.cue);
        self.converter = Some(converter);
    }

    fn run_engine(&mut self, frames: usize) {
        self.master.set_len_from_capacity(frames);
        self.cue.set_len_from_capacity(frames);
        self.engine.process_commands(&mut self.command_rx);
        self.engine.process_commands(&mut self.direct_command_rx);
        self.engine.process(&mut self.master, &mut self.cue);

        // Recordings get the engine's output, always at 48 kHz
        let master = &self.master;
        self.engine.recording_producers.retain_mut(|producer| {
            for &sample in master.iter() {
                if producer.push(sample).is_err() {
                    break; // Full: drop rather than block
                }
            }
            !producer.is_abandoned()
        });
    }

    pub fn master(&self) -> &[StereoSample] {
        self.master.as_slice()
    }

    pub fn cue(&self) -> &[StereoSample] {
        self.cue.as_slice()
    }
}

/// Converts master and cue together, so they stay aligned.
/// Allocates only when created.
struct Converter {
    resampler: Async<f32>,
    input: Vec<Vec<f32>>,
    output: Vec<Vec<f32>>,
    /// Converted frames that are still to be played
    ready: Vec<[f32; CHANNELS]>,
    device_rate: u32,
}

impl Converter {
    fn new(device_rate: u32) -> AudioResult<Self> {
        let window = WindowFunction::BlackmanHarris2;
        let filter = SincInterpolationParameters {
            sinc_len: FILTER_LEN,
            f_cutoff: None, // the highest one without audible aliasing
            interpolation: SincInterpolationType::Cubic,
            oversampling_factor: 256,
            window,
        };
        let ratio = device_rate as f64 / SAMPLE_RATE as f64;
        let resampler = Async::new_sinc(ratio, 1.0, &filter, ENGINE_BLOCK, CHANNELS, FixedAsync::Input)
            .map_err(|e| AudioError::ConfigError(format!("Cannot convert to {device_rate} Hz: {e}")))?;
        Ok(Self {
            input: vec![vec![0.0; ENGINE_BLOCK]; CHANNELS],
            output: vec![vec![0.0; resampler.output_frames_max()]; CHANNELS],
            ready: Vec::with_capacity(MAX_BUFFER_SIZE + resampler.output_frames_max()),
            resampler,
            device_rate,
        })
    }

    fn latency(&self) -> u64 {
        let delay = self.resampler.output_delay() as u64 * SAMPLE_RATE as u64 / self.device_rate as u64;
        // On average, half an engine block waits here as well
        delay + ENGINE_BLOCK as u64 / 2
    }

    fn available(&self) -> usize {
        self.ready.len()
    }

    fn push(&mut self, master: &StereoBuffer, cue: &StereoBuffer) {
        for (i, (m, c)) in master.iter().zip(cue.iter()).enumerate() {
            for (channel, value) in self.input.iter_mut().zip([m.left, m.right, c.left, c.right]) {
                channel[i] = value;
            }
        }
        let out_len = self.output[0].len();
        // Cannot fail: all buffers have the sizes the resampler asked for
        let result = SequentialSliceOfVecs::new(&self.input, CHANNELS, ENGINE_BLOCK)
            .ok()
            .zip(SequentialSliceOfVecs::new_mut(&mut self.output, CHANNELS, out_len).ok())
            .and_then(|(input, mut output)| self.resampler.process_into_buffer(&input, &mut output, None).ok());
        if let Some((_, frames)) = result {
            let out = &self.output;
            // The filter can pass 0 dBFS a little at a limited peak
            self.ready.extend((0..frames).map(|i| std::array::from_fn(|ch| out[ch][i].clamp(-1.0, 1.0))));
        }
    }

    fn pop(&mut self, master: &mut StereoBuffer, cue: &mut StereoBuffer) {
        let frames = master.len();
        for ((m, c), f) in master.iter_mut().zip(cue.iter_mut()).zip(self.ready.drain(..frames)) {
            *m = StereoSample::new(f[0], f[1]);
            *c = StereoSample::new(f[2], f[3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, rate: f64, i: usize) -> f32 {
        0.5 * (i as f64 * hz * std::f64::consts::TAU / rate).sin() as f32
    }

    #[test]
    fn converted_output_keeps_pitch_and_alignment() {
        for rate in [44_100_u32, 88_200, 96_000] {
            let mut converter = Converter::new(rate).unwrap();
            let mut position = 0;
            let mut out: Vec<(f32, f32)> = Vec::new();
            // Odd callback sizes
            while out.len() < rate as usize {
                let frames = 441;
                while converter.available() < frames {
                    let block: Vec<StereoSample> = (position..position + ENGINE_BLOCK)
                        .map(|i| {
                            let v = tone(1_000.0, 48_000.0, i);
                            StereoSample::new(v, v)
                        })
                        .collect();
                    position += ENGINE_BLOCK;
                    let block = StereoBuffer::from_vec(block);
                    converter.push(&block, &block);
                }
                let (mut m, mut c) = (StereoBuffer::silence(frames), StereoBuffer::silence(frames));
                converter.pop(&mut m, &mut c);
                out.extend(m.iter().zip(c.iter()).map(|(m, c)| (m.left, c.right)));
            }
            assert!(out.iter().all(|(m, c)| m == c), "master and cue differ");
            // Compare with the same tone at the device's rate, for the best phase.
            // Half a second is a whole number of periods, which this needs.
            let tail = &out[rate as usize / 2..rate as usize];
            let (mut re, mut im, mut total) = (0.0_f64, 0.0_f64, 0.0_f64);
            for (i, (v, _)) in tail.iter().enumerate() {
                let p = i as f64 * 1_000.0 * std::f64::consts::TAU / rate as f64;
                re += *v as f64 * p.cos();
                im += *v as f64 * p.sin();
                total += (*v as f64).powi(2);
            }
            let wanted = 2.0 * (re * re + im * im) / tail.len() as f64;
            let rest = 10.0 * ((total - wanted).max(1e-12) / wanted).log10();
            assert!(rest < -110.0, "{rate} Hz: {rest:.1} dB of other content");
        }
    }
}
