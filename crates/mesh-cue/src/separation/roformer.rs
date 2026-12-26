//! High quality: BS-Roformer SW (6 stems), run the way UVR 6 runs it
//!
//! None of the htdemucs fixes apply here: no "other" residual, no
//! high-frequency preservation, no shift augmentation. Guitar and piano are
//! summed into "other". The four stems therefore do not add up to the mix
//! exactly (24 to 32 dB below the mix on test tracks), which is intended.
//!
//! The model maps a spectrum to six finished (already masked) spectra:
//! - in  `spec_real`, `spec_imag`: [1, 2, 1025, 1151] (batch, channel, bin, frame)
//! - out `out_spec_real`, `out_spec_imag`: [1, 6, 2, 1025, 1151]
//!
//! Model stem order: 0 bass, 1 drums, 2 other, 3 vocals, 4 guitar, 5 piano.

use ndarray::Array4;
use ort::session::Session;
use ort::value::Tensor;
use realfft::num_complex::Complex;
use realfft::RealFftPlanner;

use super::error::{Result, SeparationError};
use super::session::{classify_gpu_error, GpuPolicy};
use super::splitter::{ModelFile, SplitContext, Splitter, SplitterInfo, StereoAudio};
use super::stems::StemData;

/// FFT size and hop of the model's spectrum
const N_FFT: usize = 2048;
const HOP: usize = 512;
const BINS: usize = N_FFT / 2 + 1; // 1025
/// Chunk length in samples (13.35 s at 44.1 kHz)
const CHUNK: usize = 588_800;
const FRAMES: usize = CHUNK / HOP + 1; // 1151
/// UVR 6 defaults: overlap 2 → step N/2, fade N/10, border N - step
const STEP: usize = CHUNK / 2;
const FADE: usize = CHUNK / 10;
const BORDER: usize = CHUNK - STEP;

/// Number of Mesh stems the chunk loop blends: drums, bass, vocals, other
const OUT_STEMS: usize = 4;

/// The BS-Roformer SW splitter ("High quality")
pub struct BsRoformerSw;

pub static BS_ROFORMER_SW: BsRoformerSw = BsRoformerSw;

const INFO: SplitterInfo = SplitterInfo {
    id: "bs-roformer-sw",
    display_name: "High quality",
    tooltip: "Best separation. Requires a graphics card (GPU) with about 6 GB of free memory and takes longer.",
    sample_rate: 44100,
    requires_gpu: true,
    supports_shifts: false,
    model_files: &[ModelFile {
        name: "bs_roformer_sw_6stem_13s_fp16.onnx",
        url: "https://github.com/dataO1/Mesh/releases/download/models/bs_roformer_sw_6stem_13s_fp16.onnx",
        size: Some(357_936_365),
        sha256: Some("2fd77c88e3fb049eed18d7e3b3c1dbf3c401f61e9c04e58375c557a5a27157fe"),
    }],
};

impl Splitter for BsRoformerSw {
    fn info(&self) -> &SplitterInfo {
        &INFO
    }

    fn split(&self, audio: &StereoAudio, ctx: &mut SplitContext) -> Result<StemData> {
        let progress = ctx.progress;
        let cancel = ctx.cancel;
        // GPU only: never a silent CPU fallback
        let session = ctx.session(0, GpuPolicy::Require)?;

        let (left, right): (Vec<f32>, Vec<f32>) =
            audio.samples.chunks_exact(2).map(|f| (f[0], f[1])).unzip();

        let mut spectrum = Spectrum::new();
        let stems = demix(&left, &right, |chunk_l, chunk_r, out| {
            if cancel.map_or(false, |c| c.load(std::sync::atomic::Ordering::Relaxed)) {
                return Err(SeparationError::Cancelled);
            }
            run_chunk(session, &mut spectrum, chunk_l, chunk_r, out)
        }, |p| {
            if let Some(cb) = progress {
                cb(p);
            }
        })?;

        // Mesh order in `demix` output: drums, bass, vocals, other
        let interleave = |stem: &[Vec<f32>; 2]| -> Vec<f32> {
            stem[0].iter().zip(&stem[1]).flat_map(|(&l, &r)| [l, r]).collect()
        };
        Ok(StemData {
            sample_rate: audio.sample_rate,
            channels: 2,
            drums: interleave(&stems[0]),
            bass: interleave(&stems[1]),
            vocals: interleave(&stems[2]),
            other: interleave(&stems[3]),
        })
    }
}

/// Planar stereo stems: [stem][channel][sample]
type Stems = Vec<[Vec<f32>; 2]>;

/// Model one chunk: CHUNK samples per channel in, OUT_STEMS × 2 × CHUNK out
/// (drums, bass, vocals, other)
fn run_chunk(
    session: &mut Session,
    spectrum: &mut Spectrum,
    left: &[f32],
    right: &[f32],
    out: &mut Stems,
) -> Result<()> {
    let mut real = Array4::<f32>::zeros((1, 2, BINS, FRAMES));
    let mut imag = Array4::<f32>::zeros((1, 2, BINS, FRAMES));
    for (ch, signal) in [left, right].into_iter().enumerate() {
        spectrum.stft(signal, |frame, bin, value| {
            real[[0, ch, bin, frame]] = value.re;
            imag[[0, ch, bin, frame]] = value.im;
        });
    }

    let tensor = |a: Array4<f32>| {
        Tensor::from_array(a)
            .map_err(|e| SeparationError::SeparationFailed(format!("Failed to create input tensor: {}", e)))
    };
    let outputs = session
        .run(ort::inputs!["spec_real" => tensor(real)?, "spec_imag" => tensor(imag)?])
        .map_err(|e| classify_gpu_error(&format!("High quality separation failed: {}", e)))?;
    let extract = |name: &str| {
        outputs[name]
            .try_extract_tensor::<f32>()
            .map(|(_, data)| data)
            .map_err(|e| SeparationError::SeparationFailed(format!("Failed to read {}: {}", name, e)))
    };
    let out_real = extract("out_spec_real")?;
    let out_imag = extract("out_spec_imag")?;
    let expected = 6 * 2 * BINS * FRAMES;
    if out_real.len() != expected || out_imag.len() != expected {
        return Err(SeparationError::SeparationFailed(format!(
            "model returned {} values, expected {}",
            out_real.len(),
            expected
        )));
    }

    // Model stems [bass, drums, other, vocals, guitar, piano] → Mesh stems.
    // The outputs are finished spectra, summed before the (linear) inverse.
    const MAPPING: [&[usize]; OUT_STEMS] = [&[1], &[0], &[3], &[2, 4, 5]];
    let index = |stem: usize, ch: usize, bin: usize, frame: usize| {
        ((stem * 2 + ch) * BINS + bin) * FRAMES + frame
    };
    for (mesh_stem, model_stems) in MAPPING.iter().enumerate() {
        for ch in 0..2 {
            spectrum.istft(
                |frame, bin| {
                    let mut value = Complex::new(0.0, 0.0);
                    for &s in model_stems.iter() {
                        let i = index(s, ch, bin, frame);
                        value.re += out_real[i];
                        value.im += out_imag[i];
                    }
                    value
                },
                &mut out[mesh_stem][ch],
            );
        }
    }
    Ok(())
}

/// The UVR 6 chunk loop with its default settings
///
/// `model` turns one chunk (CHUNK samples per channel) into OUT_STEMS stereo
/// stems of CHUNK samples. Chunks overlap by half and are blended with
/// linear fades of FADE samples. The song is reflect-padded by BORDER on both
/// sides when it is longer than 2 × BORDER.
fn demix(
    left: &[f32],
    right: &[f32],
    mut model: impl FnMut(&[f32], &[f32], &mut Stems) -> Result<()>,
    progress: impl Fn(f32),
) -> Result<Stems> {
    let length = left.len();
    let padded_by = if length > 2 * BORDER { BORDER } else { 0 };
    let padded = [reflect_pad(left, padded_by), reflect_pad(right, padded_by)];
    let total = padded[0].len();

    let mut sum: Stems = (0..OUT_STEMS).map(|_| [vec![0.0f32; total], vec![0.0f32; total]]).collect();
    let mut weight = vec![0.0f32; total];
    let mut chunk_out: Stems = (0..OUT_STEMS).map(|_| [vec![0.0f32; CHUNK], vec![0.0f32; CHUNK]]).collect();
    let mut part = [vec![0.0f32; CHUNK], vec![0.0f32; CHUNK]];

    let chunks = total.div_ceil(STEP).max(1);
    let mut start = 0;
    let mut done = 0;
    while start < total {
        let n = (total - start).min(CHUNK);
        for ch in 0..2 {
            fill_chunk(&padded[ch][start..start + n], &mut part[ch]);
        }

        model(&part[0], &part[1], &mut chunk_out)?;

        let first = start == 0;
        let last = start + STEP >= total;
        for i in 0..n {
            let w = chunk_window(i, first, last);
            weight[start + i] += w;
            for stem in 0..OUT_STEMS {
                for ch in 0..2 {
                    sum[stem][ch][start + i] += chunk_out[stem][ch][i] * w;
                }
            }
        }

        start += STEP;
        done += 1;
        progress(done as f32 / chunks as f32);
    }

    for stem in &mut sum {
        for channel in stem.iter_mut() {
            for (v, &w) in channel.iter_mut().zip(&weight) {
                *v /= w.max(1e-10);
            }
            channel.drain(..padded_by);
            channel.truncate(length);
        }
    }
    Ok(sum)
}

/// Copy a chunk of `src.len()` samples into `dst` (CHUNK long), padding the
/// end by reflection when more than half a chunk is real audio, otherwise
/// with zeros
fn fill_chunk(src: &[f32], dst: &mut [f32]) {
    let n = src.len();
    dst[..n].copy_from_slice(src);
    if n == dst.len() {
        return;
    }
    if n > CHUNK / 2 {
        // Reflection without repeating the edge sample: ..., x[n-2], x[n-1] | x[n-2], x[n-3], ...
        for (k, v) in dst[n..].iter_mut().enumerate() {
            *v = src[n - 2 - k];
        }
    } else {
        dst[n..].fill(0.0);
    }
}

/// Blend weight at sample `i` of a chunk: 1 with linear fades (both end
/// values included, like numpy's linspace) over the first and last FADE
/// samples. No fade-in on the first chunk, no fade-out on the last.
fn chunk_window(i: usize, first: bool, last: bool) -> f32 {
    let step = 1.0 / (FADE - 1) as f32;
    if !first && i < FADE {
        i as f32 * step
    } else if !last && i >= CHUNK - FADE {
        1.0 - (i - (CHUNK - FADE)) as f32 * step
    } else {
        1.0
    }
}

/// Reflect-pad by `pad` samples on both sides, without repeating the edge sample
fn reflect_pad(signal: &[f32], pad: usize) -> Vec<f32> {
    if pad == 0 {
        return signal.to_vec();
    }
    let n = signal.len();
    let mut out = Vec::with_capacity(n + 2 * pad);
    out.extend((1..=pad).rev().map(|k| signal[k]));
    out.extend_from_slice(signal);
    out.extend((1..=pad).map(|k| signal[n - 1 - k]));
    out
}

/// STFT/iSTFT equal to torch.stft / torch.istft with n_fft 2048, hop 512,
/// periodic Hann window, center=True with reflect padding, not normalised,
/// and istft(length=CHUNK)
struct Spectrum {
    fft: std::sync::Arc<dyn realfft::RealToComplex<f32>>,
    ifft: std::sync::Arc<dyn realfft::ComplexToReal<f32>>,
    window: Vec<f32>,
    /// Sum of squared windows over all frames, for the inverse
    envelope: Vec<f32>,
    frame: Vec<f32>,
    bins: Vec<Complex<f32>>,
    scratch_fwd: Vec<Complex<f32>>,
    scratch_inv: Vec<Complex<f32>>,
    padded: Vec<f32>,
    overlap: Vec<f32>,
}

impl Spectrum {
    fn new() -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(N_FFT);
        let ifft = planner.plan_fft_inverse(N_FFT);
        let window: Vec<f32> = (0..N_FFT)
            .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / N_FFT as f64).cos()) as f32)
            .collect();
        let padded_len = CHUNK + N_FFT;
        let mut envelope = vec![0.0f32; padded_len];
        for t in 0..FRAMES {
            for (i, w) in window.iter().enumerate() {
                envelope[t * HOP + i] += w * w;
            }
        }
        Self {
            scratch_fwd: fft.make_scratch_vec(),
            scratch_inv: ifft.make_scratch_vec(),
            bins: fft.make_output_vec(),
            frame: vec![0.0; N_FFT],
            fft,
            ifft,
            window,
            envelope,
            padded: vec![0.0; padded_len],
            overlap: vec![0.0; padded_len],
        }
    }

    /// Forward transform of CHUNK samples, calling `put(frame, bin, value)`
    fn stft(&mut self, signal: &[f32], mut put: impl FnMut(usize, usize, Complex<f32>)) {
        let pad = N_FFT / 2;
        let n = signal.len();
        for k in 0..pad {
            self.padded[pad - 1 - k] = signal[k + 1];
            self.padded[pad + n + k] = signal[n - 2 - k];
        }
        self.padded[pad..pad + n].copy_from_slice(signal);

        for t in 0..FRAMES {
            let start = t * HOP;
            for i in 0..N_FFT {
                self.frame[i] = self.padded[start + i] * self.window[i];
            }
            self.fft
                .process_with_scratch(&mut self.frame, &mut self.bins, &mut self.scratch_fwd)
                .expect("FFT buffer sizes are fixed");
            for (bin, value) in self.bins.iter().enumerate() {
                put(t, bin, *value);
            }
        }
    }

    /// Inverse transform into `out` (CHUNK samples), reading `get(frame, bin)`
    fn istft(&mut self, mut get: impl FnMut(usize, usize) -> Complex<f32>, out: &mut [f32]) {
        self.overlap.fill(0.0);
        let scale = 1.0 / N_FFT as f32;
        for t in 0..FRAMES {
            for bin in 0..BINS {
                self.bins[bin] = get(t, bin);
            }
            // A real signal has no imaginary part at DC and Nyquist (irfft ignores it)
            self.bins[0].im = 0.0;
            self.bins[BINS - 1].im = 0.0;
            self.ifft
                .process_with_scratch(&mut self.bins, &mut self.frame, &mut self.scratch_inv)
                .expect("FFT buffer sizes are fixed");
            let start = t * HOP;
            for i in 0..N_FFT {
                self.overlap[start + i] += self.frame[i] * scale * self.window[i];
            }
        }
        let pad = N_FFT / 2;
        for (i, v) in out.iter_mut().enumerate() {
            *v = self.overlap[pad + i] / self.envelope[pad + i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snr_db(expected: &[f32], actual: &[f32]) -> f64 {
        let signal: f64 = expected.iter().map(|&x| (x as f64).powi(2)).sum();
        let noise: f64 = expected.iter().zip(actual).map(|(&e, &a)| ((a - e) as f64).powi(2)).sum();
        10.0 * (signal / noise.max(1e-300)).log10()
    }

    fn test_signal(len: usize, seed: u32) -> Vec<f32> {
        let mut state = seed;
        (0..len)
            .map(|i| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (state >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
                0.3 * (i as f32 * 0.013).sin() + 0.2 * noise
            })
            .collect()
    }

    #[test]
    fn spectrum_round_trip_is_transparent() {
        let signal = test_signal(CHUNK, 1);
        let mut spectrum = Spectrum::new();
        let mut bins = vec![Complex::new(0.0f32, 0.0); FRAMES * BINS];
        spectrum.stft(&signal, |t, b, v| bins[t * BINS + b] = v);
        let mut out = vec![0.0f32; CHUNK];
        spectrum.istft(|t, b| bins[t * BINS + b], &mut out);
        let snr = snr_db(&signal, &out);
        assert!(snr > 100.0, "round trip error only {snr:.1} dB below the signal");
    }

    /// Dummy model: returns its input as the drums stem
    fn identity(l: &[f32], r: &[f32], out: &mut Stems) -> Result<()> {
        out[0][0].copy_from_slice(l);
        out[0][1].copy_from_slice(r);
        for stem in out.iter_mut().skip(1) {
            stem[0].fill(0.0);
            stem[1].fill(0.0);
        }
        Ok(())
    }

    #[test]
    fn chunk_loop_gives_back_the_input() {
        for len in [CHUNK / 3, CHUNK / 2 + 1000, CHUNK - 7, CHUNK + 5, 3 * 60 * 44100 + 123] {
            let left = test_signal(len, 2);
            let right = test_signal(len, 3);
            let stems = demix(&left, &right, identity, |_| {}).unwrap();
            assert_eq!(stems[0][0].len(), len);
            let max_err = left
                .iter()
                .zip(&stems[0][0])
                .chain(right.iter().zip(&stems[0][1]))
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(max_err < 1e-5, "length {len}: max error {max_err}");
            assert!(stems[1][0].iter().all(|&v| v == 0.0));
        }
    }

    #[test]
    fn window_fades_include_both_ends() {
        assert_eq!(chunk_window(0, false, false), 0.0);
        assert_eq!(chunk_window(FADE - 1, false, false), 1.0);
        assert_eq!(chunk_window(0, true, false), 1.0);
        assert_eq!(chunk_window(CHUNK - 1, false, false), 0.0);
        assert_eq!(chunk_window(CHUNK - FADE, false, false), 1.0);
        assert_eq!(chunk_window(CHUNK - 1, false, true), 1.0);
    }

    #[test]
    fn reflection_skips_the_edge_sample() {
        assert_eq!(reflect_pad(&[1.0, 2.0, 3.0, 4.0], 2), vec![3.0, 2.0, 1.0, 2.0, 3.0, 4.0, 3.0, 2.0]);
        let mut dst = vec![0.0; CHUNK];
        let src: Vec<f32> = (0..CHUNK / 2 + 3).map(|i| i as f32).collect();
        fill_chunk(&src, &mut dst);
        let n = src.len();
        assert_eq!(dst[n], src[n - 2]);
        assert_eq!(dst[n + 1], src[n - 3]);
    }
}
