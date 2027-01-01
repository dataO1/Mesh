//! Filter tables and impulse responses: built-in ones and files of the user

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::dsp::{db, undb, Coeffs, Noise, Shape, Svf1, RATE};
use super::effects::EffectKind;
use super::param::Kind;

pub const TABLES: &[&str] = &["classic", "vowels", "peaks", "notches", "waves", "comb", "stairs", "shards"];
pub const IMPULSES: &[&str] = &["chamber", "plate", "warehouse", "cathedral", "spring", "pipe", "cloud", "reverse"];

/// Longest impulse response in seconds
const LONGEST: f32 = 10.0;

// ── Filter tables ───────────────────────────────────────────────────────────

/// Points per octave, and octaves on each side of the cutoff
const DENSITY: usize = 48;
const OCTAVES: usize = 9;
const POINTS: usize = 2 * OCTAVES * DENSITY + 1;
/// Samples per frame in wavetable files
const CYCLE: usize = 2048;
/// Harmonic that sits at the cutoff
const ROOT: f32 = 24.0;

/// Filter curves in dB over octaves from the cutoff
#[derive(Clone, Default)]
pub struct Table {
    frames: Vec<Vec<f32>>,
}

impl Table {
    /// Level in dB at `hz`. `position` runs through the frames from 0 to 1.
    #[inline]
    pub fn level(&self, position: f32, hz: f32, cutoff: f32) -> f32 {
        let Some(last) = self.frames.len().checked_sub(1) else { return 0.0 };
        let x = ((hz / cutoff).log2() + OCTAVES as f32).clamp(0.0, 2.0 * OCTAVES as f32) * DENSITY as f32;
        let (i, t) = (x as usize, x.fract());
        let y = position.clamp(0.0, 1.0) * last as f32;
        let (f, u) = (y as usize, y.fract());
        let at = |f: usize| {
            let c = &self.frames[f.min(last)];
            c[i] + (c[(i + 1).min(POINTS - 1)] - c[i]) * t
        };
        at(f) + (at(f + 1) - at(f)) * u
    }

    fn from_fn(frames: usize, f: impl Fn(f32, f32) -> f32) -> Self {
        let curve = |n: usize| {
            let position = n as f32 / (frames - 1) as f32;
            (0..POINTS).map(|i| f(i as f32 / DENSITY as f32 - OCTAVES as f32, position).clamp(-72.0, 18.0)).collect()
        };
        Self { frames: (0..frames).map(curve).collect() }
    }

    pub fn builtin(name: &str) -> Option<Self> {
        let bump = |x: f32, at: f32, width: f32| (-((x - at) / width).powi(2)).exp();
        Some(match name {
            // Low-pass, band-pass, high-pass
            "classic" => Self::from_fn(33, |x, p| {
                let (high, low) = ((2.0 - 2.0 * p).min(1.0), (2.0 * p).min(1.0));
                -24.0 * (high * x.max(0.0) + low * (-x).max(0.0)) + 9.0 * bump(x, 0.0, 0.18)
            }),
            // A E I O U, for a cutoff of 1 kHz
            "vowels" => {
                const FORMANTS: [[(f32, f32); 3]; 5] = [
                    [(800.0, 0.0), (1_150.0, -3.0), (2_900.0, -14.0)],
                    [(400.0, 0.0), (1_700.0, -6.0), (2_600.0, -10.0)],
                    [(300.0, 0.0), (2_200.0, -8.0), (3_000.0, -12.0)],
                    [(450.0, 0.0), (800.0, -5.0), (2_830.0, -18.0)],
                    [(325.0, 0.0), (700.0, -9.0), (2_530.0, -24.0)],
                ];
                let vowel = |x: f32, v: usize| {
                    FORMANTS[v].iter().map(|(hz, level)| undb(level - 42.0 * (1.0 - bump(x, (hz / 1_000.0).log2(), 0.28)))).sum::<f32>()
                };
                Self::from_fn(33, |x, p| {
                    let v = p * 4.0;
                    let (a, t) = ((v as usize).min(3), v - (v as usize).min(3) as f32);
                    6.0 + db(vowel(x, a)) * (1.0 - t) + db(vowel(x, a + 1)) * t
                })
            }
            "peaks" => Self::from_fn(33, |x, p| {
                let gap = 0.35 + 1.6 * p;
                -30.0 + (0..5).map(|n| (36.0 - 4.0 * n as f32) * bump(x, (n as f32 - 2.0) * gap, 0.14)).fold(0.0, f32::max)
            }),
            "notches" => Self::from_fn(33, |x, p| {
                let gap = 0.35 + 1.2 * p;
                -(0..7).map(|n| 48.0 * bump(x, (n as f32 - 3.0) * gap, 0.11)).fold(0.0, f32::max)
            }),
            "waves" => Self::from_fn(33, |x, p| 15.0 * ((x * (0.4 + 1.6 * p) * std::f32::consts::TAU).cos() - 1.0)),
            "comb" => Self::from_fn(65, |x, p| {
                let teeth = 1.0 + 3.0 * p;
                let depth = (4.0 - x).clamp(0.0, 1.0);
                let c = (std::f32::consts::PI * teeth * 2f32.powf(x)).cos().abs();
                db(c.max(0.02)) * depth - 6.0 * (1.0 - depth)
            }),
            "stairs" => Self::from_fn(33, |x, p| {
                let steps = x.max(0.0) * (1.0 + 2.5 * p);
                // Edges have a slope, a filter cannot jump
                let edge = ((steps.fract() - 0.8) / 0.2).max(0.0);
                -9.0 * (steps.floor() + edge)
            }),
            "shards" => {
                let point = |n: i32, frame: usize| Noise::new((n + 4_000) as u32 * 7_919 + frame as u32 * 104_729).clone_after(3);
                Self::from_fn(9, move |x, p| {
                    let frame = (p * 8.0).round() as usize;
                    let y = x * 5.0;
                    let (n, t) = (y.floor() as i32, y - y.floor());
                    let t = t * t * (3.0 - 2.0 * t);
                    -40.0 * (point(n, frame) * (1.0 - t) + point(n + 1, frame) * t).powf(1.5)
                })
            }
            _ => return None,
        })
    }

    /// Read a wavetable. Harmonic 24 of each frame sits at the cutoff.
    fn from_wave(samples: &[f32]) -> Result<Self, String> {
        if samples.len() < CYCLE {
            return Err(format!("a filter table needs at least {CYCLE} samples, this file has {}", samples.len()));
        }
        let fft = realfft::RealFftPlanner::<f32>::new().plan_fft_forward(CYCLE);
        let mut frames = Vec::new();
        let all: Vec<&[f32]> = samples.chunks_exact(CYCLE).collect();
        // At most 64 frames, spread over the file
        let count = all.len().min(64);
        for n in 0..count {
            let mut time = all[n * all.len() / count].to_vec();
            let mut bins = fft.make_output_vec();
            fft.process(&mut time, &mut bins).map_err(|e| e.to_string())?;
            let levels: Vec<f32> = bins.iter().map(|b| b.norm()).collect();
            let top = levels[1..].iter().copied().fold(1e-9, f32::max);
            frames.push(
                (0..POINTS)
                    .map(|i| {
                        let h = (ROOT * 2f32.powf(i as f32 / DENSITY as f32 - OCTAVES as f32)).clamp(1.0, (CYCLE / 2 - 1) as f32);
                        let (k, t) = (h as usize, h.fract());
                        db((levels[k] * (1.0 - t) + levels[k + 1] * t) / top).max(-72.0)
                    })
                    .collect(),
            );
        }
        Ok(Self { frames })
    }
}

impl Noise {
    fn clone_after(mut self, n: usize) -> f32 {
        (0..n).for_each(|_| {
            self.unit();
        });
        self.unit()
    }
}

// ── Impulse responses ───────────────────────────────────────────────────────

#[derive(Clone, Default)]
pub struct Impulse {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Impulse {
    pub fn seconds(&self) -> f32 {
        self.left.len() as f32 / RATE
    }

    /// Level over time: (seconds, dB below the loudest point)
    pub fn envelope(&self) -> Vec<(f32, f32)> {
        let size = (self.left.len() / 120).max(1);
        let power = |c: &[f32]| c.iter().map(|x| x * x).sum::<f32>() / size as f32;
        let levels: Vec<f32> = self.left.chunks(size).zip(self.right.chunks(size)).map(|(l, r)| (power(l) + power(r)).sqrt()).collect();
        let top = levels.iter().copied().fold(1e-9, f32::max);
        levels.iter().enumerate().map(|(i, l)| ((i * size) as f32 / RATE, db(l / top).max(-60.0))).collect()
    }

    /// Same loudness for all: the energy of both sides together is 1
    fn level(mut self) -> Self {
        let energy: f32 = self.left.iter().chain(&self.right).map(|x| x * x).sum();
        let gain = 1.0 / energy.max(1e-12).sqrt();
        self.left.iter_mut().chain(&mut self.right).for_each(|x| *x *= gain);
        self
    }

    pub fn builtin(name: &str) -> Option<Self> {
        // Decay in seconds for four bands from low to high
        let (seconds, decays, attack): (f32, [f32; 4], f32) = match name {
            "chamber" => (1.2, [0.9, 1.0, 0.8, 0.5], 0.0),
            "plate" => (2.2, [1.4, 2.0, 2.0, 1.5], 0.0),
            "warehouse" => (3.0, [2.6, 2.4, 1.6, 0.8], 0.01),
            "cathedral" => (6.5, [5.0, 5.5, 3.5, 1.6], 0.04),
            "spring" => (2.0, [1.6, 1.8, 1.2, 0.3], 0.0),
            "pipe" => (1.6, [1.0, 1.4, 1.2, 0.8], 0.0),
            "cloud" => (5.0, [3.0, 4.0, 4.0, 3.5], 0.7),
            "reverse" => (0.9, [0.5, 0.5, 0.5, 0.5], 0.0),
            _ => return None,
        };
        let n = (seconds * RATE) as usize;
        let side = |seed: u32| {
            let mut out = vec![0.0f32; n];
            for (band, decay) in decays.iter().enumerate() {
                let hz = [180.0, 700.0, 2_600.0, 8_000.0][band];
                let c = Coeffs::new(Shape::BandPass, hz, 0.7);
                let (mut f, mut noise) = (Svf1::default(), Noise::new(seed + band as u32 * 31));
                for (i, y) in out.iter_mut().enumerate() {
                    let t = i as f32 / RATE;
                    let rise = if attack > 0.0 { (t / attack).min(1.0).powi(2) } else { 1.0 };
                    *y += f.process(&c, noise.bipolar()) * rise * 10f32.powf(-3.0 * t / decay);
                }
            }
            match name {
                // Early walls
                "warehouse" | "cathedral" | "chamber" => {
                    let scale = seconds * 9.0;
                    let mut noise = Noise::new(seed * 3);
                    for k in 1..9 {
                        let at = ((k as f32 * scale + noise.unit() * scale) * 0.001 * RATE) as usize;
                        if at < n {
                            out[at] += 2.5 * noise.bipolar().signum() / k as f32;
                        }
                    }
                }
                // Each trip through the spring smears highs to later times
                "spring" => {
                    let mut wet = vec![0.0f32; n];
                    let trip = (0.041 * RATE) as usize;
                    for k in 1..30 {
                        let start = k * trip + (seed as usize * 37) % 200;
                        let length = (0.012 * RATE) as usize * (1 + k / 2);
                        let mut phase = 0.0f32;
                        for i in 0..length {
                            if let Some(y) = wet.get_mut(start + i) {
                                let x = i as f32 / length as f32;
                                phase += (4_200.0 * (1.0 - x).powi(2) + 150.0) / RATE;
                                *y += (phase * std::f32::consts::TAU).sin() * (std::f32::consts::PI * x).sin() * 0.82f32.powi(k as i32) / (1.0 + 0.3 * k as f32).sqrt();
                            }
                        }
                    }
                    out.iter_mut().zip(wet).for_each(|(o, w)| *o = 0.12 * *o + w);
                }
                // Resonances of a tube
                "pipe" => {
                    let lag = (RATE / (98.0 + seed as f32 * 0.02)) as usize;
                    for i in lag..n {
                        out[i] = 0.35 * out[i] - 0.93 * out[i - lag];
                    }
                }
                "reverse" => out.reverse(),
                _ => {}
            }
            // No click at the end
            let fade = (0.02 * RATE) as usize;
            out.iter_mut().rev().take(fade).enumerate().for_each(|(i, y)| *y *= i as f32 / fade as f32);
            out
        };
        Some(Self { left: side(11), right: side(97) }.level())
    }
}

// ── Library ─────────────────────────────────────────────────────────────────

/// Files an effect was created with
#[derive(Clone, Default)]
pub struct Loaded {
    pub table: Option<Arc<Table>>,
    pub impulse: Option<Arc<Impulse>>,
}

impl Loaded {
    /// The first built-in ones
    pub fn defaults(kind: &EffectKind) -> Self {
        Assets::new(Path::new("")).load(kind, |_| None).unwrap_or_default()
    }
}

/// Loads files of an FX library and keeps them
pub struct Assets {
    /// The `fx` folder
    root: PathBuf,
    loaded: HashMap<(&'static str, String), Loaded>,
}

impl Assets {
    pub fn new(root: &Path) -> Self {
        Self { root: root.to_path_buf(), loaded: HashMap::new() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Names to choose from: built-in ones, then files
    pub fn names(root: &Path, folder: &str, builtin: &[&str]) -> Vec<String> {
        let mut files: Vec<String> = std::fs::read_dir(root.join(folder))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                // "._name.wav" is written by macOS
                name.to_lowercase().strip_suffix(".wav").filter(|_| !name.starts_with('.')).map(|n| name[..n.len()].to_string())
            })
            .collect();
        files.sort();
        builtin.iter().map(|b| b.to_string()).chain(files).collect()
    }

    /// What `kind` needs. `chosen` gives the name for a parameter.
    pub fn load<'a>(&mut self, kind: &EffectKind, chosen: impl Fn(&str) -> Option<&'a str>) -> Result<Loaded, String> {
        let mut all = Loaded::default();
        for spec in kind.params {
            let Kind::Asset { folder, builtin } = spec.kind else { continue };
            let name = chosen(spec.key).unwrap_or(builtin[0]);
            let key = (folder, name.to_string());
            if !self.loaded.contains_key(&key) {
                let one = self.read(folder, name)?;
                self.loaded.insert(key.clone(), one);
            }
            let one = &self.loaded[&key];
            all.table = one.table.clone().or(all.table);
            all.impulse = one.impulse.clone().or(all.impulse);
        }
        Ok(all)
    }

    fn read(&self, folder: &str, name: &str) -> Result<Loaded, String> {
        let table = |t| Loaded { table: Some(Arc::new(t)), impulse: None };
        let impulse = |i| Loaded { table: None, impulse: Some(Arc::new(i)) };
        // A file with the name of a built-in one wins
        let path = self.root.join(folder).join(format!("{name}.wav"));
        let plain_name = !name.is_empty() && !name.contains(['/', '\\']);
        if plain_name && path.is_file() {
            let [mut left, mut right] = read_wave(&path, folder != "tables").map_err(|e| format!("{}: {e}", path.display()))?;
            return if folder == "tables" {
                Table::from_wave(&left).map(table).map_err(|e| format!("{}: {e}", path.display()))
            } else {
                [&mut left, &mut right].into_iter().for_each(|s| s.truncate((LONGEST * RATE) as usize));
                Ok(impulse(Impulse { left, right }.level()))
            };
        }
        let found = if folder == "tables" { Table::builtin(name).map(table) } else { Impulse::builtin(name).map(impulse) };
        found.ok_or_else(|| {
            let known = if folder == "tables" { TABLES } else { IMPULSES };
            format!("there is no `{name}`: no file {} and not one of the built-in ones ({})", path.display(), known.join(", "))
        })
    }
}

/// Left and right at the engine's rate (tables keep their samples)
pub(super) fn read_wave(path: &Path, resampled: bool) -> Result<[Vec<f32>; 2], String> {
    let mut file = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let spec = file.spec();
    let samples: Result<Vec<f32>, _> = match spec.sample_format {
        hound::SampleFormat::Float => file.samples::<f32>().collect(),
        hound::SampleFormat::Int => {
            let scale = 1.0 / (1u64 << (spec.bits_per_sample - 1)) as f32;
            file.samples::<i32>().map(|s| s.map(|s| s as f32 * scale)).collect()
        }
    };
    let samples = samples.map_err(|e| e.to_string())?;
    let channels = spec.channels.max(1) as usize;
    let channel = |c: usize| samples.iter().skip(c.min(channels - 1)).step_by(channels).copied().collect::<Vec<f32>>();
    let mut sides = [channel(0), channel(1)];
    if resampled {
        for side in &mut sides {
            if spec.sample_rate != RATE as u32 {
                *side = crate::audio_file::resample_mono_audio(side, spec.sample_rate, RATE as u32).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(sides)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_files_exist_and_differ() {
        for name in TABLES {
            let t = Table::builtin(name).unwrap();
            assert!(t.frames.iter().flatten().all(|l| l.is_finite()), "{name}");
            assert!((0..50).any(|i| (t.level(0.0, 200.0 * i as f32 + 50.0, 1_000.0) - t.level(1.0, 200.0 * i as f32 + 50.0, 1_000.0)).abs() > 3.0), "{name}");
        }
        for name in IMPULSES {
            let i = Impulse::builtin(name).unwrap();
            let energy: f32 = i.left.iter().chain(&i.right).map(|x| x * x).sum();
            assert!((energy - 1.0).abs() < 0.01 && i.left != i.right, "{name}");
        }
    }

    #[test]
    fn files_are_found_and_resampled() {
        let dir = tempfile::tempdir().unwrap();
        for (folder, rate, len) in [("tables", 44_100, 2 * CYCLE), ("impulses", 24_000, 2_400)] {
            std::fs::create_dir_all(dir.path().join(folder)).unwrap();
            let spec = hound::WavSpec { channels: 1, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
            let mut w = hound::WavWriter::create(dir.path().join(folder).join("Mine.wav"), spec).unwrap();
            // Harmonic 24 of a wavetable frame
            (0..len).for_each(|i| w.write_sample((20_000.0 * (std::f32::consts::TAU * 24.0 * i as f32 / CYCLE as f32).sin()) as i16).unwrap());
            w.finalize().unwrap();
        }
        let mut assets = Assets::new(dir.path());
        let kind = |k| super::super::effects::find(k).unwrap();
        let t = assets.load(kind("filter_table"), |_| Some("Mine")).unwrap().table.unwrap();
        assert!(t.level(0.0, 1_000.0, 1_000.0) > -1.0 && t.level(0.0, 500.0, 1_000.0) < -60.0);
        let i = assets.load(kind("convolution"), |_| Some("Mine")).unwrap().impulse.unwrap();
        assert_eq!(i.left.len(), 4_800);
        assert!(assets.load(kind("convolution"), |_| Some("../x")).is_err());
        assert_eq!(Assets::names(dir.path(), "tables", TABLES).last().unwrap(), "Mine");
    }
}
