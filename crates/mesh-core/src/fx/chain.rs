//! Chain files: one YAML file per chain, written by people, agents and the
//! editor. `docs/effects.md` describes the format.

use serde::de::{Deserializer, Error as _};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use super::effects::{self, EffectKind};
use super::param::{read_beats, show_beats, Kind, Setting, Value};

/// Most effects in one chain
pub const MAX_EFFECTS: usize = 32;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chain {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
    /// Beat length when the chain is loaded. Times like `1x` follow it.
    #[serde(default = "one_beat", with = "beats")]
    pub beats: f32,
    #[serde(default)]
    pub tails: Tails,
    pub parts: Vec<Part>,
    #[serde(default)]
    pub knob: Knob,
    #[serde(default, skip_serializing_if = "is_default")]
    pub follower: FollowerDef,
}

/// What happens to echoes and reverbs when the knob returns to neutral
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tails {
    /// They play out
    #[default]
    Ring,
    /// They stop at once, for a clean drop
    Cut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StemName {
    Vocals,
    Drums,
    Bass,
    Other,
}

impl StemName {
    pub const ALL: [StemName; 4] = [StemName::Vocals, StemName::Drums, StemName::Bass, StemName::Other];

    pub fn name(self) -> &'static str {
        crate::types::Stem::ALL[self as usize].name()
    }
}

/// Effects for some of the stems. The stems are mixed before the first
/// effect. Everything else passes by untouched.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    #[serde(default = "all_stems")]
    pub stems: Vec<StemName>,
    /// Effects for the whole sound
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<EffectDef>,
    /// Frequencies in Hz at which the sound is split into bands
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub split: Vec<f32>,
    /// Effects per band from low to high, one list more than `split` has
    /// entries. An empty list leaves the band as it is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<Vec<EffectDef>>,
    /// Effects after the bands are mixed again
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<EffectDef>,
}

impl Default for Part {
    fn default() -> Self {
        Self { stems: all_stems(), effects: Vec::new(), split: Vec::new(), bands: Vec::new(), after: Vec::new() }
    }
}

impl Part {
    /// All effects in the order in which they work
    pub fn all(&self) -> impl Iterator<Item = &EffectDef> {
        self.effects.iter().chain(self.bands.iter().flatten()).chain(&self.after)
    }

    pub fn all_mut(&mut self) -> impl Iterator<Item = &mut EffectDef> {
        self.effects.iter_mut().chain(self.bands.iter_mut().flatten()).chain(&mut self.after)
    }

    pub fn has(&self, stem: usize) -> bool {
        self.stems.iter().any(|s| *s as usize == stem)
    }
}

/// One effect. Only values that differ from the defaults need to be written.
#[derive(Debug, Clone)]
pub struct EffectDef {
    /// Kind of effect, see `mesh-fx list`
    pub kind: String,
    /// Name within the chain, for the knob
    pub id: String,
    pub on: bool,
    /// Dry/wet, 0 to 1. None is the default of the effect.
    pub mix: Option<f32>,
    pub params: Vec<(String, Value)>,
}

/// The order of the parameters does not matter
impl PartialEq for EffectDef {
    fn eq(&self, other: &Self) -> bool {
        (&self.kind, &self.id, self.on, self.mix) == (&other.kind, &other.id, other.on, other.mix)
            && self.params.len() == other.params.len()
            && self.params.iter().all(|(key, value)| other.get(key) == Some(value))
    }
}

impl EffectDef {
    pub fn new(kind: &str, id: &str) -> Self {
        Self { kind: kind.into(), id: id.into(), on: true, mix: None, params: Vec::new() }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.params.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn set(&mut self, key: &str, value: Value) {
        match self.params.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v = value,
            None => self.params.push((key.to_string(), value)),
        }
    }

    /// Name of the chosen file, for effects that use one
    pub fn asset(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(Value::Text(t)) => Some(t),
            _ => None,
        }
    }

    pub fn mix(&self, kind: &EffectKind) -> f32 {
        self.mix.unwrap_or(kind.default_mix)
    }

    /// Checked values of all parameters in the order of the specs
    pub fn settings(&self, kind: &EffectKind) -> Result<Vec<Setting>, (String, String)> {
        for (key, _) in &self.params {
            if kind.param(key).is_none() {
                let known: Vec<_> = kind.params.iter().map(|p| p.key).collect();
                return Err((key.clone(), format!("`{}` has no parameter `{key}`. It has: {}, mix, on", self.kind, known.join(", "))));
            }
        }
        kind.params
            .iter()
            .map(|spec| match self.get(spec.key) {
                Some(value) => spec.read(value).map_err(|e| (spec.key.to_string(), e)),
                None => spec.read(&spec.default_value()).map_err(|e| (spec.key.to_string(), e)),
            })
            .collect()
    }
}

impl Serialize for EffectDef {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("use", &self.kind)?;
        map.serialize_entry("id", &self.id)?;
        if !self.on {
            map.serialize_entry("on", &false)?;
        }
        if let Some(mix) = self.mix {
            map.serialize_entry("mix", &mix)?;
        }
        // In the order of the editor, unknown ones last
        let order = |key: &str| effects::find(&self.kind).and_then(|k| k.param(key)).unwrap_or(usize::MAX);
        let mut params: Vec<_> = self.params.iter().collect();
        params.sort_by_key(|(k, _)| order(k));
        for (key, value) in params {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for EffectDef {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = EffectDef;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an effect, for example `use: reverb`")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<EffectDef, A::Error> {
                let mut def = EffectDef::new("", "");
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "use" => def.kind = map.next_value()?,
                        "id" => def.id = map.next_value()?,
                        "on" => def.on = map.next_value()?,
                        "mix" => def.mix = Some(map.next_value()?),
                        _ if def.get(&key).is_some() => return Err(A::Error::custom(format!("`{key}` is there twice"))),
                        _ => {
                            let value = map.next_value().map_err(|_| A::Error::custom(format!("`{key}` must be a number or a name")))?;
                            def.params.push((key, value));
                        }
                    }
                }
                if def.kind.is_empty() {
                    return Err(A::Error::custom("an effect needs `use:` with the kind of effect"));
                }
                if def.id.is_empty() {
                    def.id = def.kind.clone();
                }
                Ok(def)
            }
        }
        d.deserialize_map(Visitor)
    }
}

/// What the knob does. Each half has its own list. With a knob that is
/// neutral at zero only `right` counts.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knob {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<Mapping>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub right: Vec<Mapping>,
}

/// What moves parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Halves of the knob
    Left,
    Right,
    /// The envelope follower
    Audio,
}

impl Source {
    pub const ALL: [Source; 3] = [Source::Left, Source::Right, Source::Audio];

    pub fn half(right: bool) -> Self {
        if right { Source::Right } else { Source::Left }
    }
}

/// Envelope follower of the chain. The louder the music, the further it
/// moves its parameters. Threshold, range, attack and release are learned
/// from the music, see [`super::follower`].
///
/// Its mappings have the format of the knob's: `to` is where the loudest
/// moments take the value of the effect. This way is added to wherever the
/// knob has the value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct FollowerDef {
    /// Stems it listens to. Empty: all stems of the chain.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stems: Vec<StemName>,
    /// It hears only what is between these, in Hz
    pub low_cut: f32,
    pub high_cut: f32,
    /// 2 is twice as fast as learned
    pub speed: f32,
    pub moves: Vec<Mapping>,
}

impl Default for FollowerDef {
    fn default() -> Self {
        Self { stems: Vec::new(), low_cut: 120.0, high_cut: 20_000.0, speed: 1.0, moves: Vec::new() }
    }
}

/// Moves one parameter from `from` to `to` while the knob goes from neutral
/// to its end
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    /// `id.parameter`, or `id.mix`
    pub set: String,
    /// Value next to neutral. Without it: the value of the effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Value>,
    /// Value at the end of the knob
    pub to: Value,
    /// -1 acts early, 0 evenly, 1 late
    #[serde(default, skip_serializing_if = "is_zero")]
    pub curve: f32,
    /// Part of the way in which it moves, 0 to 1
    #[serde(default = "whole", skip_serializing_if = "is_whole")]
    pub range: [f32; 2],
}

impl Mapping {
    pub fn new(set: String, to: Value) -> Self {
        Self { set, from: None, to, curve: 0.0, range: whole() }
    }
}

/// Position on the way for the knob's `amount` (0 to 1)
pub fn travel(amount: f32, curve: f32, range: [f32; 2]) -> f32 {
    let x = ((amount - range[0]) / (range[1] - range[0]).max(1e-3)).clamp(0.0, 1.0);
    if curve == 0.0 { x } else { x.powf(8f32.powf(curve)) }
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}
fn is_default(f: &FollowerDef) -> bool {
    *f == FollowerDef::default()
}
fn whole() -> [f32; 2] {
    [0.0, 1.0]
}
fn is_whole(r: &[f32; 2]) -> bool {
    *r == whole()
}
fn one_beat() -> f32 {
    1.0
}
fn all_stems() -> Vec<StemName> {
    StemName::ALL.to_vec()
}

/// Beat lengths as `1/4`, `1/8T`, `2`
pub mod beats {
    use super::*;

    pub fn serialize<S: Serializer>(beats: &f32, s: S) -> Result<S::Ok, S::Error> {
        let text = show_beats(*beats);
        match text.parse::<u32>() {
            Ok(n) => s.serialize_u32(n),
            Err(_) => s.serialize_str(&text),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
        let value = Value::deserialize(d)?;
        read_beats(&value.to_string())
            .filter(|b| (1.0 / 32.0 - 1e-4..=16.0).contains(b))
            .ok_or_else(|| D::Error::custom("`beats` must be a length from 1/32 to 16, for example 1/4, 1/8T, 1/2D or 2"))
    }
}

/// Why a chain cannot be used, and where
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: Option<usize>,
    pub text: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.text),
            None => f.write_str(&self.text),
        }
    }
}

impl std::error::Error for Problem {}

/// Place of a problem in the chain
enum Place {
    Top(&'static str),
    Part(usize, &'static str),
    /// Number of the effect in the file, key
    Effect(usize, String),
    Mapping(Source, usize, &'static str),
    Follower(&'static str),
}

/// Kind of an effect by its name in chain files
pub fn kind_of(key: &str) -> Result<&'static EffectKind, String> {
    if let Some(kind) = effects::find(key) {
        return Ok(kind);
    }
    if key.starts_with("clap:") || key.starts_with("pd:") {
        return super::external::kind(key);
    }
    let known: Vec<_> = effects::ALL.iter().map(|k| k.key).collect();
    Err(format!("there is no effect `{key}`. Effects: {}", known.join(", ")))
}

impl Chain {
    pub fn empty(name: &str) -> Self {
        Self { name: name.into(), about: String::new(), beats: 1.0, tails: Tails::Ring, parts: vec![Part::default()], knob: Knob::default(), follower: FollowerDef::default() }
    }

    /// Read and check a chain file
    pub fn parse(text: &str) -> Result<Self, Problem> {
        let chain: Self = serde_yaml::from_str(text).map_err(|e| {
            // The position is already in `line`
            let message = e.to_string();
            let message = message.split(" at line ").next().unwrap_or(&message).to_string();
            // Some positions are only the start of the block. The message
            // begins with the key.
            let line = e.location().map(|l| {
                let key = message.split('`').nth(1).filter(|_| message.starts_with('`'));
                let found = key.and_then(|k| text.lines().skip(l.line().saturating_sub(1)).position(|t| t.trim_start_matches(['-', ' ']).starts_with(&format!("{k}:"))));
                l.line() + found.unwrap_or(0)
            });
            Problem { line, text: message }
        })?;
        chain.check_places().map_err(|(place, message)| Problem { line: find_line(text, &place), text: message })?;
        Ok(chain)
    }

    /// Check a chain that was built in the program
    pub fn check(&self) -> Result<(), Problem> {
        self.check_places().map_err(|(_, text)| Problem { line: None, text })
    }

    pub fn to_yaml(&self) -> String {
        serde_yaml::to_string(self).unwrap_or_default()
    }

    pub fn effects(&self) -> impl Iterator<Item = &EffectDef> {
        self.parts.iter().flat_map(Part::all)
    }

    pub fn effects_mut(&mut self) -> impl Iterator<Item = &mut EffectDef> {
        self.parts.iter_mut().flat_map(Part::all_mut)
    }

    pub fn moves(&self, source: Source) -> &Vec<Mapping> {
        match source {
            Source::Left => &self.knob.left,
            Source::Right => &self.knob.right,
            Source::Audio => &self.follower.moves,
        }
    }

    pub fn moves_mut(&mut self, source: Source) -> &mut Vec<Mapping> {
        match source {
            Source::Left => &mut self.knob.left,
            Source::Right => &mut self.knob.right,
            Source::Audio => &mut self.follower.moves,
        }
    }

    /// Effect and parameter of a mapping. The parameter is None for `mix`.
    pub fn target(&self, set: &str) -> Result<(usize, Option<usize>), String> {
        let (id, key) = set.split_once('.').ok_or_else(|| format!("`{set}` must name an effect and a parameter, like `reverb.decay`"))?;
        let Some((index, def)) = self.effects().enumerate().find(|(_, e)| e.id == id) else {
            let known: Vec<_> = self.effects().map(|e| e.id.as_str()).collect();
            return Err(format!("there is no effect with the id `{id}`. There are: {}", known.join(", ")));
        };
        if key == "mix" {
            return Ok((index, None));
        }
        let kind = kind_of(&def.kind)?;
        match kind.param(key) {
            Some(p) if kind.params[p].is_stepped() => Err(format!("`{set}` is a fixed choice and cannot follow the knob")),
            Some(p) => Ok((index, Some(p))),
            None => {
                let known: Vec<_> = kind.params.iter().filter(|p| !p.is_stepped()).map(|p| p.key).collect();
                Err(format!("`{}` has no parameter `{key}`. It has: {}, mix", def.kind, known.join(", ")))
            }
        }
    }

    /// Lengths cannot: effects would jump between them
    pub fn can_follow_audio(&self, effect: usize, param: Option<usize>) -> bool {
        let Some(param) = param else { return true };
        let kind = self.effects().nth(effect).and_then(|e| kind_of(&e.kind).ok());
        kind.and_then(|k| k.params.get(param)).is_some_and(|s| !s.is_stepped() && s.kind != Kind::Time)
    }

    fn check_places(&self) -> Result<(), (Place, String)> {
        if self.name.trim().is_empty() {
            return Err((Place::Top("name"), "a chain needs a name".into()));
        }
        let mut ids: Vec<&str> = Vec::new();
        for (p, part) in self.parts.iter().enumerate() {
            if part.stems.is_empty() {
                return Err((Place::Part(p, "stems"), "a part needs at least one stem".into()));
            }
            if !part.split.windows(2).all(|w| w[0] < w[1]) || !part.split.iter().all(|f| (20.0..=18_000.0).contains(f)) {
                return Err((Place::Part(p, "split"), "`split` must go up and stay between 20 and 18000 Hz".into()));
            }
            let bands = if part.split.is_empty() { 0 } else { part.split.len() + 1 };
            if part.bands.len() != bands {
                let text = if bands == 0 { "`bands` needs `split`".to_string() } else { format!("{} frequencies in `split` make {bands} bands, but `bands` has {} lists", part.split.len(), part.bands.len()) };
                return Err((Place::Part(p, "bands"), text));
            }
            for def in part.all() {
                let at = |key: &str| Place::Effect(ids.len(), key.to_string());
                let kind = kind_of(&def.kind).map_err(|e| (at("use"), e))?;
                if def.id.contains('.') {
                    return Err((at("id"), format!("the id `{}` must not contain a dot", def.id)));
                }
                if ids.contains(&def.id.as_str()) {
                    return Err((at(if def.id == def.kind { "use" } else { "id" }), format!("two effects have the id `{}`. Give them different ids", def.id)));
                }
                if def.mix.is_some_and(|m| !(0.0..=1.0).contains(&m)) {
                    return Err((at("mix"), "`mix` must be between 0 and 1".into()));
                }
                def.settings(kind).map_err(|(key, e)| (at(&key), e))?;
                ids.push(&def.id);
            }
        }
        if ids.len() > MAX_EFFECTS {
            return Err((Place::Top("parts"), format!("{} effects are too many, {MAX_EFFECTS} is the limit", ids.len())));
        }
        if let Some((key, text)) = self.follower.problem() {
            return Err((Place::Follower(key), text));
        }
        for source in Source::ALL {
            for (i, m) in self.moves(source).iter().enumerate() {
                let at = |key| Place::Mapping(source, i, key);
                let (effect, param) = self.target(&m.set).map_err(|e| (at("set"), e))?;
                if source == Source::Audio && !self.can_follow_audio(effect, param) {
                    return Err((at("set"), format!("`{}` is a length and cannot follow the music", m.set)));
                }
                let check = |v: &Value| match param {
                    None => match v {
                        Value::Number(n) if (0.0..=1.0).contains(n) => Ok(()),
                        _ => Err("`mix` must be between 0 and 1".to_string()),
                    },
                    Some(p) => {
                        let kind = self.effects().nth(effect).map(|e| kind_of(&e.kind)).expect("just found")?;
                        kind.params[p].read(v).map(|_| ())
                    }
                };
                if let Some(from) = &m.from {
                    check(from).map_err(|e| (at("from"), e))?;
                }
                check(&m.to).map_err(|e| (at("to"), e))?;
                if !(-1.0..=1.0).contains(&m.curve) {
                    return Err((at("curve"), "`curve` must be between -1 and 1".into()));
                }
                if !(m.range[0] >= 0.0 && m.range[0] < m.range[1] && m.range[1] <= 1.0) {
                    return Err((at("range"), "`range` must go up within 0 and 1".into()));
                }
            }
        }
        Ok(())
    }
}

/// Line (from 1) of a place in the file
fn find_line(text: &str, place: &Place) -> Option<usize> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_start().trim_start_matches(['-', ' ', '{'])).collect();
    let is = |line: &str, key: &str| line.strip_prefix(key).is_some_and(|r| r.trim_start().starts_with(':')) || line.contains(&format!(" {key}:"));
    let after = |from: usize, key: &str| (from..lines.len()).find(|&i| is(lines[i], key));
    // The n-th line with `key`, then `inner` before the next one
    let nested = |from: usize, key: &str, n: usize, inner: &str| {
        let mut all = (from..lines.len()).filter(|&i| is(lines[i], key));
        let start = all.nth(n)?;
        let end = all.next().unwrap_or(lines.len());
        // Keys may also stand before `use`
        let first = (from..start).rev().take_while(|&i| !is(lines[i], key) && !text.lines().nth(i + 1).unwrap_or("").trim_start().starts_with('-')).last().unwrap_or(start);
        (start..end).chain(first..start).find(|&i| is(lines[i], inner)).or(Some(start))
    };
    let index = match place {
        Place::Top(key) => after(0, key),
        Place::Part(n, key) => {
            let parts = after(0, "parts")?;
            let indent = |i: usize| text.lines().nth(i).map_or(0, |l| l.len() - l.trim_start().len());
            let first = (parts + 1..lines.len()).find(|&i| !lines[i].is_empty())?;
            let starts: Vec<usize> = (first..lines.len()).filter(|&i| indent(i) == indent(first) && text.lines().nth(i).is_some_and(|l| l.trim_start().starts_with('-'))).collect();
            let start = *starts.get(*n)?;
            let end = starts.get(n + 1).copied().unwrap_or(lines.len());
            (start..end).find(|&i| is(lines[i], key)).or(Some(start))
        }
        Place::Effect(n, key) => nested(after(0, "parts")?, "use", *n, key),
        Place::Mapping(source, n, key) => {
            let (block, list) = match source {
                Source::Left => ("knob", "left"),
                Source::Right => ("knob", "right"),
                Source::Audio => ("follower", "moves"),
            };
            nested(after(after(0, block)?, list)?, "set", *n, key)
        }
        Place::Follower(key) => after(after(0, "follower")?, key),
    };
    index.map(|i| i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "\
name: Test
beats: 1/8T
parts:
- stems: [bass, other]
  split: [150]
  bands:
  - []
  - - use: phaser
      id: sweep
      rate: 1x
      feedback: 0.8
  after:
  - use: saturator
    drive: 6
knob:
  right:
  - set: sweep.depth
    from: 0
    to: 3
  - set: saturator.mix
    to: 1
    curve: 0.5
follower:
  speed: 2
  moves:
  - set: sweep.center
    to: 2000
";

    #[test]
    fn reads_and_writes() {
        let chain = Chain::parse(FILE).unwrap();
        assert!((chain.beats - 1.0 / 12.0).abs() < 1e-5);
        assert_eq!(chain.effects().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["sweep", "saturator"]);
        let written = chain.to_yaml();
        assert_eq!(Chain::parse(&written).unwrap(), chain);
        assert!(written.contains("feedback: 0.8\n") && written.contains("beats: 1/8T"), "{written}");
    }

    #[test]
    fn problems_name_their_line() {
        let cases = [
            ("beats: 1/8T", "beats: 99", 2, "1/32"),
            ("split: [150]", "split: [5]", 5, "between 20"),
            ("use: phaser", "use: phasor", 8, "no effect `phasor`"),
            ("feedback: 0.8", "feedback: 3", 11, "between -0.97 and 0.97"),
            ("feedback: 0.8", "feedbak: 0.8", 11, "no parameter `feedbak`"),
            ("rate: 1x", "rate: fast", 10, "milliseconds"),
            ("drive: 6", "id: sweep", 14, "two effects"),
            ("sweep.depth", "sweep.deep", 17, "no parameter `deep`"),
            ("to: 3", "to: 30", 19, "between 0 and 4"),
            ("saturator.mix", "sat.mix", 20, "no effect with the id `sat`"),
            ("curve: 0.5", "curve: 5", 22, "`curve`"),
            ("speed: 2", "speed: 9", 24, "between 0.25 and 4"),
            ("sweep.center", "sweep.rate", 26, "is a length"),
            ("to: 2000", "to: 90000", 27, "between 60"),
            ("name: Test", "nam: Test", 1, "unknown field"),
        ];
        for (old, new, line, text) in cases {
            let e = Chain::parse(&FILE.replace(old, new)).unwrap_err();
            assert!(e.line == Some(line) && e.text.contains(text), "{new}: {e:?}");
        }
    }

    #[test]
    fn curves_act_early_or_late() {
        assert_eq!(travel(0.5, 0.0, [0.0, 1.0]), 0.5);
        assert!(travel(0.5, 1.0, [0.0, 1.0]) < 0.01 && travel(0.5, -1.0, [0.0, 1.0]) > 0.9);
        assert_eq!(travel(0.75, 0.0, [0.5, 1.0]), 0.5);
        assert_eq!(travel(0.2, 0.0, [0.5, 1.0]), 0.0);
    }
}
