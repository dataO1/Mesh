//! Says in the log which audio callbacks were slow, and why

use std::fmt;
use std::time::{Duration, Instant};

use crate::activity;

/// Time spent in the parts of a callback
#[derive(Debug, Clone, Copy, Default)]
pub struct Parts {
    pub commands: Duration,
    pub stretch: Duration,
    pub effects: Duration,
    pub mix: Duration,
    /// A track was put on a deck
    pub new_track: bool,
}

/// A callback that took long or came late
#[derive(Debug, Clone, Copy)]
pub struct SlowCallback {
    took: Duration,
    allowed: Duration,
    late: Duration,
    parts: Parts,
    playing: usize,
    activity: activity::Snapshot,
}

/// Watches the callbacks
#[derive(Default)]
pub struct CallbackWatch {
    last_begin: Option<Instant>,
}

impl CallbackWatch {
    /// Call at the end of each callback. `allowed`: length of its buffer.
    pub fn check(
        &mut self,
        begin: Instant,
        allowed: Duration,
        parts: Parts,
        playing: usize,
    ) -> Option<SlowCallback> {
        let took = begin.elapsed();
        let gap = self.last_begin.replace(begin).map_or(allowed, |last| begin - last);
        // Desktop sound systems call in bursts, only the embedded one is steady
        let late = if cfg!(feature = "embedded-rt") { gap.saturating_sub(allowed) } else { Duration::ZERO };
        (took > allowed * 3 / 4 || late > allowed / 2).then(|| SlowCallback {
            took,
            allowed,
            late,
            parts,
            playing,
            activity: activity::snapshot(),
        })
    }
}

impl fmt::Display for SlowCallback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ms = |d: Duration| d.as_secs_f64() * 1e3;
        let Parts { commands, stretch, effects, mix, new_track } = self.parts;
        write!(
            f,
            "slow callback: {:.2} of {:.2} ms, {:.2} ms late | commands {:.2}{}, stretch {:.2}, effects {:.2}, mix {:.2} | decks playing: {} | running: {}",
            ms(self.took), ms(self.allowed), ms(self.late),
            ms(commands), if new_track { " (new track)" } else { "" },
            ms(stretch), ms(effects), ms(mix), self.playing, self.activity,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_slow_callbacks_are_reported() {
        let mut watch = CallbackWatch::default();
        let parts = Parts { commands: Duration::from_micros(4_100), new_track: true, ..Parts::default() };
        let allowed = Duration::from_micros(5_333);
        assert!(watch.check(Instant::now(), Duration::from_secs(60), parts, 1).is_none());
        let begin = Instant::now() - Duration::from_micros(4_500);
        let slow = watch.check(begin, allowed, parts, 2).expect("over three quarters of the time");
        let text = slow.to_string();
        assert!(text.contains("of 5.33 ms") && text.contains("commands 4.10 (new track)"), "{text}");
        assert!(text.contains("decks playing: 2"), "{text}");
    }
}
