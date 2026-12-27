//! Shared helpers for mesh-cue's end-to-end tests: a small drum synthesizer,
//! genre patterns with known beat positions, WAV writing, and a lock that
//! keeps Essentia (not thread-safe) to one test at a time.

#![allow(dead_code)]

use std::f64::consts::PI;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// Essentia has global state. Tests that call it in-process hold this lock.
pub fn essentia_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Deterministic noise in [-1, 1]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f64 / u32::MAX as f64 * 2.0 - 1.0
    }
}

/// Drum and bass sounds, rendered into a mono buffer at a start sample
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// Pitch-swept sine (150 → 50 Hz) with a short click, like a 909 kick
    Kick,
    /// Pure low sine kick without attack transient (worst case for onsets)
    SoftKick,
    /// Short high-passed noise
    ClosedHat,
    /// Longer high-passed noise
    OpenHat,
    /// Noise burst plus a 200 Hz body
    Clap,
    /// Short 55 Hz saw-ish bass note
    Bass,
    /// One-sample marker (for timing checks, not for beat tracking)
    Marker,
}

pub fn render(out: &mut [f32], start: usize, sr: f64, hit: Hit, gain: f64, noise: &mut Noise) {
    let len = match hit {
        Hit::Kick | Hit::SoftKick => 0.35,
        Hit::ClosedHat => 0.05,
        Hit::OpenHat => 0.25,
        Hit::Clap => 0.2,
        Hit::Bass => 0.18,
        Hit::Marker => 1.0 / sr,
    };
    let n = ((len * sr) as usize).max(1);
    let mut hp_prev_in = 0.0;
    let mut hp_prev_out = 0.0;
    let mut phase = 0.0f64;
    for i in 0..n {
        let Some(slot) = out.get_mut(start + i) else { break };
        let t = i as f64 / sr;
        let v = match hit {
            Hit::Kick => {
                let freq = 50.0 + 100.0 * (-t * 40.0).exp();
                phase += 2.0 * PI * freq / sr;
                let body = phase.sin() * (-t * 9.0).exp();
                let click = if t < 0.002 { noise.next() * 0.6 } else { 0.0 };
                body + click
            }
            Hit::SoftKick => (2.0 * PI * 60.0 * t).sin() * (-t * 9.0).exp(),
            Hit::ClosedHat | Hit::OpenHat => {
                // One-pole high-pass on noise
                let x = noise.next();
                let y = 0.95 * (hp_prev_out + x - hp_prev_in);
                hp_prev_in = x;
                hp_prev_out = y;
                let decay = if hit == Hit::ClosedHat { 80.0 } else { 14.0 };
                y * (-t * decay).exp()
            }
            Hit::Clap => {
                noise.next() * (-t * 25.0).exp() * 0.7 + (2.0 * PI * 200.0 * t).sin() * (-t * 30.0).exp() * 0.5
            }
            Hit::Bass => {
                let saw = 2.0 * ((55.0 * t) % 1.0) - 1.0;
                saw * 0.6 * (1.0 - (-t * 400.0).exp()) * (-t * 6.0).exp()
            }
            Hit::Marker => 1.0,
        };
        *slot += (v * gain) as f32;
    }
}

/// A rhythm: hits at positions measured in beats, repeated every bar
#[derive(Clone, Debug)]
pub struct Pattern {
    pub name: &'static str,
    pub beats_per_bar: f64,
    pub hits: Vec<(f64, Hit, f64)>,
}

impl Pattern {
    /// Four-on-the-floor techno: kick on every beat, open hat off-beat,
    /// closed hats on 16ths, rolling bass on the off-beats
    pub fn techno() -> Self {
        let mut hits = Vec::new();
        for b in 0..4 {
            let b = b as f64;
            hits.push((b, Hit::Kick, 1.0));
            hits.push((b + 0.5, Hit::OpenHat, 0.5));
            hits.push((b + 0.25, Hit::ClosedHat, 0.25));
            hits.push((b + 0.75, Hit::ClosedHat, 0.25));
            hits.push((b + 0.5, Hit::Bass, 0.5));
        }
        Self { name: "techno", beats_per_bar: 4.0, hits }
    }

    /// House: kick on every beat, clap on 2 and 4, off-beat open hat
    pub fn house() -> Self {
        let mut hits = Vec::new();
        for b in 0..4 {
            let b = b as f64;
            hits.push((b, Hit::Kick, 1.0));
            hits.push((b + 0.5, Hit::OpenHat, 0.4));
            if b == 1.0 || b == 3.0 {
                hits.push((b, Hit::Clap, 0.6));
            }
        }
        Self { name: "house", beats_per_bar: 4.0, hits }
    }

    /// Psytrance: kick on the beat, bass on the three 16ths after it
    pub fn psytrance() -> Self {
        let mut hits = Vec::new();
        for b in 0..4 {
            let b = b as f64;
            hits.push((b, Hit::Kick, 1.0));
            for s in [0.25, 0.5, 0.75] {
                hits.push((b + s, Hit::Bass, 0.7));
            }
            hits.push((b + 0.5, Hit::OpenHat, 0.3));
        }
        Self { name: "psytrance", beats_per_bar: 4.0, hits }
    }

    /// Drum & bass two-step: kick on 1 and the "and" of 3, snare on 2 and 4
    pub fn dnb() -> Self {
        let mut hits = vec![
            (0.0, Hit::Kick, 1.0),
            (1.0, Hit::Clap, 0.9),
            (2.5, Hit::Kick, 0.9),
            (3.0, Hit::Clap, 0.9),
        ];
        for s in 0..8 {
            hits.push((s as f64 * 0.5, Hit::ClosedHat, 0.3));
        }
        Self { name: "dnb", beats_per_bar: 4.0, hits }
    }

    /// Kick on every beat plus a click transient (clean reference)
    pub fn clicks() -> Self {
        Self { name: "clicks", beats_per_bar: 1.0, hits: vec![(0.0, Hit::Kick, 1.0), (0.0, Hit::ClosedHat, 0.4)] }
    }

    /// Kick without attack on every beat, loud off-beat hats (worst case)
    pub fn soft_kick_offbeat_hats() -> Self {
        Self {
            name: "soft-kick-offbeat-hats",
            beats_per_bar: 1.0,
            hits: vec![(0.0, Hit::SoftKick, 1.0), (0.5, Hit::OpenHat, 0.6)],
        }
    }
}

/// A synthetic track with known beat positions
pub struct Track {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub bpm: f64,
    /// Time of the first beat in seconds
    pub first_beat_secs: f64,
}

impl Track {
    /// Render `pattern` at `bpm` for `secs` seconds, the first beat at
    /// `first_beat_secs`, with an optional one-sample marker on every beat
    pub fn render(pattern: &Pattern, bpm: f64, sample_rate: u32, secs: f64, first_beat_secs: f64, markers: bool) -> Self {
        let sr = sample_rate as f64;
        let n = (secs * sr) as usize;
        let mut samples = vec![0.0f32; n];
        let mut noise = Noise::new(12345);
        let beat_secs = 60.0 / bpm;
        let mut bar = 0usize;
        loop {
            let bar_start = first_beat_secs + bar as f64 * pattern.beats_per_bar * beat_secs;
            if bar_start * sr >= n as f64 {
                break;
            }
            for &(pos, hit, gain) in &pattern.hits {
                let start = ((bar_start + pos * beat_secs) * sr).round() as usize;
                render(&mut samples, start, sr, hit, gain * 0.5, &mut noise);
            }
            if markers {
                for b in 0..pattern.beats_per_bar as usize {
                    let start = ((bar_start + b as f64 * beat_secs) * sr).round() as usize;
                    if let Some(s) = samples.get_mut(start) {
                        *s += 0.9;
                    }
                }
            }
            bar += 1;
        }
        Self { samples, sample_rate, bpm, first_beat_secs }
    }

    /// Signed distance in ms from a grid position (samples at `grid_rate`)
    /// to the nearest true beat
    pub fn phase_error_ms(&self, grid_sample: u64, grid_rate: u32) -> f64 {
        let beat = 60.0 / self.bpm;
        let t = grid_sample as f64 / grid_rate as f64 - self.first_beat_secs;
        let mut e = t.rem_euclid(beat);
        if e > beat / 2.0 {
            e -= beat;
        }
        e * 1000.0
    }
}

/// Write mono samples as a stereo 32-bit float WAV (both channels, the
/// right one scaled by `right_gain`)
pub fn write_stereo_wav(path: &Path, samples: &[f32], sample_rate: u32, right_gain: f32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for &s in samples {
        w.write_sample(s).unwrap();
        w.write_sample(s * right_gain).unwrap();
    }
    w.finalize().unwrap();
}

/// A fresh empty directory under the system temp dir
pub fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("mesh-test-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

impl Pattern {
    /// One-sample markers on every beat (for timing checks in a stem of their own)
    pub fn markers() -> Self {
        Self { name: "markers", beats_per_bar: 1.0, hits: vec![(0.0, Hit::Marker, 1.8)] }
    }
}
