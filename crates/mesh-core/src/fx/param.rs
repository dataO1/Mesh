//! Descriptions and values of effect parameters, in real units

use serde::{Deserialize, Serialize};

/// What a parameter stores
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Equal steps feel equal
    Linear,
    /// Equal ratios feel equal (frequencies, times)
    Log,
    /// Both signs, fine around zero
    Signed,
    /// One of these. The value is the index.
    Choice(&'static [&'static str]),
    /// A length in beats, or in milliseconds
    Time,
    /// A file in this folder of the FX library, or one of the built-in names
    Asset { folder: &'static str, builtin: &'static [&'static str] },
}

#[derive(Debug, Clone, Copy)]
pub struct Spec {
    /// Name in chain files
    pub key: &'static str,
    /// Name in the editor
    pub name: &'static str,
    pub unit: &'static str,
    pub kind: Kind,
    pub min: f32,
    pub max: f32,
    /// For [`Kind::Time`]: multiples of the chain's beat length
    pub default: f32,
    pub help: &'static str,
}

impl Spec {
    pub const fn number(key: &'static str, name: &'static str, unit: &'static str, kind: Kind, range: (f32, f32), default: f32, help: &'static str) -> Self {
        Self { key, name, unit, kind, min: range.0, max: range.1, default, help }
    }

    pub const fn choice(key: &'static str, name: &'static str, options: &'static [&'static str], help: &'static str) -> Self {
        Self { key, name, unit: "", kind: Kind::Choice(options), min: 0.0, max: options.len() as f32 - 1.0, default: 0.0, help }
    }

    /// `default` in multiples of the chain's beat length
    pub const fn time(key: &'static str, name: &'static str, default: f32, help: &'static str) -> Self {
        Self { key, name, unit: "", kind: Kind::Time, min: 1.0 / 64.0, max: 32.0, default, help }
    }

    pub const fn asset(key: &'static str, name: &'static str, folder: &'static str, builtin: &'static [&'static str], help: &'static str) -> Self {
        Self { key, name, unit: "", kind: Kind::Asset { folder, builtin }, min: 0.0, max: 0.0, default: 0.0, help }
    }

    /// Whether it changes in steps and is never smoothed
    pub fn is_stepped(&self) -> bool {
        matches!(self.kind, Kind::Choice(_) | Kind::Asset { .. })
    }

    /// Real value to a 0–1 position on the scale
    pub fn to_unit(&self, v: f32) -> f32 {
        let (lo, hi) = (self.min, self.max);
        let u = match self.kind {
            Kind::Log | Kind::Time => (v.max(1e-9) / lo).ln() / (hi / lo).ln(),
            Kind::Signed => 0.5 + 0.5 * (v.abs() / hi).cbrt().copysign(v),
            _ if hi > lo => (v - lo) / (hi - lo),
            _ => 0.0,
        };
        u.clamp(0.0, 1.0)
    }

    pub fn from_unit(&self, u: f32) -> f32 {
        let (lo, hi, u) = (self.min, self.max, u.clamp(0.0, 1.0));
        match self.kind {
            Kind::Log | Kind::Time => lo * (hi / lo).powf(u),
            Kind::Signed => hi * (2.0 * u - 1.0).powi(3),
            Kind::Choice(_) => (lo + u * (hi - lo)).round(),
            _ => lo + u * (hi - lo),
        }
    }

    /// Value with unit, as people read it
    pub fn show(&self, v: f32) -> String {
        match self.kind {
            Kind::Choice(options) => options.get(v.round() as usize).unwrap_or(&"?").to_string(),
            Kind::Asset { .. } => String::new(),
            Kind::Time => format!("{} beats", show_beats(v)),
            _ if self.unit == "Hz" && v.abs() >= 1_000.0 => format!("{:.2} kHz", v / 1_000.0),
            _ => {
                let digits = match v.abs() {
                    a if a >= 100.0 => 0,
                    a if a >= 10.0 => 1,
                    _ => 2,
                };
                format!("{v:.digits$} {}", self.unit).trim_end().to_string()
            }
        }
    }

    pub fn default_value(&self) -> Value {
        match self.kind {
            Kind::Choice(options) => Value::Text(options[self.default as usize].to_string()),
            Kind::Asset { builtin, .. } => Value::Text(builtin[0].to_string()),
            Kind::Time => Value::Text(Time::Chain(self.default).to_string()),
            _ => Value::Number(self.default),
        }
    }

    /// Check a value from a file
    pub fn read(&self, value: &Value) -> Result<Setting, String> {
        match (self.kind, value) {
            (Kind::Choice(options), Value::Text(t)) => match options.iter().position(|o| o == t) {
                Some(i) => Ok(Setting::Plain(i as f32)),
                None => Err(format!("`{}` must be one of: {}", self.key, options.join(", "))),
            },
            (Kind::Choice(options), Value::Switch(on)) if options.len() == 2 => Ok(Setting::Plain(*on as u8 as f32)),
            (Kind::Choice(options), _) => Err(format!("`{}` must be one of: {}", self.key, options.join(", "))),
            (Kind::Asset { .. }, Value::Text(_)) => Ok(Setting::Plain(0.0)),
            (Kind::Asset { .. }, _) => Err(format!("`{}` must be a name", self.key)),
            (Kind::Time, v) => Time::read(v).map(Setting::Time).map_err(|e| format!("`{}`: {e}", self.key)),
            (_, Value::Number(n)) if n.is_finite() && *n >= self.min && *n <= self.max => Ok(Setting::Plain(*n)),
            (_, Value::Number(n)) => {
                Err(format!("`{}` is {n}, but must be between {} and {}{}", self.key, self.min, self.max, if self.unit.is_empty() { String::new() } else { format!(" {}", self.unit) }))
            }
            _ => Err(format!("`{}` must be a number", self.key)),
        }
    }
}

/// A value as written in a chain file
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Switch(bool),
    Number(f32),
    Text(String),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Switch(b) => write!(f, "{b}"),
            Value::Number(n) => write!(f, "{n}"),
            Value::Text(t) => f.write_str(t),
        }
    }
}

/// A checked value
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Setting {
    Plain(f32),
    Time(Time),
}

/// A length of time
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Time {
    /// Multiple of the chain's beat length
    Chain(f32),
    Beats(f32),
    Ms(f32),
}

impl Time {
    pub fn read(value: &Value) -> Result<Self, String> {
        let wrong = || "a time is a multiple of the chain's beat length (1x, 0.5x), beats (1/4, 1/8T, 1/2D, 4) or milliseconds (120ms)".to_string();
        let positive = |t: &str| t.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
        let time = match value {
            Value::Number(n) if *n > 0.0 => Some(Time::Beats(*n)),
            Value::Text(t) => {
                if let Some(t) = t.strip_suffix("ms") {
                    positive(t).map(Time::Ms)
                } else if let Some(t) = t.strip_suffix('x') {
                    positive(t).map(Time::Chain)
                } else {
                    read_beats(t).map(Time::Beats)
                }
            }
            _ => None,
        };
        time.ok_or_else(wrong)
    }

    /// Length in beats
    pub fn beats(self, chain_beats: f32, bpm: f32) -> f32 {
        let beats = match self {
            Time::Chain(x) => x * chain_beats,
            Time::Beats(b) => b,
            Time::Ms(ms) => ms * bpm / 60_000.0,
        };
        beats.clamp(1.0 / 256.0, 64.0)
    }
}

impl std::fmt::Display for Time {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Time::Chain(x) => write!(f, "{x}x"),
            Time::Beats(b) => f.write_str(&show_beats(*b)),
            Time::Ms(ms) => write!(f, "{ms}ms"),
        }
    }
}

/// Beat lengths a knob can be set to: 1/32 to 16 with triplets (T) and
/// dotted lengths (D)
pub const BEAT_LENGTHS: [f32; 28] = {
    let mut all = [0.0; 28];
    let mut straight = 1.0 / 32.0;
    let mut i = 0;
    while i < 28 {
        // Between two lengths: 4/3 (triplet of the next), 3/2 (dotted)
        all[i] = straight;
        if i + 1 < 28 {
            all[i + 1] = straight * 4.0 / 3.0;
            all[i + 2] = straight * 1.5;
        }
        straight *= 2.0;
        i += 3;
    }
    all
};

/// "1/4", "1/8T", "1/2D", "2", "1.5"
pub fn read_beats(text: &str) -> Option<f32> {
    let text = text.trim();
    let (number, factor) = match text.strip_suffix(['T', 't']) {
        Some(t) => (t, 2.0 / 3.0),
        None => text.strip_suffix(['D', 'd']).map_or((text, 1.0), |t| (t, 1.5)),
    };
    let beats = match number.split_once('/') {
        Some((a, b)) => a.trim().parse::<f32>().ok()? / b.trim().parse::<f32>().ok()?,
        None => number.trim().parse().ok()?,
    };
    Some(beats * factor).filter(|b| b.is_finite() && *b > 0.0)
}

pub fn show_beats(beats: f32) -> String {
    for (factor, suffix) in [(1.0, ""), (2.0 / 3.0, "T"), (1.5, "D")] {
        let plain = beats / factor;
        for exp in -6i32..=5 {
            let straight = 2f32.powi(exp);
            if (plain / straight - 1.0).abs() < 1e-3 {
                return if exp < 0 { format!("1/{}{suffix}", 1 << -exp) } else { format!("{}{suffix}", 1 << exp) };
            }
        }
    }
    format!("{}", (beats * 1_000.0).round() / 1_000.0)
}

/// Neighbour of `beats` in [`BEAT_LENGTHS`]
pub fn step_beats(beats: f32, steps: i32) -> f32 {
    let near = |b: &f32| (b / beats.max(1e-3)).ln().abs();
    let at = (0..BEAT_LENGTHS.len()).min_by(|a, b| near(&BEAT_LENGTHS[*a]).total_cmp(&near(&BEAT_LENGTHS[*b]))).unwrap_or(0);
    BEAT_LENGTHS[(at as i32 + steps).clamp(0, BEAT_LENGTHS.len() as i32 - 1) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beat_lengths_go_up_and_survive_their_names() {
        assert_eq!((BEAT_LENGTHS[0], BEAT_LENGTHS[27]), (1.0 / 32.0, 16.0));
        assert!(BEAT_LENGTHS.windows(2).all(|w| w[0] < w[1]));
        for b in BEAT_LENGTHS {
            let name = show_beats(b);
            assert!((read_beats(&name).unwrap() / b - 1.0).abs() < 1e-3, "{b}: {name}");
        }
        assert_eq!(show_beats(1.0 / 3.0), "1/2T");
        assert_eq!(show_beats(0.75), "1/2D");
        assert_eq!(step_beats(1.0, 3), 2.0);
        assert_eq!(step_beats(16.0, 1), 16.0);
    }

    #[test]
    fn times_are_read() {
        let read = |t: &str| Time::read(&Value::Text(t.into()));
        assert_eq!(read("0.5x"), Ok(Time::Chain(0.5)));
        assert_eq!(read("1/4"), Ok(Time::Beats(0.25)));
        assert_eq!(read("120ms"), Ok(Time::Ms(120.0)));
        assert!(read("fast").is_err() && read("-1").is_err());
        assert!((Time::Ms(500.0).beats(1.0, 120.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn scales_go_both_ways() {
        for (kind, range, v) in [(Kind::Linear, (-3.0, 5.0), 1.0), (Kind::Log, (20.0, 20_000.0), 700.0), (Kind::Signed, (-500.0, 500.0), -3.0)] {
            let s = Spec::number("a", "A", "", kind, range, 0.0, "");
            assert!((s.from_unit(s.to_unit(v)) - v).abs() < v.abs() * 1e-3, "{kind:?}");
        }
    }
}
