//! Shared input stage for splitters: decode, fold to stereo, convert rate

use std::path::Path;

use super::error::{Result, SeparationError};
use super::splitter::StereoAudio;

/// Decode an audio file into interleaved stereo at `target_rate`
///
/// Mono is duplicated to both sides, more than two channels keep the first
/// two (the same folding htdemucs used before the splitter refactor).
pub fn load_stereo(path: &Path, target_rate: u32) -> Result<StereoAudio> {
    let (audio, sample_rate, channels) = decode_audio(path)?;
    log::info!(
        "Decoded audio: {} samples, {}Hz, {} channels",
        audio.len(),
        sample_rate,
        channels
    );

    let stereo = to_stereo(&audio, channels);
    convert_rate(StereoAudio { sample_rate, samples: stereo }, target_rate)
}

/// Fold interleaved audio of any channel count into interleaved stereo
fn to_stereo(audio: &[f32], channels: u16) -> Vec<f32> {
    if channels == 1 {
        // Convert mono to stereo by duplicating
        audio.iter().flat_map(|&s| [s, s]).collect::<Vec<f32>>()
    } else if channels == 2 {
        audio.to_vec()
    } else {
        // Downmix to stereo (take first two channels)
        audio
            .chunks(channels as usize)
            .flat_map(|chunk| [chunk[0], chunk.get(1).copied().unwrap_or(chunk[0])])
            .collect()
    }
}

/// Convert stereo audio to `target_rate` with Mesh's delay-compensated
/// resampler. Each channel is converted on its own, as rubato does anyway.
pub fn convert_rate(audio: StereoAudio, target_rate: u32) -> Result<StereoAudio> {
    if audio.sample_rate == target_rate {
        return Ok(audio);
    }
    log::info!("Converting splitter input {} Hz → {} Hz", audio.sample_rate, target_rate);

    let (left, right): (Vec<f32>, Vec<f32>) =
        audio.samples.chunks_exact(2).map(|f| (f[0], f[1])).unzip();
    let convert = |ch: &[f32]| {
        mesh_core::audio_file::resample_mono_audio(ch, audio.sample_rate, target_rate)
            .map_err(|e| SeparationError::SeparationFailed(format!("Sample rate conversion failed: {}", e)))
    };
    let left = convert(&left)?;
    let right = convert(&right)?;

    let samples = left.iter().zip(&right).flat_map(|(&l, &r)| [l, r]).collect();
    Ok(StereoAudio { sample_rate: target_rate, samples })
}

/// Decode an audio file to f32 samples using Symphonia
fn decode_audio(path: &Path) -> Result<(Vec<f32>, u32, u16)> {

    use std::fs::File;
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let file = File::open(path).map_err(|e| SeparationError::AudioReadError {
        path: path.to_path_buf(),
        source: e,
    })?;

    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    // Create a hint with the file extension
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    // Probe the media source
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| SeparationError::UnsupportedFormat(e.to_string()))?;

    let mut format = probed.format;

    // Find the first audio track
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL)
        .ok_or_else(|| SeparationError::UnsupportedFormat("No audio track found".to_string()))?;

    let track_id = track.id;

    let sample_rate = track
        .codec_params
        .sample_rate
        .ok_or_else(|| SeparationError::UnsupportedFormat("Unknown sample rate".to_string()))?;

    let channels = track
        .codec_params
        .channels
        .map(|c| c.count() as u16)
        .unwrap_or(2);

    // Create decoder
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| SeparationError::UnsupportedFormat(e.to_string()))?;

    let mut samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    // Decode all packets
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(symphonia::core::errors::Error::IoError(e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(e) => {
                log::warn!("Error reading packet: {}", e);
                break;
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(e) => {
                log::warn!("Error decoding packet: {}", e);
                continue;
            }
        };

        // Initialize sample buffer on first decode
        if sample_buf.is_none() {
            let spec = *decoded.spec();
            let duration = decoded.capacity() as u64;
            sample_buf = Some(SampleBuffer::new(duration, spec));
        }

        if let Some(ref mut buf) = sample_buf {
            buf.copy_interleaved_ref(decoded);
            samples.extend_from_slice(buf.samples());
        }
    }

    Ok((samples, sample_rate, channels))
}
