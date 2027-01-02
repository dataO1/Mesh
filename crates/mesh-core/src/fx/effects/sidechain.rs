//! Sidechain: the level drops with every hit of another stem.
//!
//! It tunes itself. The loudest hits of the last seconds are the reference, so
//! `amount` is what a strong hit takes away, no matter how loud the track is.

use super::*;
use crate::fx::dsp::*;
use crate::fx::param::{Kind::*, Spec};

const PARAMS: &[Spec] = &[
    Spec::number("amount", "Amount", "dB", Linear, (0.0, 24.0), 6.0, "How far strong hits push the level down"),
    Spec { default: 1.0, ..Spec::choice("listen", "Listen to", &["vocals", "drums", "bass", "other"], "The stem that pushes") },
    Spec::number("range", "Range", "dB", Linear, (3.0, 36.0), 12.0, "Hits this much quieter than strong ones do nothing"),
    Spec::number("attack", "Attack", "ms", Log, (0.5, 50.0), 3.0, "Time to get out of the way"),
    Spec::time("release", "Release", 0.5, "Time to come back"),
    Spec::number("key_low_cut", "Key low cut", "Hz", Log, (20.0, 2_000.0), 20.0, "Lows below this do not push"),
    Spec::number("key_high_cut", "Key high cut", "Hz", Log, (60.0, 20_000.0), 20_000.0, "Highs above this do not push"),
];

pub static KIND: EffectKind = EffectKind {
    key: "sidechain",
    name: "Sidechain",
    group: "Dynamics",
    help: "Makes room for the hits of another stem",
    params: PARAMS,
    mix: Mix::Cross,
    default_mix: 1.0,
    create: |_| Box::new(Sidechain::new()),
    picture: |i| Picture::LevelCurve {
        // Level of the other stem below its strong hits, and what is left here
        curve: (-60..=0).map(|x| (x as f32, -i.p[0] * push(x as f32, i.p[2]))).collect(),
        input_db: if i.m[2] > 0.0 { i.m[0] } else { -60.0 },
        reduction_db: i.m[1],
    },
};

/// Hits are never exactly alike. Those within this many dB of the reference count as strong.
const ALIKE: f32 = 3.0;
/// The reference falls by this many dB per second, but not below the floor
const FORGET: f32 = 0.5;
const FLOOR: f32 = -40.0;

/// 0 to 1 for a level in dB relative to the strong hits
#[inline]
fn push(level: f32, range: f32) -> f32 {
    let x = ((level + ALIKE + range) / range).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

struct Sidechain {
    cut: CutPair,
    /// Level of the other stem, falls slowly enough to bridge the waves of a kick
    level: f32,
    /// Strong hits in dB
    top: f32,
    reduction: f32,
}

impl Sidechain {
    fn new() -> Self {
        Self { cut: CutPair::default(), level: 0.0, top: FLOOR, reduction: 0.0 }
    }
}

impl Effect for Sidechain {
    fn process(&mut self, p: &[f32], ctx: &Ctx, audio: &mut [StereoSample]) {
        let &[amount, listen, range, attack, release, low, high] = p else { return };
        self.cut.set(low, high);
        let fall = time_coeff(15.0);
        // 95 % of the way back within the release
        let (a, r) = (time_coeff(attack), (-3.0 / ctx.frames(release).max(1.0)).exp());
        self.top = (self.top - FORGET * audio.len() as f32 / RATE).max(FLOOR);
        let other = ctx.stems.map(|s| &s[listen as usize]);
        for (i, s) in audio.iter_mut().enumerate() {
            let heard = other.map_or(StereoSample::silence(), |o| o[i]);
            self.level = self.cut.process(heard).peak().max(self.level * fall);
            let level = db(self.level);
            // Single peaks must not raise the reference at once
            if level > self.top {
                self.top += (level - self.top) * 0.002;
            }
            let target = amount * push(level - self.top, range);
            let c = if target > self.reduction { a } else { r };
            self.reduction = target + c * (self.reduction - target);
            *s = *s * undb(-self.reduction);
        }
    }

    fn reset(&mut self) {
        // The reference stays: the same track usually goes on
        self.cut.reset();
        self.level = 0.0;
        self.reduction = 0.0;
    }

    fn meters(&self, out: &mut [f32; METERS]) {
        out[0] = (db(self.level) - self.top).max(-60.0);
        out[1] = self.reduction;
        out[2] = 1.0;
    }
}

/// Put the sidechain into a whole stem ahead of time, for example into a
/// linked stem. `drums` is as long as `audio`. Ahead of time the level can be
/// down when the hit starts, and strong hits are known from the beginning.
/// Returns the reduction at strong hits in dB.
pub fn bake(audio: &mut [StereoSample], drums: &[StereoSample], amount: f32, bpm: f32) -> f32 {
    let mut p: Vec<f32> = PARAMS.iter().map(|s| s.default).collect();
    p[0] = amount;
    let ahead = (2.0 * p[3] * 0.001 * RATE) as usize;
    let beats_per_frame = bpm as f64 / 60.0 / RATE as f64;
    let mut fx = Sidechain::new();
    let mut deepest = Vec::new();
    for learn in [true, false] {
        fx.reset();
        let mut out = [StereoSample::silence(); TICK];
        for start in (0..audio.len()).step_by(TICK) {
            let end = (start + TICK).min(audio.len());
            let part = &mut audio[start..end];
            let mut stems = [[StereoSample::silence(); TICK]; 4];
            for (i, d) in stems[1].iter_mut().enumerate() {
                *d = drums.get(start + i + ahead).copied().unwrap_or(StereoSample::silence());
            }
            let ctx = Ctx { bpm, beat: start as f64 * beats_per_frame, beats_per_frame, input: true, mix: 1.0, stems: Some(&stems) };
            if learn {
                fx.process(&p, &ctx, &mut out[..part.len()]);
            } else {
                fx.process(&p, &ctx, part);
                deepest.push(fx.reduction);
            }
        }
    }
    // The deepest point of each beat, the middle of all beats
    let beat = ((1.0 / beats_per_frame) as usize / TICK).max(1);
    let mut hits: Vec<f32> = deepest.chunks(beat).map(|c| c.iter().copied().fold(0.0, f32::max)).collect();
    hits.sort_by(f32::total_cmp);
    hits.get(hits.len() / 2).copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    /// A kick of 80 ms every beat at 120 BPM
    fn kicks(level: f32, frames: usize) -> Vec<StereoSample> {
        (0..frames).map(|i| if i % 24_000 < 3_840 { StereoSample::mono(level * sine(60.0, 1.0)(i % 24_000)) } else { StereoSample::silence() }).collect()
    }

    /// The same reduction for loud and quiet drums, and back before the next hit
    #[test]
    fn tunes_itself() {
        for level in [1.0, 0.1] {
            let drums = kicks(level, 480_000);
            let mut pad = vec![StereoSample::mono(0.5); 480_000];
            let hit = bake(&mut pad, &drums, 6.0, 120.0);
            assert!((hit - 6.0).abs() < 0.5, "{hit} dB at drum level {level}");
            let at = |ms: usize| db(pad[240_000 + ms * 48].left / 0.5);
            assert!(at(20) < -5.0, "in the hit {}", at(20));
            assert!(at(450) > -0.5, "before the next hit {}", at(450));
            // Already on the way down when the hit starts
            assert!(at(0) < -2.0, "at the start {}", at(0));
        }
    }

    #[test]
    fn nothing_without_drums() {
        let mut pad = vec![StereoSample::mono(0.5); 48_000];
        bake(&mut pad, &[], 6.0, 174.0);
        assert!(pad.iter().all(|s| (s.left - 0.5).abs() < 1e-3));
    }
}
