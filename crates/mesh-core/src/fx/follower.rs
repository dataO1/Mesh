//! Envelope follower: lets the music itself move parameters.
//!
//! It calibrates itself. From the last seconds it learns between which
//! levels the music moves, and how often it starts anew. The first gives the
//! threshold and the range, the second attack and release. The output is an
//! S-curve over the learned range, so a quiet and a loud track both use
//! nearly all of 0 to 1, and peaks bend towards the end and never stick
//! to it.

use super::chain::{Chain, FollowerDef, Source};
use super::dsp::{CutPair, RATE};
use super::rack::{Frame, Route};
use crate::types::{StereoSample, NUM_STEMS};

/// Below this nothing is music, in dB
const FLOOR: f32 = -66.0;
/// Levels this far below the loud parts are gaps. They are not learned.
const GAP: f32 = 36.0;
/// What was heard this long ago counts half, in seconds
const HALF_LIFE: f32 = 4.0;
/// Share of the time below the lower and above the upper learned level
const OUTSIDE: f32 = 0.1;
/// Smallest learned range in dB. Small at the end, so that dense basses move
/// too. Large at first, when little is known.
const LEAST: (f32, f32) = (12.0, 3.0);
/// Seconds until the smaller one counts
const KNOWN: f32 = 2.0;
/// Steepness that puts the learned levels at 0.1 and 0.9
const STEEP: f32 = 4.394;
/// A new start needs at least this much less level before it, in dB
const REARM: f32 = 4.0;
/// Level bins of 1 dB from FLOOR up
const BINS: usize = 80;
/// Steps between two looks at the learned levels
const LOOK: u32 = 16;
/// Steps between two points for the editor
const SHOW: u32 = 8;

/// What the editor draws
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FollowerPoint {
    /// Level of the music and the level after attack and release, in dB
    pub input: f32,
    pub level: f32,
    /// Learned range in dB
    pub low: f32,
    pub high: f32,
    /// 0 to 1
    pub out: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
}

pub struct Listener {
    pub routes: Vec<Route>,
    stems: [bool; NUM_STEMS],
    cut: CutPair,
    cuts: (f32, f32),
    speed: f32,
    energy: f32,
    now: FollowerPoint,
    /// Weight of each level, newer ones are heavier
    bins: [f32; BINS],
    gain: f32,
    heard: f32,
    steps: u32,
    /// Mean time between two starts in seconds, and since the last one
    interval: Option<f32>,
    since: f32,
    loud: bool,
}

impl Listener {
    /// `always` also without anything to move, for the editor
    pub fn new(chain: &Chain, always: bool) -> Result<Option<Self>, String> {
        let def = &chain.follower;
        if def.moves.is_empty() && !always {
            return Ok(None);
        }
        let routes = chain.moves(Source::Audio).iter().map(|m| Route::new(chain, m)).collect::<Result<_, _>>()?;
        let mut new = Self {
            routes,
            stems: std::array::from_fn(|s| if def.stems.is_empty() { chain.parts.iter().any(|p| p.has(s)) } else { def.stems.iter().any(|d| *d as usize == s) }),
            cut: CutPair::default(),
            cuts: (0.0, 0.0),
            speed: 1.0,
            energy: 0.0,
            now: FollowerPoint { input: FLOOR, level: FLOOR, low: FLOOR, high: FLOOR + LEAST.0, ..Default::default() },
            bins: [0.0; BINS],
            gain: 1.0,
            heard: 0.0,
            steps: 0,
            interval: None,
            since: 0.0,
            loud: false,
        };
        new.set(def.low_cut, def.high_cut, def.speed);
        Ok(Some(new))
    }

    pub fn set(&mut self, low_cut: f32, high_cut: f32, speed: f32) {
        self.cuts = (low_cut, high_cut);
        self.speed = speed.max(0.01);
    }

    pub fn now(&self) -> FollowerPoint {
        self.now
    }

    pub fn out(&self) -> f32 {
        self.now.out
    }

    /// A point for the editor from time to time
    pub fn point(&self) -> Option<FollowerPoint> {
        (self.steps % SHOW == 0).then_some(self.now)
    }

    /// Listen to one step
    pub fn listen(&mut self, stems: &[Frame; NUM_STEMS], n: usize, bpm: f32) {
        self.cut.set(self.cuts.0, self.cuts.1);
        let mut sum = 0.0;
        for i in 0..n {
            let mut s = StereoSample::silence();
            stems.iter().zip(self.stems).filter(|(_, on)| *on).for_each(|(stem, _)| s += stem[i]);
            let s = self.cut.process(s);
            sum += 0.5 * (s.left * s.left + s.right * s.right);
        }
        let step = n as f32 / RATE;
        let keep = |ms: f32| (-step * 1_000.0 / ms).exp();
        // Short enough for hits, long enough for the waves of a bass
        let c = keep(4.0);
        self.energy = c * self.energy + (1.0 - c) * sum / n.max(1) as f32;
        let input = (10.0 * (self.energy + 1e-12).log10()).max(FLOOR);

        let now = &mut self.now;
        now.input = input;
        let range = now.high - now.low;
        let music = input > FLOOR + 1.0;
        let interval = self.interval.unwrap_or(30.0 / bpm.max(30.0));
        now.attack_ms = (40.0 * interval).clamp(3.0, 15.0) / self.speed;
        now.release_ms = (350.0 * interval).clamp(25.0, 350.0) / self.speed;
        // After a gap the way up must not be long
        let target = if self.heard > 0.0 { input.max(now.low - range) } else { input };
        let c = if self.heard == 0.0 { 0.0 } else { keep(if target > now.level { now.attack_ms } else { now.release_ms }) };
        now.level = c * now.level + (1.0 - c) * target;

        if music {
            self.since += step;
            let at = (input - now.low) / range;
            if !self.loud && at > 0.6 {
                self.loud = true;
                if self.heard > 0.1 {
                    let gap = self.since.clamp(0.06, 1.0);
                    self.interval = Some(interval + 0.25 * (gap - interval));
                }
                self.since = 0.0;
            } else if self.loud && at < 0.6 - (REARM / range).max(0.25) {
                self.loud = false;
            }
            if self.since > 2.0 * interval {
                // Nothing starts anew, so slower
                self.interval = Some((interval + 0.5 * step).min(1.0));
            }
            // A drop to a much lower level is learned after a while
            if input > now.high - GAP || self.since > 2.0 {
                self.gain *= 2f32.powf(step / HALF_LIFE);
                if self.gain > 1e6 {
                    self.bins.iter_mut().for_each(|b| *b /= self.gain);
                    self.gain = 1.0;
                }
                let bin = ((now.level - FLOOR) as usize).min(BINS - 1);
                self.bins[bin] += self.gain;
                self.heard += step;
            }
        }
        self.steps = self.steps.wrapping_add(1);
        if self.heard > 0.0 && (self.steps % LOOK == 0 || self.heard <= step) {
            self.learn();
        }
        let now = &mut self.now;
        let middle = 0.5 * (now.low + now.high);
        now.out = if self.heard > 0.0 { 1.0 / (1.0 + (-STEEP * (now.level - middle) / (now.high - now.low)).exp()) } else { 0.0 };
    }

    fn learn(&mut self) {
        let total: f32 = self.bins.iter().sum();
        let level = |share: f32| {
            let mut left = share * total;
            for (i, b) in self.bins.iter().enumerate() {
                if *b > 0.0 && left <= *b {
                    return FLOOR + i as f32 + left / b;
                }
                left -= b;
            }
            FLOOR + BINS as f32
        };
        let (mut low, mut high) = (level(OUTSIDE), level(1.0 - OUTSIDE));
        let least = LEAST.0 + (LEAST.1 - LEAST.0) * (self.heard / KNOWN).min(1.0);
        let missing = (least - (high - low)).max(0.0);
        low -= 0.5 * missing;
        high += 0.5 * missing;
        // Later changes of the range are not heard as movement
        let c = if self.heard < 0.1 { 1.0 } else { 0.06 };
        self.now.low += c * (low - self.now.low);
        self.now.high += c * (high - self.now.high);
    }
}

impl FollowerDef {
    pub(super) fn problem(&self) -> Option<(&'static str, String)> {
        if !(20.0..=5_000.0).contains(&self.low_cut) {
            return Some(("low_cut", "`low_cut` must be between 20 and 5000 Hz".into()));
        }
        if !(100.0..=20_000.0).contains(&self.high_cut) || self.high_cut <= self.low_cut {
            return Some(("high_cut", "`high_cut` must be between 100 and 20000 Hz and above `low_cut`".into()));
        }
        (!(0.25..=4.0).contains(&self.speed)).then(|| ("speed", "`speed` must be between 0.25 and 4".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::dsp::{undb, TICK};
    use super::*;

    fn listener() -> Listener {
        Listener::new(&Chain::empty("Test"), true).unwrap().unwrap()
    }

    /// 200 Hz with this level in dB over time. Returns all points.
    fn hear(l: &mut Listener, seconds: f32, level: impl Fn(f32) -> f32) -> Vec<FollowerPoint> {
        (0..(seconds * RATE) as usize / TICK)
            .map(|step| {
                let mut stems = [[StereoSample::silence(); TICK]; NUM_STEMS];
                for (i, s) in stems[2].iter_mut().enumerate() {
                    let t = (step * TICK + i) as f32 / RATE;
                    *s = StereoSample::mono(undb(level(t)) * (std::f32::consts::TAU * 200.0 * t).sin());
                }
                l.listen(&stems, TICK, 174.0);
                l.now
            })
            .collect()
    }

    fn spread(points: &[FollowerPoint]) -> (f32, f32, f32) {
        let mut out: Vec<f32> = points.iter().map(|p| p.out).collect();
        out.sort_by(f32::total_cmp);
        (out[out.len() / 20], out[out.len() * 19 / 20], out.iter().filter(|o| **o > 0.99).count() as f32 / out.len() as f32)
    }

    /// Notes that decay by `deep` dB, `every` seconds
    fn notes(loud: f32, deep: f32, every: f32) -> impl Fn(f32) -> f32 {
        move |t| loud - deep * (t / every).fract()
    }

    #[test]
    fn any_level_and_depth_uses_the_range() {
        for loud in [-45.0, -20.0, 3.0] {
            for deep in [6.0, 12.0, 24.0] {
                let points = hear(&mut listener(), 8.0, notes(loud, deep, 0.35));
                let (low, high, stuck) = spread(&points[points.len() / 2..]);
                assert!(low < 0.25 && high > 0.75 && stuck < 0.02, "{loud} {deep}: {low} {high} {stuck}");
            }
        }
    }

    #[test]
    fn fast_music_gets_short_times() {
        let times = |every: f32| *hear(&mut listener(), 8.0, notes(-12.0, 18.0, every)).last().unwrap();
        let (fast, slow) = (times(0.09), times(0.7));
        assert!(fast.release_ms < 45.0 && slow.release_ms > 150.0, "{fast:?} {slow:?}");
        assert!(fast.attack_ms < slow.attack_ms);
    }

    #[test]
    fn steady_and_silent_sounds_do_not_flicker() {
        let points = hear(&mut listener(), 6.0, |_| -15.0);
        let (low, high, _) = spread(&points[points.len() / 2..]);
        assert!(high - low < 0.1, "{low} {high}");
        assert!(hear(&mut listener(), 1.0, |_| -120.0).iter().all(|p| p.out == 0.0));
        // Gaps close it, and do not change what was learned
        let mut l = listener();
        hear(&mut l, 6.0, notes(-12.0, 12.0, 0.35));
        let before = l.now;
        let gap = *hear(&mut l, 3.0, |_| -120.0).last().unwrap();
        assert!(gap.out < 0.02 && (gap.high - before.high).abs() < 1.0 && (gap.low - before.low).abs() < 2.0, "{before:?} {gap:?}");
    }

    #[test]
    fn a_new_level_is_learned() {
        let mut l = listener();
        hear(&mut l, 10.0, notes(-5.0, 10.0, 0.35));
        let points = hear(&mut l, 24.0, notes(-35.0, 10.0, 0.35));
        let (low, high, _) = spread(&points[points.len() * 3 / 4..]);
        assert!(low < 0.3 && high > 0.7, "{low} {high}");
    }
}
