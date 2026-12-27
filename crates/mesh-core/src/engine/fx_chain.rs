//! Effect chain of a stem that plays out when its input stops

use crate::effect::{Effect, MultibandHost, PlayOut};
use crate::types::StereoBuffer;

/// Fade of a chain that has to make room for the next one (20 ms)
const FORCED_FADE: usize = 960;
/// Crossfade of the input when a chain is replaced (5 ms)
const SWITCH_FADE: usize = 240;

/// A replaced chain that still sounds
struct Retired {
    host: Box<MultibandHost>,
    play_out: PlayOut,
    /// Frames left when it has to stop early
    fade: Option<usize>,
}

/// The effects of one stem
pub struct FxChain {
    host: Box<MultibandHost>,
    play_out: PlayOut,
    retired: [Option<Retired>; 2],
    /// Frames for which the previous chain still gets input
    switching: usize,
    /// Chains that are done and wait to be freed outside of the audio thread
    finished: [Option<Box<MultibandHost>>; 4],
    buffer: StereoBuffer,
}

impl FxChain {
    pub fn new(buffer_size: usize) -> Self {
        Self {
            host: Box::new(MultibandHost::new(buffer_size)),
            play_out: PlayOut::sleeping(),
            retired: [None, None],
            switching: 0,
            finished: [None, None, None, None],
            buffer: StereoBuffer::silence(buffer_size),
        }
    }

    pub fn host(&self) -> &MultibandHost {
        &self.host
    }

    pub fn host_mut(&mut self) -> &mut MultibandHost {
        &mut self.host
    }

    /// Whether something can still be heard without input
    pub fn is_ringing(&self) -> bool {
        !self.play_out.is_asleep() || self.retired.iter().any(Option::is_some)
    }

    /// Replace the chain. The old one plays out.
    pub fn swap(&mut self, host: Box<MultibandHost>) {
        let old = Retired {
            host: std::mem::replace(&mut self.host, host),
            play_out: std::mem::replace(&mut self.play_out, PlayOut::sleeping()),
            fade: None,
        };
        if old.play_out.is_asleep() {
            self.finish(old.host);
            return;
        }
        self.switching = SWITCH_FADE;
        let [newer, older] = &mut self.retired;
        let mut previous = newer.replace(Retired { play_out: PlayOut::default(), ..old });
        if let Some(chain) = &mut previous {
            chain.fade = Some(FORCED_FADE);
            if let Some(oldest) = std::mem::replace(older, previous) {
                self.finish(oldest.host);
            }
        }
    }

    fn finish(&mut self, host: Box<MultibandHost>) {
        // Emptied after every buffer. If it is full, freeing here is the
        // lesser evil.
        if let Some(slot) = self.finished.iter_mut().find(|s| s.is_none()) {
            *slot = Some(host);
        }
    }

    /// Take a chain that can be freed
    pub fn take_finished(&mut self) -> Option<Box<MultibandHost>> {
        self.finished.iter_mut().find_map(Option::take)
    }

    /// Process a block. `has_input` is false when the deck is stopped or the
    /// stem is muted. `buffer` is silent then.
    pub fn process(&mut self, buffer: &mut StereoBuffer, has_input: bool) {
        // Input for the previous chain while it is being replaced
        self.buffer.set_len_from_capacity(buffer.len());
        self.buffer.fill_silence();
        if self.switching > 0 {
            for (s, old) in buffer.iter_mut().zip(self.buffer.iter_mut()) {
                let share = self.switching as f32 / SWITCH_FADE as f32;
                *old = s.scale(share);
                *s = s.scale(1.0 - share);
                self.switching = self.switching.saturating_sub(1);
            }
        }

        if has_input {
            self.play_out.wake();
            self.host.process(buffer);
        } else if !self.play_out.is_asleep() {
            self.host.process(buffer);
            if self.play_out.follow(buffer) {
                self.host.reset();
            }
        }

        for slot in 0..self.retired.len() {
            let Some(chain) = &mut self.retired[slot] else { continue };
            if slot > 0 {
                self.buffer.fill_silence();
            }
            chain.host.process(&mut self.buffer);
            let mut done = chain.play_out.follow(&mut self.buffer);
            if let Some(left) = &mut chain.fade {
                for s in self.buffer.iter_mut() {
                    *s = s.scale(*left as f32 / FORCED_FADE as f32);
                    *left = left.saturating_sub(1);
                }
                done |= *left == 0;
            }
            buffer.add_buffer(&self.buffer);
            if done {
                if let Some(chain) = self.retired[slot].take() {
                    self.finish(chain.host);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::native::DelayEffect;
    use crate::types::StereoSample;

    /// Chain with a 100 ms echo
    fn echo(feedback: f32) -> Box<MultibandHost> {
        let mut delay = DelayEffect::new();
        delay.set_param(0, 0.045); // about 100 ms
        delay.set_param(1, feedback);
        delay.set_param(2, 0.5);
        let mut host = Box::new(MultibandHost::new(256));
        host.add_effect_to_band(0, Box::new(delay)).unwrap();
        host
    }

    fn block(chain: &mut FxChain, level: Option<f32>) -> f32 {
        let l = level.unwrap_or(0.0);
        let mut b = StereoBuffer::from_vec(vec![StereoSample::new(l, l); 256]);
        chain.process(&mut b, level.is_some());
        b.iter().fold(0.0, |m, s| m.max(s.left.abs()))
    }

    /// Loudest block of the next `ms` milliseconds without input
    fn listen(chain: &mut FxChain, ms: usize) -> f32 {
        (0..ms * 48 / 256).map(|_| block(chain, None)).fold(0.0, f32::max)
    }

    #[test]
    fn echo_goes_on_without_input_then_sleeps_and_does_not_return() {
        let mut chain = FxChain::new(256);
        chain.swap(echo(0.5));
        for _ in 0..20 {
            block(&mut chain, Some(0.5));
        }
        assert!(listen(&mut chain, 300) > 0.05);
        listen(&mut chain, 6_000);
        assert!(!chain.is_ringing());
        // Quiet input brings nothing old back
        assert!((0..100).all(|_| block(&mut chain, Some(0.0)) < 1e-4));
    }

    #[test]
    fn replaced_chain_plays_out_and_is_handed_over() {
        let mut chain = FxChain::new(256);
        chain.swap(echo(0.5));
        assert!(chain.take_finished().is_some());
        for _ in 0..20 {
            block(&mut chain, Some(0.5));
        }
        chain.swap(Box::new(MultibandHost::new(256)));
        assert!(listen(&mut chain, 200) > 0.05);
        assert!(chain.take_finished().is_none());
        listen(&mut chain, 8_000);
        assert!(!chain.is_ringing());
        assert!(chain.take_finished().is_some());
    }

    #[test]
    fn many_swaps_never_pile_up() {
        let mut chain = FxChain::new(256);
        for _ in 0..10 {
            chain.swap(echo(0.9));
            block(&mut chain, Some(0.5));
            while chain.take_finished().is_some() {}
        }
        assert!(chain.retired.iter().filter(|r| r.is_some()).count() <= 2);
    }

    #[test]
    fn an_endless_effect_is_stopped() {
        let mut chain = FxChain::new(256);
        chain.swap(echo(1.0));
        // Feedback is limited inside the effect, so this only checks the limit
        for _ in 0..40 {
            block(&mut chain, Some(0.9));
        }
        listen(&mut chain, 31_500);
        assert!(!chain.is_ringing());
    }
}
