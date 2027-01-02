//! The native effects. Each file holds one effect: its parameters, its sound
//! and its picture. `docs/fx-plugin-dev-guide.md` explains how to add one.

mod barber;
mod bitcrush;
mod compressor;
mod convolution;
mod distortion;
mod echo;
mod eq;
mod filter;
mod filter_table;
mod flanger;
mod grain;
mod multiband;
mod phaser;
mod reverb;
mod riser;
pub mod sidechain;
mod transient;
mod tremolo;
mod utility;

use super::assets::Loaded;
use super::param::Spec;
use super::picture::{Picture, PictureIn, METERS};
use super::dsp::TICK;
use crate::types::{StereoSample, NUM_STEMS};

/// The moment an effect works in
#[derive(Debug, Clone, Copy)]
pub struct Ctx<'a> {
    pub bpm: f32,
    /// Position in beats at the start of the step. Bar lines are multiples
    /// of 4. Never jumps while effects sound.
    pub beat: f64,
    pub beats_per_frame: f64,
    /// Whether audio comes in. Generators stop without it.
    pub input: bool,
    /// Dry/wet of this effect, for effects that mix themselves
    pub mix: f32,
    /// The four stems as they came in, as long as `audio`. None in tests.
    pub stems: Option<&'a [[StereoSample; TICK]; NUM_STEMS]>,
}

impl Ctx<'_> {
    pub fn frames(&self, beats: f32) -> f32 {
        (beats as f64 / self.beats_per_frame) as f32
    }
}

/// An audio effect
pub trait Effect: Send {
    /// Process at most [`super::dsp::TICK`] frames. `p` holds the values of
    /// all parameters in the order of their specs: real units, times in
    /// beats, already smoothed.
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]);

    /// Forget all audio. Called from the audio thread.
    fn reset(&mut self);

    /// Delay of the output in frames. Native effects have none.
    fn latency(&self) -> usize {
        0
    }

    /// Live numbers for the picture
    fn meters(&self, _out: &mut [f32; METERS]) {}
}

/// How dry and wet are mixed
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mix {
    /// Crossfade
    Cross,
    /// Up to 0.5 the dry signal stays at full level (echo, reverb)
    Add,
    /// The effect does it itself
    Own,
}

/// Everything there is to know about a kind of effect
pub struct EffectKind {
    /// Name in chain files
    pub key: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub help: &'static str,
    pub params: &'static [Spec],
    pub mix: Mix,
    pub default_mix: f32,
    pub create: fn(&Loaded) -> Box<dyn Effect>,
    pub picture: fn(&PictureIn) -> Picture,
}

/// All native effects in the order of the editor's menu
pub static ALL: [&EffectKind; 21] = [
    &echo::KIND,
    &reverb::KIND,
    &convolution::KIND,
    &grain::KIND,
    &phaser::KIND,
    &flanger::KIND,
    &barber::KIND,
    &tremolo::KIND,
    &filter::KIND,
    &filter_table::KIND,
    &eq::KIND,
    &distortion::SATURATOR,
    &bitcrush::KIND,
    &distortion::CLIPPER,
    &compressor::KIND,
    &multiband::KIND,
    &sidechain::KIND,
    &transient::KIND,
    &utility::KIND,
    &riser::KIND,
    &riser::SHEPARD,
];

pub fn find(key: &str) -> Option<&'static EffectKind> {
    ALL.iter().copied().find(|k| k.key == key)
}

impl EffectKind {
    pub fn param(&self, key: &str) -> Option<usize> {
        self.params.iter().position(|p| p.key == key)
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::fx::dsp::{db, RATE, TICK};
    use std::f32::consts::TAU;

    /// Runs one effect with real parameter values
    pub struct Rig {
        pub fx: Box<dyn Effect>,
        pub p: Vec<f32>,
        pub kind: &'static EffectKind,
        pub mix: f32,
        frame: usize,
    }

    impl Rig {
        pub fn new(key: &str, set: &[(&str, f32)]) -> Self {
            let kind = find(key).unwrap();
            let loaded = Loaded::defaults(kind);
            let mut rig = Self { fx: (kind.create)(&loaded), p: kind.params.iter().map(|s| s.default).collect(), kind, mix: 1.0, frame: 0 };
            set.iter().for_each(|(k, v)| rig.set(k, *v));
            rig
        }

        pub fn set(&mut self, key: &str, v: f32) {
            let i = self.kind.param(key).unwrap_or_else(|| panic!("no {key}"));
            self.p[i] = v;
        }

        /// At 120 BPM: one beat is 24 000 frames
        pub fn run(&mut self, input: impl Fn(usize) -> f32, frames: usize) -> Vec<StereoSample> {
            let mut out: Vec<_> = (0..frames).map(|i| StereoSample::mono(input(i))).collect();
            for part in out.chunks_mut(TICK) {
                let beats_per_frame = 2.0 / RATE as f64;
                let ctx = Ctx { bpm: 120.0, beat: self.frame as f64 * beats_per_frame, beats_per_frame, input: true, mix: self.mix, stems: None };
                self.fx.process(&self.p, &ctx, part);
                self.frame += part.len();
            }
            out
        }
    }

    pub fn sine(hz: f32, amp: f32) -> impl Fn(usize) -> f32 {
        move |i| amp * (TAU * hz * i as f32 / RATE).sin()
    }

    pub fn click(i: usize) -> f32 {
        if i == 0 { 1.0 } else { 0.0 }
    }

    pub fn rms(x: &[StereoSample]) -> f32 {
        db((x.iter().map(|s| s.left * s.left + s.right * s.right).sum::<f32>() / (2 * x.len().max(1)) as f32).sqrt())
    }

    /// Level of one frequency in dB
    pub fn level_at(x: &[StereoSample], hz: f32) -> f32 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, s) in x.iter().enumerate() {
            let w = 0.5 - 0.5 * (TAU as f64 * i as f64 / x.len() as f64).cos();
            let a = TAU as f64 * hz as f64 * i as f64 / RATE as f64;
            re += w * s.left as f64 * a.cos();
            im += w * s.left as f64 * a.sin();
        }
        db((4.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;
    use crate::fx::param::Kind;

    /// Every effect at the ends of every parameter: finite, bounded, and
    /// silent again after a reset
    #[test]
    fn nothing_explodes() {
        let noise = |i: usize| ((i as u32).wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0 - 0.5;
        for kind in ALL {
            for index in 0..kind.params.len() {
                for end in [0.0, 1.0] {
                    let spec = &kind.params[index];
                    if matches!(spec.kind, Kind::Asset { .. }) {
                        continue;
                    }
                    let mut rig = Rig::new(kind.key, &[(spec.key, spec.from_unit(end))]);
                    let out = rig.run(noise, 24_000);
                    let peak = out.iter().fold(0.0f32, |m, s| if s.peak().is_finite() { m.max(s.peak()) } else { f32::INFINITY });
                    // The loudest legal settings add 48 dB
                    assert!(peak < 300.0, "{} with {} at {end}: peak {peak}", kind.key, spec.key);
                    rig.fx.reset();
                    if kind.group != "Generators" {
                        let after = rig.run(|_| 0.0, 4_800);
                        assert!(rms(&after) < -90.0, "{} with {} at {end} still sounds after a reset: {}", kind.key, spec.key, rms(&after));
                    }
                }
            }
        }
    }

    #[test]
    fn names_are_unique_and_pictures_can_be_drawn() {
        for (i, kind) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|k| k.key != kind.key));
            let loaded = Loaded::defaults(kind);
            let p: Vec<f32> = kind.params.iter().map(|s| s.default).collect();
            let m = [0.0; METERS];
            (kind.picture)(&PictureIn { p: &p, m: &m, bpm: 174.0, asset: "", table: loaded.table.as_deref(), impulse: loaded.impulse.as_deref() });
            for (j, s) in kind.params.iter().enumerate() {
                assert!(kind.params[..j].iter().all(|o| o.key != s.key) && s.key != "mix" && s.key != "id", "{}.{}", kind.key, s.key);
                if !matches!(s.kind, Kind::Time) {
                    assert!(s.default >= s.min && s.default <= s.max, "{}.{}", kind.key, s.key);
                }
                assert!(!s.help.is_empty());
            }
        }
    }
}
