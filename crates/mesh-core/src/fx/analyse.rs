//! Renders chains without an engine and measures what they do.
//! Used by the `mesh-fx` tool. It reports numbers and pictures, judging is
//! up to the reader.

use std::path::Path;
use std::time::Instant;

use realfft::RealFftPlanner;
use serde::Serialize;

use super::chain::{Chain, StemName};
use super::dsp::{db, Noise, RATE};
use super::follower::FollowerPoint;
use super::rack::{Clock, Rack};
use super::settings::Neutral;
use crate::types::{StereoBuffer, StereoSample, NUM_STEMS};

/// Frames per buffer, as on the embedded player
const BUFFER: usize = 256;

pub type Stems = [Vec<StereoSample>; NUM_STEMS];

pub struct Material {
    pub stems: Stems,
    pub bpm: f64,
}

impl Material {
    pub fn frames(&self) -> usize {
        self.stems[0].len()
    }

    pub fn beat(&self) -> usize {
        (60.0 * RATE as f64 / self.bpm) as usize
    }

    /// Simple drum and bass loop: kick, snare, hats, a reese, chords and a
    /// vowel-like voice
    pub fn example(bpm: f64, beats: usize) -> Self {
        let beat = 60.0 * RATE as f64 / bpm;
        let n = (beat * beats as f64) as usize;
        let mut noise = Noise::new(5);
        let tau = std::f32::consts::TAU;
        let mut stems: Stems = std::array::from_fn(|_| vec![StereoSample::silence(); n]);
        let saw = |hz: f32, t: f32| 2.0 * (hz * t).fract() - 1.0;
        let (mut low, mut last) = ([0.0f32; 2], 0.0f32);
        for i in 0..n {
            let pos = (i as f64 / beat) as f32;
            let t = i as f32 / RATE;
            let since = |at: f32, every: f32| (pos - at).rem_euclid(every) * beat as f32 / RATE;
            // Kick on 1 and the "and" of 3, snare on 2 and 4
            let kick = [0.0, 2.5].map(|at| since(at, 4.0)).map(|s| (tau * (48.0 * s + 9.0 * (1.0 - (-s * 28.0).exp()) / tau * 2.0)).sin() * (-s * 9.0).exp()).iter().sum::<f32>();
            let s = since(1.0, 2.0);
            let white = noise.bipolar();
            let snare = (0.6 * white + 0.5 * (tau * 195.0 * s).sin()) * (-s * 16.0).exp();
            let h = since(0.0, 0.5);
            let hat = (white - last) * 0.35 * (-h * 70.0).exp();
            last = white;
            stems[1][i] = StereoSample::new(0.55 * kick + 0.4 * snare + 0.22 * hat, 0.55 * kick + 0.4 * snare + 0.16 * hat);
            // Detuned saws through a moving low-pass
            let note = [55.0, 55.0, 65.4, 49.0][((pos / 4.0) as usize) % 4];
            let cut = 0.03 + 0.05 * (0.5 - 0.5 * (tau * pos / 2.0).cos());
            for (side, detune) in [0.994, 1.006].into_iter().enumerate() {
                let x = 0.3 * (saw(note * detune, t) + saw(note * 1.001, t));
                low[side] += cut * (x - low[side]);
            }
            let sub = 0.3 * (tau * note * t).sin();
            stems[2][i] = StereoSample::new(sub + 0.9 * low[0], sub + 0.9 * low[1]);
            let pad: f32 = [220.0, 261.6, 329.6].iter().map(|hz| saw(hz * 1.002, t) + saw(hz * 0.998, t)).sum();
            stems[3][i] = StereoSample::new(0.035 * pad, 0.035 * (pad * 0.8 + saw(440.7, t)));
            // Voice: pulses with two formants, sings half of the time
            let on = if (pos / 2.0) as usize % 2 == 1 { 1.0 } else { 0.0 };
            let p = (196.0 * t).fract() / 196.0;
            let voice = ((tau * 700.0 * p).sin() * (-p * 400.0).exp() + 0.5 * (tau * 1_150.0 * p).sin() * (-p * 500.0).exp()) * on;
            stems[0][i] = StereoSample::mono(0.25 * voice);
        }
        Self { stems, bpm }
    }

    /// Mesh track with stems, or a stereo WAV file that counts as `stem`
    pub fn load(path: &Path, bpm: f64, stem: StemName, from_seconds: f32, seconds: f32) -> Result<Self, String> {
        let first = (from_seconds * RATE) as usize;
        let length = (seconds * RATE) as usize;
        let cut = |b: &[StereoSample]| b.iter().skip(first).take(length).copied().collect::<Vec<_>>();
        let is_wave = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"));
        let stems: Stems = if is_wave {
            let [left, right] = super::assets::read_wave(path, true)?;
            let all: Vec<_> = left.iter().zip(&right).map(|(l, r)| StereoSample::new(*l, *r)).collect();
            let all = cut(&all);
            std::array::from_fn(|i| if i == stem as usize { all.clone() } else { vec![StereoSample::silence(); all.len()] })
        } else {
            let track = crate::audio_file::LoadedTrack::load_stems_to(path, RATE as u32).map_err(|e| e.to_string())?;
            [&track.vocals, &track.drums, &track.bass, &track.other].map(|b| cut(b.as_slice()))
        };
        if stems[0].is_empty() {
            return Err(format!("{}: no audio from second {from_seconds}", path.display()));
        }
        Ok(Self { stems, bpm })
    }
}

/// What the envelope follower did
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FollowerReport {
    /// Learned at the end
    pub low_db: f32,
    pub high_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    /// Output in the second half, 0 to 1: the lowest 5 %, the middle, the
    /// highest 5 %
    pub output: [f32; 3],
    /// Share of the time below 0.02 and above 0.98
    pub at_the_ends: f32,
    /// How often it rises from below 0.35 to above 0.65
    pub rises_per_beat: f32,
}

impl FollowerReport {
    fn new(points: &[FollowerPoint], beats: f64) -> Option<Self> {
        let last = points.last()?;
        let half = &points[points.len() / 2..];
        let mut out: Vec<f32> = half.iter().map(|p| p.out).collect();
        let (mut rises, mut up) = (0, false);
        for o in &out {
            if !up && *o > 0.65 {
                (rises, up) = (rises + 1, true);
            } else if *o < 0.35 {
                up = false;
            }
        }
        out.sort_by(f32::total_cmp);
        let at = |share: f32| out[((out.len() - 1) as f32 * share) as usize];
        let ends = out.iter().filter(|o| !(0.02..=0.98).contains(*o)).count();
        Some(Self {
            low_db: last.low,
            high_db: last.high,
            attack_ms: last.attack_ms,
            release_ms: last.release_ms,
            output: [at(0.05), at(0.5), at(0.95)],
            at_the_ends: ends as f32 / out.len() as f32,
            rises_per_beat: (rises as f64 / (0.5 * beats)) as f32,
        })
    }
}

pub struct Rendered {
    /// Sum of all stems
    pub audio: Vec<StereoSample>,
    /// Share of real time used
    pub load: f32,
    pub follower: Option<FollowerReport>,
}

/// Render with a knob that moves. `knob` gives the position (-1 to 1) for
/// each beat.
pub fn render(chain: &Chain, library: &Path, material: &Material, tail_beats: f64, knob: impl Fn(f64) -> f32) -> Result<Rendered, String> {
    let mut rack = Rack::single(chain, Neutral::Middle, library)?;
    rack.arm();
    let total = material.frames() + (tail_beats * material.beat() as f64) as usize;
    let mut out = Vec::with_capacity(total);
    let mut stems: [StereoBuffer; NUM_STEMS] = std::array::from_fn(|_| StereoBuffer::silence(BUFFER));
    let mut clock = Clock { bpm: material.bpm, beat: 0.0 };
    let started = Instant::now();
    let mut busy = 0.0;
    let mut points = Vec::new();
    while out.len() < total {
        let n = BUFFER.min(total - out.len());
        for (buffer, stem) in stems.iter_mut().zip(&material.stems) {
            buffer.set_len_from_capacity(n);
            for (i, s) in buffer.iter_mut().enumerate() {
                *s = stem.get(out.len() + i).copied().unwrap_or_default();
            }
        }
        let amount = knob(clock.beat).clamp(-1.0, 1.0);
        let edge = super::rack::NEUTRAL_ZONE;
        let raw = if amount == 0.0 { 0.5 } else { 0.5 + (edge + amount.abs() * (0.5 - edge)).copysign(amount) };
        let before = started.elapsed();
        rack.turn(0, raw);
        rack.process(&mut stems, &clock);
        busy += (started.elapsed() - before).as_secs_f64();
        points.extend(rack.follower());
        for i in 0..n {
            out.push(stems.iter().fold(StereoSample::silence(), |a, b| a + b[i]));
        }
        clock.beat += n as f64 * clock.beats_per_frame();
    }
    let load = (busy / (total as f64 / RATE as f64)) as f32;
    Ok(Rendered { audio: out, load, follower: FollowerReport::new(&points, clock.beat) })
}

/// Names and upper ends of the bands in the report
const BANDS: [(&str, f32, f32); 8] = [
    ("sub 20-60", 20.0, 60.0),
    ("bass 60-150", 60.0, 150.0),
    ("low mid 150-400", 150.0, 400.0),
    ("mid 400-1k", 400.0, 1_000.0),
    ("high mid 1k-2.5k", 1_000.0, 2_500.0),
    ("presence 2.5k-5k", 2_500.0, 5_000.0),
    ("treble 5k-10k", 5_000.0, 10_000.0),
    ("air 10k-20k", 10_000.0, 20_000.0),
];

#[derive(Debug, Clone, Serialize)]
pub struct Measures {
    /// K-weighted loudness in LUFS without gating
    pub loudness_lufs: f32,
    pub peak_db: f32,
    /// Peak minus RMS: high is punchy, low is dense
    pub crest_db: f32,
    /// Brightness: middle of the spectrum in Hz
    pub centroid_hz: f32,
    /// Side minus mid in dB: -60 is mono, 0 is very wide
    pub side_vs_mid_db: f32,
    /// The same below 150 Hz
    pub low_side_vs_mid_db: f32,
    /// -1 to 1. Below 0 the sound gets thin in mono.
    pub correlation: f32,
    /// How much the level moves within a beat (standard deviation in dB)
    pub movement_db: f32,
    /// Hits per beat: moments in which the level of several bands jumps up
    pub onsets_per_beat: f32,
    /// Level per band in dB
    pub bands_db: Vec<(String, f32)>,
}

const FFT: usize = 4096;

/// Power spectrum over time: one row per hop, bins up to the middle
fn spectra(x: &[f32], hop: usize) -> Vec<Vec<f32>> {
    let fft = RealFftPlanner::<f32>::new().plan_fft_forward(FFT);
    let window: Vec<f32> = (0..FFT).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / FFT as f32).cos()).collect();
    let (mut time, mut bins) = (fft.make_input_vec(), fft.make_output_vec());
    // A full-scale sine has power 0.5
    let scale = 8.0 / (FFT as f32 * FFT as f32) / 1.5;
    (0..x.len().div_ceil(hop))
        .map(|row| {
            let start = (row * hop) as isize - (FFT / 2) as isize;
            for (i, t) in time.iter_mut().enumerate() {
                let at = start + i as isize;
                *t = usize::try_from(at).ok().and_then(|at| x.get(at)).copied().unwrap_or(0.0) * window[i];
            }
            let _ = fft.process(&mut time, &mut bins);
            bins.iter().map(|b| b.norm_sqr() * scale).collect()
        })
        .collect()
}

fn power_db(p: f32) -> f32 {
    10.0 * p.max(1e-12).log10()
}

pub fn measure(x: &[StereoSample], bpm: f64) -> Measures {
    let n = x.len().max(1) as f32;
    let beat = 60.0 * RATE / bpm as f32;
    let peak = x.iter().fold(0.0f32, |m, s| m.max(s.peak()));
    let power = x.iter().map(|s| s.left * s.left + s.right * s.right).sum::<f32>() / (2.0 * n);
    let mid: Vec<f32> = x.iter().map(|s| 0.5 * (s.left + s.right)).collect();
    let side: Vec<f32> = x.iter().map(|s| 0.5 * (s.left - s.right)).collect();
    let average = |x: &[f32]| {
        let rows = spectra(x, FFT / 2);
        let mut sum = vec![0.0f32; FFT / 2 + 1];
        rows.iter().for_each(|r| sum.iter_mut().zip(r).for_each(|(s, p)| *s += p / rows.len() as f32));
        sum
    };
    let (mid_bins, side_bins) = (average(&mid), average(&side));
    let hz = |k: usize| k as f32 * RATE / FFT as f32;
    let within = |bins: &[f32], lo: f32, hi: f32| bins.iter().enumerate().filter(|(k, _)| (lo..hi).contains(&hz(*k))).map(|(_, p)| *p).sum::<f32>();
    let both: Vec<f32> = mid_bins.iter().zip(&side_bins).map(|(m, s)| m + s).collect();
    // Level in steps of 10 ms
    let step = (0.01 * RATE) as usize;
    let levels: Vec<f32> = x.chunks(step).map(|c| power_db(c.iter().map(|s| s.left * s.left + s.right * s.right).sum::<f32>() / (2 * c.len()) as f32).max(-70.0)).collect();
    let per_beat = ((beat / step as f32) as usize).max(1);
    let movement = levels
        .chunks(per_beat)
        .map(|c| {
            let mean = c.iter().sum::<f32>() / c.len() as f32;
            (c.iter().map(|l| (l - mean).powi(2)).sum::<f32>() / c.len() as f32).sqrt()
        })
        .sum::<f32>()
        / levels.len().div_ceil(per_beat).max(1) as f32;
    // Rise of all bands within 40 ms, hits are its peaks
    let rows: Vec<Vec<f32>> = spectra(&mid, step).iter().map(|r| BANDS.iter().map(|(_, lo, hi)| power_db(within(r, *lo, *hi)).max(-70.0)).collect()).collect();
    let rise: Vec<f32> = (0..rows.len()).map(|t| rows[t].iter().zip(&rows[t.saturating_sub(4)]).map(|(now, old)| (now - old).max(0.0)).sum()).collect();
    let onsets = (0..rise.len()).filter(|&t| rise[t] > 15.0 && (t.saturating_sub(5)..(t + 6).min(rise.len())).all(|o| rise[o] < rise[t] || (o >= t && rise[o] == rise[t]))).count();
    let (ll, rr, lr) = x.iter().fold((0.0f32, 0.0f32, 0.0f32), |(a, b, c), s| (a + s.left * s.left, b + s.right * s.right, c + s.left * s.right));
    Measures {
        loudness_lufs: loudness(x),
        peak_db: db(peak),
        crest_db: db(peak) - power_db(power),
        centroid_hz: both.iter().enumerate().map(|(k, p)| hz(k) * p).sum::<f32>() / both.iter().sum::<f32>().max(1e-12),
        side_vs_mid_db: (power_db(side_bins.iter().sum()) - power_db(mid_bins.iter().sum())).max(-60.0),
        low_side_vs_mid_db: (power_db(within(&side_bins, 20.0, 150.0)) - power_db(within(&mid_bins, 20.0, 150.0))).max(-60.0),
        correlation: lr / (ll * rr).sqrt().max(1e-9),
        movement_db: movement,
        onsets_per_beat: onsets as f32 * beat / n,
        bands_db: BANDS.iter().map(|(name, lo, hi)| (name.to_string(), power_db(within(&both, *lo, *hi)))).collect(),
    }
}

/// Mean K-weighted loudness (ITU-R BS.1770 filters for 48 kHz, no gate)
fn loudness(x: &[StereoSample]) -> f32 {
    const STAGES: [([f64; 3], [f64; 2]); 2] = [
        ([1.535_124_859_586_97, -2.691_696_189_406_38, 1.198_392_810_852_85], [-1.690_659_293_182_41, 0.732_480_774_215_85]),
        ([1.0, -2.0, 1.0], [-1.990_047_454_833_98, 0.990_072_250_366_21]),
    ];
    let mut sum = 0.0;
    for right in [false, true] {
        let mut z = [[0.0f64; 2]; 2];
        for s in x {
            let mut v = if right { s.right } else { s.left } as f64;
            for ((b, a), z) in STAGES.iter().zip(&mut z) {
                let y = b[0] * v + z[0];
                z[0] = b[1] * v - a[0] * y + z[1];
                z[1] = b[2] * v - a[1] * y;
                v = y;
            }
            sum += v * v;
        }
    }
    (-0.691 + 10.0 * (sum / x.len().max(1) as f64).max(1e-12).log10()) as f32
}

/// Seconds until the level stays 40 dB below the start
pub fn tail_seconds(x: &[StereoSample], reference_db: f32) -> f32 {
    let step = (0.02 * RATE) as usize;
    let last = x.chunks(step).rposition(|c| power_db(c.iter().map(|s| s.left * s.left + s.right * s.right).sum::<f32>() / (2 * c.len()) as f32) > reference_db - 40.0);
    last.map_or(0.0, |i| (i + 1) as f32 * 0.02)
}

pub fn write_wave(path: &Path, x: &[StereoSample]) -> Result<(), String> {
    let spec = hound::WavSpec { channels: 2, sample_rate: RATE as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
    let mut w = hound::WavWriter::create(path, spec).map_err(|e| e.to_string())?;
    for s in x {
        w.write_sample(s.left).and_then(|_| w.write_sample(s.right)).map_err(|e| e.to_string())?;
    }
    w.finalize().map_err(|e| e.to_string())
}

const WIDTH: usize = 1200;
const HEIGHT: usize = 320;
const GAP: usize = 8;

/// Spectrograms one below the other: 30 Hz (bottom) to 20 kHz on a log
/// scale, -90 to 0 dB. Lines at 100 Hz, 1 kHz and 10 kHz and on every beat.
pub fn write_spectrograms(path: &Path, rows: &[&[StereoSample]], bpm: f64) -> Result<(), String> {
    let height = rows.len() * (HEIGHT + GAP) - GAP;
    let mut pixels = vec![255u8; WIDTH * height * 3];
    let y_of = |hz: f32| HEIGHT - 1 - ((hz / 30.0).ln() / (20_000.0f32 / 30.0).ln() * (HEIGHT - 1) as f32) as usize;
    for (r, x) in rows.iter().enumerate() {
        let mono: Vec<f32> = x.iter().map(|s| 0.5 * (s.left + s.right)).collect();
        let hop = (x.len() / WIDTH).max(1);
        let columns = spectra(&mono, hop);
        let beat = 60.0 * RATE / bpm as f32 / hop as f32;
        for col in 0..WIDTH {
            let Some(bins) = columns.get(col) else { continue };
            let on_beat = (col as f32 / beat).fract() < 1.0 / beat;
            for y in 0..HEIGHT {
                let at = |y: f32| 30.0 * (20_000.0f32 / 30.0).powf(1.0 - y / (HEIGHT - 1) as f32) / RATE * FFT as f32;
                let (lo, hi) = (at(y as f32 + 1.0), at(y as f32));
                // Strongest bin of this row, or between two bins
                let k = lo as usize;
                let p = if hi as usize > k { bins[k..=(hi as usize).min(bins.len() - 1)].iter().copied().fold(0.0, f32::max) } else { bins[k] + (bins[k + 1] - bins[k]) * lo.fract() };
                let mut c = colour((power_db(p) + 90.0) / 90.0);
                if on_beat || [100.0, 1_000.0, 10_000.0].iter().any(|hz| y_of(*hz) == y) {
                    c = c.map(|v| v.saturating_add(28));
                }
                let i = ((r * (HEIGHT + GAP) + y) * WIDTH + col) * 3;
                pixels[i..i + 3].copy_from_slice(&c);
            }
        }
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).map_err(|e| e.to_string())?);
    let mut png = png::Encoder::new(file, WIDTH as u32, height as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.write_header().and_then(|mut w| w.write_image_data(&pixels)).map_err(|e| e.to_string())
}

/// Dark blue, purple, orange, white
fn colour(x: f32) -> [u8; 3] {
    const STOPS: [[f32; 3]; 6] = [[4.0, 4.0, 14.0], [50.0, 16.0, 90.0], [130.0, 32.0, 120.0], [215.0, 60.0, 90.0], [252.0, 155.0, 90.0], [252.0, 250.0, 200.0]];
    let x = x.clamp(0.0, 0.999) * 5.0;
    let (a, b, t) = (STOPS[x as usize], STOPS[x as usize + 1], x.fract());
    std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * t) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_known_signals() {
        let sine: Vec<_> = (0..96_000).map(|i| StereoSample::mono(0.1 * (std::f32::consts::TAU * 1_000.0 * i as f32 / RATE).sin())).collect();
        let m = measure(&sine, 120.0);
        // BS.1770: a stereo sine at -20 dBFS has about -20 LUFS
        assert!((m.loudness_lufs + 20.0).abs() < 0.2, "{}", m.loudness_lufs);
        assert!((m.peak_db + 20.0).abs() < 0.1 && (m.crest_db - 3.01).abs() < 0.1);
        assert!((m.centroid_hz - 1_000.0).abs() < 20.0 && m.correlation > 0.99 && m.side_vs_mid_db == -60.0);
        assert!((m.bands_db[3].1.max(m.bands_db[4].1) + 23.0).abs() < 3.5, "{:?}", m.bands_db);
        // Only its start is a hit
        assert_eq!(m.onsets_per_beat, 0.25);
        // Kick, snare or hat on every half beat, some hats drown in the snare
        let material = Material::example(174.0, 8);
        let drums = measure(&material.stems[1], 174.0);
        assert!((1.0..2.2).contains(&drums.onsets_per_beat), "{} hits", drums.onsets_per_beat);
    }

    #[test]
    fn neutral_changes_nothing() {
        let material = Material::example(174.0, 4);
        let chain = super::super::chain::Chain::parse(include_str!("chains/build-up.yaml")).unwrap();
        let out = render(&chain, Path::new(""), &material, 0.0, |_| 0.0).unwrap().audio;
        for (i, o) in out.iter().enumerate() {
            let sum = material.stems.iter().fold(StereoSample::silence(), |a, s| a + s[i]);
            assert!((o.left - sum.left).abs() < 1e-5);
        }
    }

    #[test]
    fn pictures_are_written() {
        let dir = tempfile::tempdir().unwrap();
        let material = Material::example(174.0, 2);
        let path = dir.path().join("a.png");
        write_spectrograms(&path, &[&material.stems[1], &material.stems[2]], 174.0).unwrap();
        assert!(std::fs::metadata(path).unwrap().len() > 10_000);
    }
}
