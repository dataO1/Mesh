//! Renders Mesh's sidechain into a stem, for experiments:
//!
//! cargo run --release -p mesh-cue --example bake_sidechain -- IN.wav OUT.wav BPM DB
//!
//! IN has four float channels: the stem and the drums that push it. OUT is
//! the stem. Prints the reduction at strong hits in dB.
use mesh_core::fx::effects::sidechain::bake;
use mesh_core::types::StereoSample;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    anyhow::ensure!(args.len() == 4, "IN.wav OUT.wav BPM DB");
    let mut reader = hound::WavReader::open(&args[0])?;
    anyhow::ensure!(reader.spec().channels == 4 && reader.spec().sample_rate == 48_000, "needs 4 channels at 48 kHz");
    let all: Vec<f32> = reader.samples::<f32>().collect::<Result<_, _>>()?;
    let mut stem: Vec<_> = all.chunks_exact(4).map(|f| StereoSample::new(f[0], f[1])).collect();
    let drums: Vec<_> = all.chunks_exact(4).map(|f| StereoSample::new(f[2], f[3])).collect();
    println!("{:.1}", bake(&mut stem, &drums, args[3].parse()?, args[2].parse()?));
    let mut w = hound::WavWriter::create(&args[1], hound::WavSpec { channels: 2, ..reader.spec() })?;
    for s in stem {
        w.write_sample(s.left)?;
        w.write_sample(s.right)?;
    }
    w.finalize()?;
    Ok(())
}
