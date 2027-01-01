//! Live data for the editor: numbers and audio of a chain
//! while it plays. The audio thread writes, the editor reads, nobody waits.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;

use super::effects::Effect;
use super::picture::METERS;
use crate::types::StereoSample;

/// Audio for the spectrum: input and output as mono
const TAP: usize = 16_384;

struct EffectLive {
    meters: [AtomicU32; METERS],
}

struct Shared {
    effects: Vec<EffectLive>,
    /// Counts processed buffers
    passes: AtomicU32,
    /// Effect whose audio is sent
    selected: AtomicUsize,
}

/// Audio thread side
pub struct LiveSender {
    shared: Arc<Shared>,
    audio: rtrb::Producer<[f32; 2]>,
}

/// Editor side
pub struct LiveView {
    shared: Arc<Shared>,
    audio: rtrb::Consumer<[f32; 2]>,
}

pub fn channel(effects: usize) -> (LiveSender, LiveView) {
    let zero = || AtomicU32::new(0);
    let effects = (0..effects).map(|_| EffectLive { meters: std::array::from_fn(|_| zero()) }).collect();
    let shared = Arc::new(Shared { effects, passes: zero(), selected: AtomicUsize::new(0) });
    let (producer, consumer) = rtrb::RingBuffer::new(TAP);
    (LiveSender { shared: shared.clone(), audio: producer }, LiveView { shared, audio: consumer })
}

impl LiveSender {
    pub(super) fn effect(&mut self, index: usize, fx: &dyn Effect, input: &[StereoSample], output: &[StereoSample]) {
        let Some(e) = self.shared.effects.get(index) else { return };
        let mut meters = [0.0; METERS];
        fx.meters(&mut meters);
        e.meters.iter().zip(meters).for_each(|(a, v)| a.store(v.to_bits(), Relaxed));
        if self.shared.selected.load(Relaxed) == index {
            let mono = |s: &StereoSample| 0.5 * (s.left + s.right);
            for (i, o) in input.iter().zip(output) {
                // Full when nobody looks
                let _ = self.audio.push([mono(i), mono(o)]);
            }
        }
    }

    pub(super) fn pass(&mut self) {
        self.shared.passes.fetch_add(1, Relaxed);
    }
}

impl LiveView {
    pub fn select(&self, effect: usize) {
        self.shared.selected.store(effect, Relaxed);
    }

    /// Changes while the chain is at work
    pub fn passes(&self) -> u32 {
        self.shared.passes.load(Relaxed)
    }

    pub fn meters(&self, effect: usize) -> [f32; METERS] {
        self.shared.effects.get(effect).map_or([0.0; METERS], |e| std::array::from_fn(|i| f32::from_bits(e.meters[i].load(Relaxed))))
    }

    /// Input and output of the selected effect since the last call
    pub fn audio(&mut self) -> Vec<[f32; 2]> {
        std::iter::from_fn(|| self.audio.pop().ok()).collect()
    }
}
