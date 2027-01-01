//! Which chains belong to which knob, and how knobs behave.
//! Stored as `settings.yaml` in the FX library and exported with it.

use serde::{Deserialize, Serialize};

use crate::types::NUM_DECKS;

/// Knobs, and chains in global mode
pub const KNOBS: usize = 4;

/// Position in which a knob does nothing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Neutral {
    /// For knobs that snap in the middle: two halves with different effects
    #[default]
    Middle,
    /// Fully left: one direction over the whole way
    Zero,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Four chains for the sum of all decks, one per knob
    #[default]
    Global,
    /// One chain per deck, each knob belongs to its deck
    Deck,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Global => "Global",
            Mode::Deck => "Per deck",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    /// Neutral point of knobs that have none of their own
    pub neutral: Neutral,
    /// Neutral point per knob, None uses `neutral`
    pub knobs: [Option<Neutral>; KNOBS],
    /// File names (without .yaml) of the chains in global mode
    pub global: [Option<String>; KNOBS],
    /// Chains in deck mode
    pub decks: [Option<String>; NUM_DECKS],
}

impl Default for Settings {
    fn default() -> Self {
        let chains = ["reverb-wash", "drum-suspend", "neuro-phaser", "build-up"].map(|c| Some(c.to_string()));
        Self { mode: Mode::default(), neutral: Neutral::Middle, knobs: [None; KNOBS], global: chains.clone(), decks: chains }
    }
}

impl Settings {
    pub fn neutral(&self, knob: usize) -> Neutral {
        self.knobs.get(knob).copied().flatten().unwrap_or(self.neutral)
    }

    /// Chains of the current mode
    pub fn chains(&self, mode: Mode) -> &[Option<String>; KNOBS] {
        match mode {
            Mode::Global => &self.global,
            Mode::Deck => &self.decks,
        }
    }

    pub fn chains_mut(&mut self, mode: Mode) -> &mut [Option<String>; KNOBS] {
        match mode {
            Mode::Global => &mut self.global,
            Mode::Deck => &mut self.decks,
        }
    }
}
