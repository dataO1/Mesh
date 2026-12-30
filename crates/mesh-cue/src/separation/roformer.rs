//! High quality: BS-Roformer SW (6 stems), run the way UVR 6 runs it
//!
//! Chunks of 13.35 s overlap by half and are blended with linear fades. None
//! of the htdemucs fixes apply here: no "other" residual, no high-frequency
//! preservation, no shift augmentation. Guitar and piano are summed into
//! "other". The four stems therefore do not add up to the mix exactly (24 to
//! 32 dB below the mix on test tracks), which is intended.

use super::engine::Passes;
use super::error::Result;
use super::splitter::{GpuPolicy, ModelFile, SplitContext, Splitter, SplitterInfo, StereoAudio};
use super::stems::StemData;

/// The BS-Roformer SW splitter ("High quality")
pub struct BsRoformerSw;

pub static BS_ROFORMER_SW: BsRoformerSw = BsRoformerSw;

const INFO: SplitterInfo = SplitterInfo {
    id: "bs-roformer-sw",
    display_name: "High quality",
    tooltip: "Best separation. Requires a graphics card (AMD, NVIDIA or Intel) with about 4 GB of free memory and takes longer.",
    sample_rate: 44100,
    requires_gpu: true,
    supports_shifts: false,
    // Made from the ONNX file by tools/separation-models/roformer_onnx_to_gguf.py
    model_files: &[ModelFile {
        name: "bs_roformer_sw_6stem_f16.gguf",
        url: "https://github.com/dataO1/Mesh/releases/download/models/bs_roformer_sw_6stem_f16.gguf",
        size: Some(350_407_008),
        sha256: Some("a10766278acf379b85447267008a14e5aed1455961c8cb4abc58deb77df80510"),
        replaces: &["bs_roformer_sw_6stem_13s_fp16.onnx"],
    }],
};

/// UVR 6's default
const PASSES: Passes = Passes { shifts: 0, overlap: 0.5 };

impl Splitter for BsRoformerSw {
    fn info(&self) -> &SplitterInfo {
        &INFO
    }

    fn split(&self, audio: &StereoAudio, ctx: &mut SplitContext) -> Result<StemData> {
        // GPU only: minutes of music would take hours on the processor
        let stems = ctx.separate(0, GpuPolicy::Require, PASSES, audio)?;
        Ok(StemData {
            sample_rate: audio.sample_rate,
            channels: 2,
            drums: stems.mix(&["drums"])?,
            bass: stems.mix(&["bass"])?,
            vocals: stems.mix(&["vocals"])?,
            other: stems.mix(&["other", "guitar", "piano"])?,
        })
    }
}
