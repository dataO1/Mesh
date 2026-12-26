//! Tracks which decks count as active suggestion seeds.
//!
//! A deck joins when it is playing with volume above 0. It leaves when it is
//! stopped or paused, when a different track is loaded, or when its volume has
//! been 0 without a break for [`SILENCE_BARS`] bars at the global BPM. Short
//! kills keep the deck in the set, so the suggestion list stays put.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

/// Bars of continuous silence (volume 0) after which a deck leaves the set.
pub const SILENCE_BARS: f64 = 16.0;

/// Number of decks tracked.
pub const DECKS: usize = 4;

/// Silence window for the current global BPM: `SILENCE_BARS * 240 / bpm` seconds.
pub fn silence_window(bpm: f64) -> Duration {
    let bpm = if bpm.is_finite() && bpm > 1.0 { bpm } else { 128.0 };
    Duration::from_secs_f64(SILENCE_BARS * 240.0 / bpm)
}

/// What a deck is doing right now.
#[derive(Debug, Clone, Copy)]
pub struct DeckObservation<'a> {
    pub playing: bool,
    pub volume: f32,
    pub track: Option<&'a str>,
}

#[derive(Debug, Default, Clone)]
struct DeckSeed {
    /// Track path while the deck is in the active set
    joined: Option<String>,
    /// When the volume reached 0 (cleared when it comes back)
    silent_since: Option<Instant>,
    /// Bumped on every volume crossing, so outdated silence timers are ignored
    silence_gen: u64,
}

/// Remembers each deck's seed state across events.
#[derive(Debug, Default)]
pub struct ActiveSeedTracker {
    decks: [DeckSeed; DECKS],
    active: BTreeSet<String>,
}

impl ActiveSeedTracker {
    /// Record a volume crossing. Returns the deck's new silence generation.
    /// Call when the volume goes from >0 to 0 (`silent = true`) or back.
    pub fn note_volume(&mut self, deck: usize, silent: bool, now: Instant) -> u64 {
        let Some(d) = self.decks.get_mut(deck) else { return 0 };
        d.silence_gen = d.silence_gen.wrapping_add(1);
        d.silent_since = if silent { Some(now) } else { None };
        d.silence_gen
    }

    /// Current silence generation of a deck (for discarding outdated timers).
    pub fn silence_gen(&self, deck: usize) -> u64 {
        self.decks.get(deck).map_or(0, |d| d.silence_gen)
    }

    /// Remaining silence before the deck leaves, if it is joined and silent.
    pub fn silence_remaining(&self, deck: usize, now: Instant, window: Duration) -> Option<Duration> {
        let d = self.decks.get(deck)?;
        d.joined.as_ref()?;
        let since = d.silent_since?;
        Some(window.saturating_sub(now.saturating_duration_since(since)))
    }

    /// Apply the current deck states. Returns true when the active set changed.
    pub fn update(&mut self, obs: &[DeckObservation<'_>; DECKS], now: Instant, window: Duration) -> bool {
        for (d, o) in self.decks.iter_mut().zip(obs.iter()) {
            // A different track (or none) loaded: leave.
            if d.joined.is_some() && d.joined.as_deref() != o.track {
                d.joined = None;
            }
            if !o.playing {
                d.joined = None;
                continue;
            }
            if o.volume > 0.0 {
                d.silent_since = None;
                if d.joined.is_none() {
                    d.joined = o.track.map(str::to_string);
                }
            } else if d.joined.is_some() {
                let since = *d.silent_since.get_or_insert(now);
                if now.saturating_duration_since(since) >= window {
                    d.joined = None;
                }
            }
        }
        let active: BTreeSet<String> = self.decks.iter().filter_map(|d| d.joined.clone()).collect();
        let changed = active != self.active;
        self.active = active;
        changed
    }

    /// Active seed paths, sorted.
    pub fn active_paths(&self) -> Vec<String> {
        self.active.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs<'a>(playing: bool, volume: f32, track: Option<&'a str>) -> DeckObservation<'a> {
        DeckObservation { playing, volume, track }
    }
    const IDLE: DeckObservation<'static> = DeckObservation { playing: false, volume: 0.0, track: None };

    #[test]
    fn window_is_sixteen_bars() {
        let w = silence_window(174.0).as_secs_f64();
        assert!((w - 16.0 * 240.0 / 174.0).abs() < 1e-9);
        assert!((w - 22.07).abs() < 0.01);
    }

    #[test]
    fn short_kill_keeps_the_set() {
        let mut t = ActiveSeedTracker::default();
        let t0 = Instant::now();
        let window = silence_window(174.0);
        assert!(t.update(&[obs(true, 1.0, Some("a")), IDLE, IDLE, IDLE], t0, window));

        // Kill for 5 seconds, then bring it back.
        t.note_volume(0, true, t0);
        let t5 = t0 + Duration::from_secs(5);
        assert!(!t.update(&[obs(true, 0.0, Some("a")), IDLE, IDLE, IDLE], t5, window));
        t.note_volume(0, false, t5);
        assert!(!t.update(&[obs(true, 1.0, Some("a")), IDLE, IDLE, IDLE], t5, window));
        assert_eq!(t.active_paths(), vec!["a".to_string()]);
    }

    #[test]
    fn sixteen_bars_of_silence_removes_the_deck() {
        let mut t = ActiveSeedTracker::default();
        let t0 = Instant::now();
        let window = silence_window(174.0);
        t.update(&[obs(true, 1.0, Some("a")), obs(true, 1.0, Some("b")), IDLE, IDLE], t0, window);
        t.note_volume(1, true, t0);
        let almost = t0 + window - Duration::from_millis(10);
        assert!(!t.update(&[obs(true, 1.0, Some("a")), obs(true, 0.0, Some("b")), IDLE, IDLE], almost, window));
        let after = t0 + window;
        assert!(t.update(&[obs(true, 1.0, Some("a")), obs(true, 0.0, Some("b")), IDLE, IDLE], after, window));
        assert_eq!(t.active_paths(), vec!["a".to_string()]);
    }

    #[test]
    fn same_tracks_on_other_decks_is_no_change() {
        let mut t = ActiveSeedTracker::default();
        let t0 = Instant::now();
        let w = silence_window(128.0);
        t.update(&[obs(true, 1.0, Some("a")), obs(true, 1.0, Some("b")), IDLE, IDLE], t0, w);
        assert!(!t.update(&[IDLE, IDLE, obs(true, 1.0, Some("b")), obs(true, 1.0, Some("a"))], t0, w));
    }

    #[test]
    fn silent_cue_has_not_joined() {
        let mut t = ActiveSeedTracker::default();
        let t0 = Instant::now();
        let w = silence_window(128.0);
        assert!(!t.update(&[obs(true, 0.0, Some("a")), IDLE, IDLE, IDLE], t0, w));
        assert!(t.active_paths().is_empty());
    }

    #[test]
    fn stop_and_new_track_leave() {
        let mut t = ActiveSeedTracker::default();
        let t0 = Instant::now();
        let w = silence_window(128.0);
        t.update(&[obs(true, 1.0, Some("a")), IDLE, IDLE, IDLE], t0, w);
        assert!(t.update(&[obs(false, 1.0, Some("a")), IDLE, IDLE, IDLE], t0, w));
        t.update(&[obs(true, 1.0, Some("a")), IDLE, IDLE, IDLE], t0, w);
        assert!(t.update(&[obs(true, 1.0, Some("c")), IDLE, IDLE, IDLE], t0, w));
        assert_eq!(t.active_paths(), vec!["c".to_string()]);
    }

    #[test]
    fn a_to_ab_and_back_is_two_changes() {
        let mut t = ActiveSeedTracker::default();
        let t0 = Instant::now();
        let w = silence_window(128.0);
        t.update(&[obs(true, 1.0, Some("a")), IDLE, IDLE, IDLE], t0, w);
        assert!(t.update(&[obs(true, 1.0, Some("a")), obs(true, 1.0, Some("b")), IDLE, IDLE], t0, w));
        assert!(t.update(&[obs(true, 1.0, Some("a")), IDLE, IDLE, IDLE], t0, w));
    }
}
