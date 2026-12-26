//! Suggestion algorithm configuration enums.
//!
//! These types control the scoring parameters of the smart suggestion engine.
//! They are serialized to YAML as part of the player's DisplayConfig.

use serde::{Deserialize, Serialize};

/// Key scoring model for harmonic compatibility
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyScoringModel {
    /// Camelot wheel distance with hand-tuned transition scores (legacy categorical
    /// tiers — kept for users who prefer DJ-curated values; produces plateau ties).
    Camelot,
    /// Krumhansl-Kessler probe-tone profile correlations + continuous interval-based
    /// energy direction. Smooth gradient, every key pair lands at a unique score.
    #[default]
    Krumhansl,
}

impl KeyScoringModel {
    pub const ALL: [KeyScoringModel; 2] = [
        KeyScoringModel::Camelot,
        KeyScoringModel::Krumhansl,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            KeyScoringModel::Camelot => "Camelot",
            KeyScoringModel::Krumhansl => "Krumhansl",
        }
    }
}

/// How far the Energy and Style slots reach from the middle of the fader to
/// either end, in library rank (0.30 = 30% of the library).
///
/// - Tight: 0.10
/// - Medium: 0.20
/// - Open: 0.30
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionTransitionReach {
    /// Stay close
    #[default]
    Tight,
    /// Moderate reach
    Medium,
    /// Wide reach
    Open,
}

impl SuggestionTransitionReach {
    pub const ALL: [SuggestionTransitionReach; 3] = [
        SuggestionTransitionReach::Tight,
        SuggestionTransitionReach::Medium,
        SuggestionTransitionReach::Open,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            SuggestionTransitionReach::Tight  => "Tight",
            SuggestionTransitionReach::Medium => "Medium",
            SuggestionTransitionReach::Open   => "Open",
        }
    }

    /// Distance from the fader middle to either end, in library rank.
    /// Shared by the Energy and Style slots.
    pub fn reach(self) -> f32 {
        match self {
            SuggestionTransitionReach::Tight  => 0.10,
            SuggestionTransitionReach::Medium => 0.20,
            SuggestionTransitionReach::Open   => 0.30,
        }
    }
}

/// Harmonic filter strictness for smart suggestions.
///
/// Controls which key relationships are allowed to appear at all.
/// Strict mode mirrors the original behaviour; Relaxed and Off progressively
/// open up atonal/experimental transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionKeyFilter {
    /// Only compatible keys (same, adjacent, diagonal, mood shifts).
    /// Blocks semitone, far-step, and tritone moves. (default)
    #[default]
    Strict,
    /// Also allows semitone and cross-key moves for atonal/mashup mixing.
    Relaxed,
    /// No harmonic filter — all keys scored, nothing blocked outright.
    Off,
}

impl SuggestionKeyFilter {
    pub const ALL: [SuggestionKeyFilter; 3] = [
        SuggestionKeyFilter::Strict,
        SuggestionKeyFilter::Relaxed,
        SuggestionKeyFilter::Off,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            SuggestionKeyFilter::Strict  => "Strict",
            SuggestionKeyFilter::Relaxed => "Relaxed",
            SuggestionKeyFilter::Off     => "Off",
        }
    }

    /// Minimum `base_score(TransitionType)` a candidate needs against a deck
    /// to enter scoring.
    pub fn harmonic_floor(self) -> f32 {
        match self {
            SuggestionKeyFilter::Strict  => 0.45,
            SuggestionKeyFilter::Relaxed => 0.20,
            SuggestionKeyFilter::Off     => 0.00,
        }
    }
}

/// What a suggestion slot scores. Hardware controls map to slots, and each
/// slot is assigned one dimension in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionDimension {
    /// Slot unused: nothing is scored for it.
    #[default]
    Off,
    /// Key direction (falls / same key / rises).
    Key,
    /// Stored intensity score (calmer / same / harder).
    Energy,
    /// Audio similarity (most similar / somewhat different / most different).
    Style,
}

/// Number of suggestion slots.
pub const SUGGESTION_SLOT_COUNT: usize = 3;

/// Default slot assignment: Key, Energy, Off.
pub const DEFAULT_SUGGESTION_SLOTS: [SuggestionDimension; SUGGESTION_SLOT_COUNT] = [
    SuggestionDimension::Key,
    SuggestionDimension::Energy,
    SuggestionDimension::Off,
];

impl SuggestionDimension {
    pub const ALL: [SuggestionDimension; 4] = [
        SuggestionDimension::Off,
        SuggestionDimension::Key,
        SuggestionDimension::Energy,
        SuggestionDimension::Style,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            SuggestionDimension::Off    => "Off",
            SuggestionDimension::Key    => "Key",
            SuggestionDimension::Energy => "Energy",
            SuggestionDimension::Style  => "Style",
        }
    }

    /// Short label for a fader position (0.0..=1.0), e.g. "NRG HOLD".
    /// Returns `None` for `Off`.
    pub fn position_label(&self, value: f32) -> Option<&'static str> {
        let zone = if value < 0.35 { 0 } else if value <= 0.65 { 1 } else { 2 };
        let labels = match self {
            SuggestionDimension::Off    => return None,
            SuggestionDimension::Key    => ["KEY FALL", "KEY HOLD", "KEY RISE"],
            SuggestionDimension::Energy => ["NRG CALM", "NRG HOLD", "NRG HARD"],
            SuggestionDimension::Style  => ["STYLE NEAR", "STYLE MID", "STYLE FAR"],
        };
        Some(labels[zone])
    }
}

/// Remove duplicate dimensions: the first slot keeps it, later slots become Off.
pub fn normalize_slots(
    slots: [SuggestionDimension; SUGGESTION_SLOT_COUNT],
) -> [SuggestionDimension; SUGGESTION_SLOT_COUNT] {
    let mut out = slots;
    for i in 0..SUGGESTION_SLOT_COUNT {
        if out[i] == SuggestionDimension::Off { continue; }
        for j in (i + 1)..SUGGESTION_SLOT_COUNT {
            if out[j] == out[i] { out[j] = SuggestionDimension::Off; }
        }
    }
    out
}

/// Assign `dim` to `slot`. If another slot already has `dim`, the two slots swap.
pub fn assign_slot(
    slots: [SuggestionDimension; SUGGESTION_SLOT_COUNT],
    slot: usize,
    dim: SuggestionDimension,
) -> [SuggestionDimension; SUGGESTION_SLOT_COUNT] {
    let mut out = slots;
    if slot >= SUGGESTION_SLOT_COUNT { return out; }
    if dim != SuggestionDimension::Off {
        if let Some(other) = (0..SUGGESTION_SLOT_COUNT).find(|&j| j != slot && out[j] == dim) {
            out[other] = out[slot];
        }
    }
    out[slot] = dim;
    out
}

/// Fader value (0.0..=1.0) of the slot assigned to `dim`, if any.
pub fn slot_value_for(
    slots: &[SuggestionDimension; SUGGESTION_SLOT_COUNT],
    values: &[f32; SUGGESTION_SLOT_COUNT],
    dim: SuggestionDimension,
) -> Option<f32> {
    slots.iter().position(|&d| d == dim).map(|i| values[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use SuggestionDimension::*;

    #[test]
    fn assign_swaps_when_dimension_is_in_another_slot() {
        let slots = [Key, Energy, Off];
        assert_eq!(assign_slot(slots, 0, Energy), [Energy, Key, Off]);
        assert_eq!(assign_slot(slots, 2, Key), [Off, Energy, Key]);
        assert_eq!(assign_slot(slots, 2, Style), [Key, Energy, Style]);
        assert_eq!(assign_slot(slots, 1, Off), [Key, Off, Off]);
    }

    #[test]
    fn normalize_keeps_first_duplicate() {
        assert_eq!(normalize_slots([Key, Key, Energy]), [Key, Off, Energy]);
        assert_eq!(normalize_slots([Style, Energy, Style]), [Style, Energy, Off]);
        assert_eq!(normalize_slots([Off, Off, Off]), [Off, Off, Off]);
    }

    #[test]
    fn position_labels() {
        assert_eq!(Key.position_label(0.1), Some("KEY FALL"));
        assert_eq!(Energy.position_label(0.5), Some("NRG HOLD"));
        assert_eq!(Style.position_label(0.9), Some("STYLE FAR"));
        assert_eq!(Off.position_label(0.5), None);
    }
}
