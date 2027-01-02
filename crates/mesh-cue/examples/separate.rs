//! Separates files into stems with mesh-cue's own splitter, for experiments:
//!
//! cargo run --release -p mesh-cue --example separate -- OUT_DIR FILE...
//!
//! MESH_SPLITTER=htdemucs picks the faster splitter.
//! Writes one 8-channel float WAV per file (vocals, drums, bass, other).
use mesh_cue::separation::{SeparationConfig, SeparationService};
use std::path::{Path, PathBuf};

fn main() -> anyhow::Result<()> {
    procspawn::init();
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("OUT_DIR"));
    std::fs::create_dir_all(&out)?;
    let mut config = SeparationConfig::default();
    if let Ok(splitter) = std::env::var("MESH_SPLITTER") {
        config.splitter = splitter;
    }
    let mut service = SeparationService::with_config(config)?;
    for file in args {
        let target = out.join(Path::new(&file).file_stem().unwrap()).with_extension("wav");
        if target.exists() {
            continue;
        }
        let stems = match service.separate(&file, None, None) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{file}: {e}");
                continue;
            }
        };
        let spec = hound::WavSpec {
            channels: 8,
            sample_rate: stems.sample_rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let part = target.with_extension("part");
        let mut w = hound::WavWriter::create(&part, spec)?;
        for i in 0..stems.samples_per_channel() {
            for s in [&stems.vocals, &stems.drums, &stems.bass, &stems.other] {
                w.write_sample(s[2 * i])?;
                w.write_sample(s[2 * i + 1])?;
            }
        }
        w.finalize()?;
        std::fs::rename(part, target)?;
    }
    Ok(())
}
