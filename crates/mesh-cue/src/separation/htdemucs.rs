//! Normal: htdemucs (Demucs v4 hybrid transformer), 4 stems
//!
//! The engine runs the model over segments of 7.8 s. Mesh adds two things:
//! "other" is the rest of the mix, and the drums keep its high frequencies.

use super::engine::Passes;
use super::error::Result;
use super::splitter::{GpuPolicy, ModelFile, SplitContext, Splitter, SplitterInfo, StereoAudio};
use super::stems::StemData;

/// The htdemucs splitter ("Normal")
pub struct HtDemucs;

pub static HTDEMUCS: HtDemucs = HtDemucs;

const INFO: SplitterInfo = SplitterInfo {
    id: "htdemucs",
    display_name: "Normal",
    tooltip: "Fast. Works on any computer, faster with a graphics card.",
    sample_rate: 44100,
    requires_gpu: false,
    supports_shifts: true,
    // Made from the ONNX file by tools/separation-models/htdemucs_onnx_to_gguf.py
    model_files: &[ModelFile {
        name: "htdemucs_f32.gguf",
        url: "https://github.com/dataO1/Mesh/releases/download/models/htdemucs_f32.gguf",
        size: Some(167_986_016),
        sha256: Some("b5dab0290d422211a6517d793bd1b7d3a547c9977b61527c67de14006328a2b9"),
        replaces: &["htdemucs.onnx", "htdemucs.onnx.data"],
    }],
};

/// Segments overlap by half, as in UVR 5. Demucs' own default is a quarter,
/// which is faster but handles hits at the segment edges less well.
const OVERLAP: f32 = 0.5;

impl Splitter for HtDemucs {
    fn info(&self) -> &SplitterInfo {
        &INFO
    }

    fn split(&self, audio: &StereoAudio, ctx: &mut SplitContext) -> Result<StemData> {
        // One pass runs without a shift, several average random shifts
        let shifts = if ctx.shifts <= 1 { 0 } else { ctx.shifts.min(5) as i32 };
        let stems = ctx.separate(0, GpuPolicy::Prefer, Passes { shifts, overlap: OVERLAP }, audio)?;
        let mut drums = stems.mix(&["drums"])?;
        let bass = stems.mix(&["bass"])?;
        let vocals = stems.mix(&["vocals"])?;
        drop(stems);

        let other = residual(&audio.samples, [&drums, &bass, &vocals]);

        // Neural networks often attenuate content above 14 kHz. Hi-hats have
        // much of their energy there and other instruments typically do not,
        // so the drums get the mix's high frequencies (fully from 16 kHz).
        if let Err(e) = super::postprocess::preserve_high_frequencies(
            &mut drums,
            &audio.samples,
            14000.0,
            2000.0,
            audio.sample_rate,
        ) {
            log::warn!("High-frequency preservation failed: {}", e);
        }

        Ok(StemData { sample_rate: audio.sample_rate, channels: 2, drums, bass, vocals, other })
    }
}

/// "Other" as the rest of the mix. The model's own "other" often holds
/// remains of vocals and hi-hats. This way nothing of the mix gets lost.
fn residual(mix: &[f32], parts: [&[f32]; 3]) -> Vec<f32> {
    mix.iter()
        .enumerate()
        .map(|(i, &m)| m - parts.iter().map(|p| p[i]).sum::<f32>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::residual;

    #[test]
    fn other_is_the_rest_of_the_mix() {
        let other = residual(&[1.0, -0.5], [&[0.25, 0.0], &[0.25, -0.25], &[0.0, 0.25]]);
        assert_eq!(other, [0.5, -0.5]);
    }
}
