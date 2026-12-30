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

/// Decode an audio file to interleaved f32 samples, with its rate and channel count
fn decode_audio(path: &Path) -> Result<(Vec<f32>, u32, u16)> {
    use symphonia::core::codecs::audio::well_known::CODEC_ID_VORBIS;
    use symphonia::core::codecs::audio::AudioDecoderOptions;
    use symphonia::core::errors::Error;
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::{FormatOptions, TrackType};
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;

    let unsupported = |reason: String| SeparationError::UnsupportedFormat(reason);

    let file = std::fs::File::open(path).map_err(|e| SeparationError::AudioReadError {
        path: path.to_path_buf(),
        source: e,
    })?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut reader = symphonia::default::get_probe()
        .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
        .map_err(|e| unsupported(e.to_string()))?;

    let track = reader
        .default_track(TrackType::Audio)
        .ok_or_else(|| unsupported("No audio track found".to_string()))?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| unsupported("Unknown audio codec".to_string()))?;

    // Keep the silence that MP3 and AAC encoders add at the start. Tracks
    // imported so far contain it, and a new import has to line up with them.
    // Vorbis never had it: the 128 frames it would add are not audio.
    let options = AudioDecoderOptions::default().gapless(params.codec == CODEC_ID_VORBIS);
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &options)
        .map_err(|e| unsupported(e.to_string()))?;

    let mut samples: Vec<f32> = Vec::new();
    let mut spec: Option<(u32, u16)> = None;

    loop {
        let packet = match reader.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => {
                log::warn!("Error reading packet: {}", e);
                break;
            }
        };
        if packet.track_id != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(e) => {
                log::warn!("Error decoding packet: {}", e);
                continue;
            }
        };
        // What was decoded counts, a header can be wrong or leave it out
        let decoded_spec = (decoded.spec().rate(), decoded.spec().channels().count() as u16);
        if *spec.get_or_insert(decoded_spec) != decoded_spec {
            return Err(unsupported("The sample rate or channel count changes within the file".to_string()));
        }
        let start = samples.len();
        samples.resize(start + decoded.samples_interleaved(), 0.0);
        decoded.copy_to_slice_interleaved(&mut samples[start..]);
    }

    let (sample_rate, channels) = spec.ok_or_else(|| unsupported("No audio could be decoded".to_string()))?;
    Ok((samples, sample_rate, channels))
}
