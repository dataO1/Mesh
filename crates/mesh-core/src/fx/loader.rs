//! Builds racks on a thread of its own: reads files, allocates, computes
//! tables. The newest request for a place wins.

use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};

use super::assets::Assets;
use super::rack::{Rack, Slot};
use super::settings::KNOBS;

/// Where a rack goes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Deck(usize),
    Global,
}

impl Place {
    fn index(self) -> usize {
        match self {
            Place::Deck(d) => d.min(KNOBS - 1),
            Place::Global => KNOBS,
        }
    }
}

struct Request {
    id: u64,
    place: Place,
    library: PathBuf,
    slots: Vec<Slot>,
    live: Option<super::live::LiveSender>,
}

/// A finished rack. Hand it to the engine with [`FxResult::command`].
pub struct FxResult {
    id: u64,
    pub place: Place,
    racks: Result<[Option<Box<Rack>>; 2], String>,
}

/// Carries a result through a message that must be `Clone`
#[derive(Clone)]
pub struct FxReady(Arc<Mutex<Option<FxResult>>>);

impl FxReady {
    pub fn new(result: FxResult) -> Self {
        Self(Arc::new(Mutex::new(Some(result))))
    }

    pub fn take(&self) -> Option<FxResult> {
        self.0.lock().ok()?.take()
    }
}

impl std::fmt::Debug for FxReady {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FxReady")
    }
}

pub type FxResults = tokio::sync::mpsc::UnboundedReceiver<FxResult>;

pub struct Loader {
    requests: mpsc::Sender<Request>,
    newest: [u64; KNOBS + 1],
    next: u64,
}

impl Loader {
    pub fn spawn() -> (Self, FxResults) {
        let (requests, todo) = mpsc::channel::<Request>();
        let (done, results) = tokio::sync::mpsc::unbounded_channel();
        let run = move || {
            crate::rt::pin_to_big_cores();
            let mut assets = Assets::new(&PathBuf::new());
            while let Ok(first) = todo.recv() {
                // Skip requests that are already outdated
                let mut batch = vec![first];
                batch.extend(todo.try_iter());
                for i in 0..batch.len() {
                    if batch[i + 1..].iter().any(|r| r.place == batch[i].place) {
                        continue;
                    }
                    let (id, place, live) = (batch[i].id, batch[i].place, batch[i].live.take());
                    let Request { library, slots, .. } = &batch[i];
                    if assets.root() != library {
                        assets = Assets::new(library);
                    }
                    let mut build = |live| if slots.is_empty() { Ok(None) } else { Rack::build(slots, &mut assets, live).map(|r| Some(Box::new(r))) };
                    let racks = build(live).and_then(|first| Ok([first, if place == Place::Global { build(None)? } else { None }]));
                    if done.send(FxResult { id, place, racks }).is_err() {
                        return;
                    }
                }
            }
        };
        if let Err(e) = std::thread::Builder::new().name("mesh-fx-loader".into()).spawn(run) {
            log::error!("[fx] cannot start the loader: {e}");
        }
        (Self { requests, newest: [0; KNOBS + 1], next: 0 }, results)
    }

    /// Build chains for a place. No slots: remove its effects.
    pub fn load(&mut self, place: Place, library: PathBuf, slots: Vec<Slot>, live: Option<super::live::LiveSender>) {
        self.next += 1;
        self.newest[place.index()] = self.next;
        if self.requests.send(Request { id: self.next, place, library, slots, live }).is_err() {
            log::error!("[fx] the loader has stopped");
        }
    }

    /// Command for the engine. None if a newer request is on its way.
    pub fn accept(&self, result: FxResult) -> Option<Result<super::FxCommand, String>> {
        if result.id != self.newest[result.place.index()] {
            return None;
        }
        Some(result.racks.map(|[first, second]| match result.place {
            Place::Deck(deck) => super::FxCommand::Deck { deck, rack: first },
            Place::Global => super::FxCommand::Global { master: first, cue: second },
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::FxCommand;

    #[test]
    fn outdated_racks_are_dropped() {
        let (mut loader, mut results) = Loader::spawn();
        let mut clear = || {
            loader.load(Place::Deck(0), PathBuf::new(), Vec::new(), None);
            results.blocking_recv().unwrap()
        };
        let (old, new) = (clear(), clear());
        assert!(loader.accept(old).is_none());
        assert!(matches!(loader.accept(new), Some(Ok(FxCommand::Deck { deck: 0, rack: None }))));
    }
}
