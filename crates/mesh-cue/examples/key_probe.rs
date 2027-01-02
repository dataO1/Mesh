//! Mesh's key detection on whole mixes and on single stems, for experiments:
//!
//! cargo run --release -p mesh-cue --example key_probe -- FILE...
//!
//! Reads the 8-channel WAVs of the `separate` example. Prints one line per
//! file: name, key of the mix, without drums, bass and other, other, bass.
//! For a stereo WAV only the key of the mix.
use mesh_cue::analysis::detect_key;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    for file in std::env::args().skip(1) {
        let mut reader = hound::WavReader::open(&file)?;
        let rate = reader.spec().sample_rate;
        let channels = reader.spec().channels as usize;
        anyhow::ensure!(rate == 44100, "{file}: {rate} Hz, expected 44100");
        let all: Vec<f32> = reader.samples::<f32>().collect::<Result<_, _>>()?;
        // vocals, drums, bass, other
        let sets: [&[usize]; 5] = [&[0, 1, 2, 3], &[0, 2, 3], &[2, 3], &[3], &[2]];
        let sets = if channels == 2 { &[&[0usize][..]][..] } else { &sets[..] };
        let name = Path::new(&file).file_stem().unwrap().to_string_lossy().into_owned();
        let mut line = name;
        for set in sets {
            let mono: Vec<f32> = all
                .chunks_exact(channels)
                .map(|f| set.iter().map(|s| (f[2 * s] + f[2 * s + 1]) / 2.0).sum())
                .collect();
            line += "\t";
            line += &detect_key(&mono).unwrap_or_else(|_| "?".into());
        }
        println!("{line}");
    }
    Ok(())
}
