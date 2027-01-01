//! The effects as a program sees them: library, settings, knobs. Turns
//! changes into commands for the engine and requests for the loader.

use std::path::Path;

use super::host::FxCommand;
use super::library::Library;
use super::loader::{FxResult, FxResults, Loader, Place};
use super::param::step_beats;
use super::rack::{Edit, Slot};
use super::settings::{Mode, Neutral, Settings, KNOBS};

/// What a knob does at the moment
#[derive(Debug, Clone, PartialEq)]
pub struct KnobState {
    /// Name of the chain
    pub chain: Option<String>,
    pub beats: f32,
    pub value: f32,
    pub neutral: Neutral,
    /// Why the chain could not be loaded
    pub problem: Option<String>,
}

impl Default for KnobState {
    fn default() -> Self {
        Self { chain: None, beats: 1.0, value: 0.5, neutral: Neutral::Middle, problem: None }
    }
}

impl KnobState {
    /// What the knob does, in a few words
    pub fn label(&self) -> &str {
        match (&self.chain, &self.problem) {
            (_, Some(_)) => "cannot load",
            (Some(name), None) => name,
            (None, None) => "No FX",
        }
    }
}

pub struct FxControl {
    library: Library,
    settings: Settings,
    loader: Loader,
    knobs: [KnobState; KNOBS],
    /// Knob that was moved last. Its beat length can be changed.
    last: usize,
}

impl FxControl {
    /// Call [`Self::reload`] when the engine is ready
    pub fn new(collection: &Path) -> (Self, FxResults) {
        let library = Library::open(collection);
        let settings = library.settings();
        let (loader, results) = Loader::spawn();
        let knobs = std::array::from_fn(|i| {
            let neutral = settings.neutral(i);
            KnobState { value: if neutral == Neutral::Middle { 0.5 } else { 0.0 }, neutral, ..KnobState::default() }
        });
        (Self { library, settings, loader, knobs, last: 0 }, results)
    }

    pub fn library(&self) -> &Library {
        &self.library
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn knob(&self, knob: usize) -> &KnobState {
        &self.knobs[knob.min(KNOBS - 1)]
    }

    pub fn last_knob(&self) -> usize {
        self.last
    }

    /// Use another library, for example the one on a stick
    pub fn open(&mut self, library: Library) -> Vec<FxCommand> {
        log::info!("[fx] using {:?}", library.root());
        self.settings = library.settings();
        self.library = library;
        self.reload()
    }

    /// Change the settings, save them and load what changed
    pub fn change(&mut self, edit: impl FnOnce(&mut Settings)) -> Result<Vec<FxCommand>, String> {
        let before = self.settings.clone();
        edit(&mut self.settings);
        if self.settings == before {
            return Ok(Vec::new());
        }
        self.library.save_settings(&self.settings)?;
        let chains = before.mode != self.settings.mode || before.chains(self.settings.mode) != self.settings.chains(self.settings.mode);
        if chains {
            return Ok(self.reload());
        }
        Ok((0..KNOBS).map(|knob| {
            self.knobs[knob].neutral = self.settings.neutral(knob);
            FxCommand::Edit { knob, edit: Edit::Neutral(self.settings.neutral(knob)) }
        }).collect())
    }

    /// Load all chains of the current mode
    pub fn reload(&mut self) -> Vec<FxCommand> {
        let mode = self.settings.mode;
        let root = self.library.root().to_path_buf();
        let mut slots = Vec::new();
        for knob in 0..KNOBS {
            let state = &mut self.knobs[knob];
            state.neutral = self.settings.neutral(knob);
            (state.chain, state.problem) = (None, None);
            let Some(file) = &self.settings.chains(mode)[knob] else { continue };
            match self.library.load(file) {
                Ok(chain) => {
                    state.chain = Some(chain.name.clone());
                    state.beats = chain.beats;
                    slots.push(Slot { knob, chain, neutral: state.neutral, beats: None });
                }
                Err(e) => {
                    log::error!("[fx] {file}: {e}");
                    state.problem = Some(format!("{file}: {e}"));
                }
            }
        }
        match mode {
            Mode::Global => self.loader.load(Place::Global, root, slots, None),
            Mode::Deck => {
                for deck in 0..KNOBS {
                    let own = slots.iter().filter(|s| s.knob == deck).cloned().collect();
                    self.loader.load(Place::Deck(deck), root.clone(), own, None);
                }
            }
        }
        let mut commands = vec![FxCommand::Mode(mode)];
        commands.extend((0..KNOBS).map(|knob| FxCommand::Knob { knob, value: self.knobs[knob].value }));
        commands
    }

    /// A rack is ready
    pub fn accept(&mut self, result: FxResult) -> Option<FxCommand> {
        let place = result.place;
        match self.loader.accept(result)? {
            Ok(command) => Some(command),
            Err(e) => {
                log::error!("[fx] {e}");
                let knobs = match place {
                    Place::Deck(d) => d..d + 1,
                    Place::Global => 0..KNOBS,
                };
                knobs.for_each(|k| self.knobs[k].problem = Some(e.clone()));
                None
            }
        }
    }

    pub fn turn(&mut self, knob: usize, value: f32) -> FxCommand {
        let knob = knob.min(KNOBS - 1);
        self.last = knob;
        self.knobs[knob].value = value.clamp(0.0, 1.0);
        FxCommand::Knob { knob, value: self.knobs[knob].value }
    }

    /// Longer or shorter beats for the knob that was moved last
    pub fn step_beats(&mut self, steps: i32) -> FxCommand {
        let knob = self.last;
        let beats = step_beats(self.knobs[knob].beats, steps);
        self.knobs[knob].beats = beats;
        FxCommand::Edit { knob, edit: Edit::Beats(beats) }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_become_commands_and_racks() {
        let dir = tempfile::tempdir().unwrap();
        let (mut fx, mut results) = FxControl::new(dir.path());
        for mode in [Mode::Deck, Mode::Global] {
            let commands = fx.change(|s| s.mode = mode).unwrap();
            assert!(matches!(commands[0], FxCommand::Mode(m) if m == mode));
        }
        // Racks that were asked for before the last change may still arrive
        let rack = loop {
            match fx.accept(results.blocking_recv().unwrap()) {
                Some(FxCommand::Deck { .. }) | None => {}
                other => break other,
            }
        };
        assert!(matches!(rack, Some(FxCommand::Global { master: Some(_), cue: Some(_) })));
        assert_eq!(fx.knob(0).chain.as_deref(), Some("Reverb Wash"));

        fx.turn(1, 0.7);
        let before = fx.knob(1).beats;
        assert!(matches!(fx.step_beats(3), FxCommand::Edit { knob: 1, edit: Edit::Beats(b) } if b == 2.0 * before));

        // A broken file leaves the other chains alone
        std::fs::write(fx.library().path("build-up"), "name: [").unwrap();
        fx.reload();
        assert!(fx.knob(3).problem.is_some() && fx.knob(2).problem.is_none());
        let result = results.blocking_recv().unwrap();
        assert!(matches!(fx.accept(result), Some(FxCommand::Global { master: Some(_), .. })));
    }

}
