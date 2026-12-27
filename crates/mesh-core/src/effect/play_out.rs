//! Effects play out: echoes and reverbs go on when their input stops
//!
//! [`PlayOut`] watches an effect without input and tells when it can sleep.
//! [`Slot`] uses it for a single effect that is bypassed.

use super::Effect;
use crate::types::{StereoBuffer, SAMPLE_RATE};

/// Output below this level counts as silence (-80 dBFS)
const SILENCE: f32 = 1e-4;
/// Silence of this length puts the effect to sleep
const QUIET_FRAMES: u32 = SAMPLE_RATE;
/// Some effects never go quiet (full feedback, neural effects). They are
/// faded out after this time without input.
const LONGEST_FRAMES: u32 = SAMPLE_RATE * 30;
const FADE_FRAMES: u32 = SAMPLE_RATE;
/// Crossfade when an effect is switched on or off (5 ms)
const SWITCH_STEP: f32 = 1.0 / 240.0;

/// Follows an effect that gets no input until it is quiet
#[derive(Debug, Default)]
pub struct PlayOut {
    without_input: u32,
    quiet: u32,
    asleep: bool,
}

impl PlayOut {
    pub fn sleeping() -> Self {
        Self { asleep: true, ..Self::default() }
    }

    pub fn is_asleep(&self) -> bool {
        self.asleep
    }

    /// There is input again
    pub fn wake(&mut self) {
        *self = Self::default();
    }

    /// Check the output of a block without input. Returns true when the
    /// effect has just fallen asleep.
    pub fn follow(&mut self, output: &mut StereoBuffer) -> bool {
        let frames = output.len() as u32;
        let end = self.without_input.saturating_add(frames);
        if end > LONGEST_FRAMES {
            for (i, s) in output.iter_mut().enumerate() {
                let over = (self.without_input + i as u32).saturating_sub(LONGEST_FRAMES);
                *s = s.scale(1.0 - (over as f32 / FADE_FRAMES as f32).min(1.0));
            }
        }
        self.without_input = end;
        let loud = output.iter().any(|s| s.left.abs().max(s.right.abs()) > SILENCE);
        self.quiet = if loud { 0 } else { self.quiet + frames };
        if self.quiet >= QUIET_FRAMES || end >= LONGEST_FRAMES + FADE_FRAMES {
            self.asleep = true;
        }
        self.asleep
    }
}

/// Bypass state of one effect in a chain.
///
/// A bypassed effect gets silence, and what it still plays is added to the
/// signal that passes by.
#[derive(Debug)]
pub struct Slot {
    bypassed: bool,
    /// How much input the effect gets, 0 to 1
    input_gain: f32,
    play_out: PlayOut,
}

impl Slot {
    /// Slot for an effect that joins a chain
    pub fn new(effect: &dyn Effect) -> Self {
        let bypassed = effect.is_bypassed();
        Self {
            bypassed,
            input_gain: if bypassed { 0.0 } else { 1.0 },
            play_out: if bypassed { PlayOut::sleeping() } else { PlayOut::default() },
        }
    }

    pub fn is_bypassed(&self) -> bool {
        self.bypassed
    }

    pub fn set_bypass(&mut self, effect: &mut dyn Effect, bypass: bool) {
        self.bypassed = bypass;
        if !bypass {
            effect.set_bypass(false);
            self.play_out.wake();
        }
    }

    /// Run the effect on `buffer`. `delay` holds the dry signal back by the
    /// effect's latency, `mix` is dry/wet, `wet` is a work buffer.
    pub fn process(
        &mut self,
        effect: &mut dyn Effect,
        mix: f32,
        mut delay: impl FnMut(crate::types::StereoSample) -> crate::types::StereoSample,
        buffer: &mut StereoBuffer,
        wet: &mut StereoBuffer,
    ) {
        if mix <= 0.0 || (self.bypassed && self.play_out.is_asleep()) {
            for s in buffer.iter_mut() {
                *s = delay(*s);
            }
            return;
        }

        let target = if self.bypassed { 0.0 } else { 1.0 };
        let mut gain = self.input_gain;
        let mut next_gain = move || {
            gain = if gain < target { (gain + SWITCH_STEP).min(target) } else { (gain - SWITCH_STEP).max(target) };
            gain
        };

        wet.copy_from(buffer);
        if self.input_gain != 1.0 || target != 1.0 {
            let mut g = next_gain.clone();
            for s in wet.iter_mut() {
                *s = s.scale(g());
            }
        }
        effect.process(wet);
        let without_input = self.bypassed && self.input_gain == 0.0;
        if without_input && self.play_out.follow(wet) {
            effect.reset();
            effect.set_bypass(true);
        }
        for (s, w) in buffer.iter_mut().zip(wet.iter()) {
            self.input_gain = next_gain();
            let dry = delay(*s).scale(1.0 - mix * self.input_gain);
            *s = dry;
            *s += w.scale(mix);
        }
    }
}
