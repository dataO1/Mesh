//! Background work that is running right now
//!
//! Only for the log: when the audio callback is slow or the sound drops out,
//! it says what else was going on.

use std::sync::atomic::{AtomicU32, Ordering};

/// Work that can take time away from the audio
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    TrackLoad,
    Suggestions,
    HistoryWrite,
    BufferReturn,
}

const ALL: [(Activity, &str); 4] = [
    (Activity::TrackLoad, "track load"),
    (Activity::Suggestions, "suggestions"),
    (Activity::HistoryWrite, "history write"),
    (Activity::BufferReturn, "buffer return"),
];

static RUNNING: [AtomicU32; ALL.len()] = [const { AtomicU32::new(0) }; ALL.len()];

/// The work counts as running until this is dropped
#[must_use]
pub struct Running(Activity);

/// Note the start of some work
pub fn begin(activity: Activity) -> Running {
    RUNNING[activity as usize].fetch_add(1, Ordering::Relaxed);
    Running(activity)
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING[self.0 as usize].fetch_sub(1, Ordering::Relaxed);
    }
}

/// What was running at one moment
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snapshot([bool; ALL.len()]);

/// What is running now. Safe to call from the audio callback.
pub fn snapshot() -> Snapshot {
    Snapshot(std::array::from_fn(|i| RUNNING[i].load(Ordering::Relaxed) > 0))
}

impl std::fmt::Display for Snapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut names = ALL.iter().filter(|(a, _)| self.0[*a as usize]).map(|(_, name)| *name);
        f.write_str(names.next().unwrap_or("nothing"))?;
        names.try_for_each(|name| write!(f, ", {name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_is_listed_while_it_runs() {
        assert_eq!(Snapshot::default().to_string(), "nothing");
        let load = begin(Activity::TrackLoad);
        let again = begin(Activity::TrackLoad);
        let query = begin(Activity::Suggestions);
        let has = |a: Activity| snapshot().0[a as usize];
        assert_eq!(Snapshot([true, true, false, false]).to_string(), "track load, suggestions");
        drop(load);
        assert!(has(Activity::TrackLoad) && has(Activity::Suggestions));
        drop((again, query));
    }
}
