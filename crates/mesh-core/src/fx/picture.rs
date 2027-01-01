//! What an effect looks like: plain data that the editor draws and the
//! command line tool prints.

/// Live numbers an effect reports, see the `meters` function of each effect
pub const METERS: usize = 24;

/// Input for an effect's picture function
pub struct PictureIn<'a> {
    /// Current parameter values, modulation included
    pub p: &'a [f32],
    /// Live numbers, all zero when the effect is not running
    pub m: &'a [f32; METERS],
    pub bpm: f32,
    /// Name of the chosen file for effects that use one
    pub asset: &'a str,
    /// Level response of a loaded file, see [`super::assets`]
    pub table: Option<&'a super::assets::Table>,
    /// Level over time of a loaded impulse response
    pub impulse: Option<&'a super::assets::Impulse>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Picture {
    /// Level over frequency: (Hz, dB) for left and right. `right` is empty
    /// when both are the same.
    Response { left: Vec<(f32, f32)>, right: Vec<(f32, f32)>, range_db: (f32, f32) },
    /// Output over input level in dB, and the current input level
    LevelCurve { curve: Vec<(f32, f32)>, input_db: f32, reduction_db: f32 },
    /// Output over input, -1 to 1, and the current input peak
    WaveCurve { curve: Vec<(f32, f32)>, peak: f32 },
    /// Repeats over time
    Echoes { taps: Vec<Echo>, seconds: f32, beat_seconds: f32 },
    /// Level in dB over seconds
    Decay { curve: Vec<(f32, f32)>, seconds: f32 },
    /// One cycle of a modulation for left and right, and where it is now
    Cycle { left: Vec<f32>, right: Vec<f32>, now: f32 },
    /// Frequency bands with their gain change
    Bands(Vec<BandMeter>),
    /// Grains in the recorded audio. 0 is now, 1 the oldest audio shown.
    Grains { grains: Vec<GrainView>, origin: f32, seconds: f32 },
    /// Left/right field: how wide, where, and below which frequency it is mono
    Field { width: f32, pan: f32, mono_below: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Echo {
    pub seconds: f32,
    /// 0 to 1
    pub level: f32,
    /// -1 left, 1 right
    pub side: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandMeter {
    pub low_hz: f32,
    pub high_hz: f32,
    pub level_db: f32,
    pub gain_db: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrainView {
    /// Where it reads, as `origin`
    pub at: f32,
    pub length: f32,
    /// 0 to 1
    pub level: f32,
    pub pitch: f32,
}

/// Frequencies at which responses are drawn, 20 Hz to 20 kHz
pub fn frequencies(points: usize) -> impl Iterator<Item = f32> {
    (0..points).map(move |i| 20.0 * 1_000f32.powf(i as f32 / (points - 1) as f32))
}

impl Picture {
    pub fn response(points: usize, range_db: (f32, f32), level: impl Fn(f32) -> f32) -> Self {
        Picture::Response { left: frequencies(points).map(|f| (f, level(f))).collect(), right: Vec::new(), range_db }
    }

    pub fn wave_curve(peak: f32, f: impl Fn(f32) -> f32) -> Self {
        Picture::WaveCurve { curve: (-50..=50).map(|i| i as f32 / 50.0).map(|x| (x, f(x))).collect(), peak }
    }
}
