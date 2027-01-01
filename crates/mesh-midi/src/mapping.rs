//! Control-to-action mapping engine
//!
//! Maps abstract control events to application actions based on device configuration.
//! Works identically for MIDI and HID input.

use crate::config::{ControlBehavior, ControlMapping, DeviceProfile, EncoderMode};
use crate::messages::{BrowserAction, DeckAction, GlobalAction, MidiMessage, MixerAction};
use crate::normalize::{encoder_to_delta, normalize_cc_value, range_for_action, ControlRange};
use crate::shared_state::SharedState;
use crate::types::{ControlAddress, ControlEvent, ControlValue};
use std::collections::HashMap;
use std::sync::Arc;

/// Action registry - defines available mappable actions
///
/// The system knows the expected value range for each action.
pub struct ActionRegistry {
    /// Map of action ID to metadata
    actions: HashMap<String, ActionInfo>,
}

/// Information about a mappable action
#[derive(Debug, Clone)]
pub struct ActionInfo {
    /// Whether this action targets a deck
    pub deck_targetable: bool,
    /// Value range for continuous controls
    pub value_range: ControlRange,
}

impl Default for ActionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ActionRegistry {
    /// Create a new registry with all default actions
    pub fn new() -> Self {
        let mut actions = HashMap::new();

        // Deck actions (deck_targetable = true)
        for action in [
            "deck.play",
            "deck.cue_press",
            "deck.cue_release",
            "deck.hot_cue_press",
            "deck.hot_cue_clear",
            "deck.toggle_loop",
            "deck.loop_halve",
            "deck.loop_double",
            "deck.loop_size",
            "deck.loop_in",
            "deck.loop_out",
            "deck.beat_jump_forward",
            "deck.beat_jump_backward",
            "deck.slicer_trigger",
            "deck.slicer_assign",
            "deck.slicer_mode",
            "deck.hot_cue_mode",
            "deck.slicer_reset",
            "deck.stem_mute",
            "deck.stem_link",
            "deck.stem_solo",
            "deck.stem_select",
            "deck.slip",
            "deck.key_match",
            "deck.load_selected",
            "deck.browse_back",
            "deck.pad_press",
            "deck.pad_release",
        ] {
            actions.insert(
                action.to_string(),
                ActionInfo {
                    deck_targetable: true,
                    value_range: ControlRange::Unit,
                },
            );
        }

        // Mixer actions
        actions.insert("mixer.volume".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("mixer.filter".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Bipolar });
        for action in ["mixer.eq_hi", "mixer.eq_mid", "mixer.eq_lo"] {
            actions.insert(action.to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Eq });
        }
        actions.insert("mixer.cue".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("mixer.crossfader".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });

        // Browser actions
        actions.insert("browser.scroll".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("browser.select".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("browser.back".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });

        // Global actions
        actions.insert("global.bpm".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Custom { min: 60.0, max: 200.0 } });
        actions.insert("global.master_volume".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("global.cue_volume".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("mixer.cue_mix".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("global.fx_length".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("global.settings_toggle".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });

        // FX knob of a deck
        actions.insert("deck.fx_macro".to_string(), ActionInfo { deck_targetable: true, value_range: ControlRange::Unit });

        // Side-specific actions (per physical deck / side)
        actions.insert("side.browse_mode".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        actions.insert("side.loop_size".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });

        // Suggestion slot faders (global, param `slot: 0..=2`)
        actions.insert("global.suggestion_slot".to_string(), ActionInfo { deck_targetable: false, value_range: ControlRange::Unit });
        // Legacy: old mappings send this; treated as suggestion slot 1
        actions.insert("deck.suggestion_energy".to_string(), ActionInfo { deck_targetable: true, value_range: ControlRange::Unit });

        Self { actions }
    }

    /// Get info for an action
    pub fn get(&self, action: &str) -> Option<&ActionInfo> {
        self.actions.get(action)
    }
}

/// Debounce state for actions that shouldn't fire repeatedly
struct DebounceState {
    /// Last time browser.select was triggered
    last_browser_select: Option<std::time::Instant>,
    /// Last time deck.load_selected was triggered per deck
    last_deck_load: [Option<std::time::Instant>; 4],
}

/// Mapping engine - converts control events to app messages
///
/// Accepts protocol-agnostic `ControlEvent`s and maps them to `MidiMessage`s
/// based on the device configuration. Works for both MIDI and HID input.
///
/// Supports multiple mappings per control address for mode-conditional routing:
/// when momentary mode buttons are used, a pad can have both a default action
/// (mode: None) and overlay actions (mode: "hot_cue", "slicer") that activate
/// only while the mode button is held.
pub struct MappingEngine {
    /// Unified address-to-mappings lookup (multiple mappings per address for mode overlays)
    address_mappings: HashMap<ControlAddress, Vec<ControlMapping>>,
    /// Shared state for shift/layer resolution (shared with input callback)
    shared_state: Arc<SharedState>,
    /// Action registry for value ranges
    _action_registry: ActionRegistry,
    /// Debounce state with interior mutability for use from Arc<Self>
    debounce: std::sync::Mutex<DebounceState>,
    /// Continuous-as-button state for edge detection
    /// Used when continuous hardware (knob/fader) is mapped to momentary action (button)
    button_edge_state: std::sync::Mutex<HashMap<ControlAddress, bool>>,
    /// Per-deck overlay mode state (None = performance mode, Some("hot_cue"/"slicer") = overlay active)
    mode_held: std::sync::Mutex<[Option<String>; 4]>,
    /// Per-side browse mode state (held = encoder browses, released = encoder controls loop size)
    browse_held: std::sync::Mutex<[bool; 2]>,
    /// Whether mode buttons use momentary behavior (hold-to-activate overlay)
    momentary_mode_buttons: bool,
}

impl MappingEngine {
    /// Create a new mapping engine from device profile with shared state
    pub fn new(profile: &DeviceProfile, shared_state: Arc<SharedState>) -> Self {
        let mut address_mappings: HashMap<ControlAddress, Vec<ControlMapping>> = HashMap::new();

        for mapping in &profile.mappings {
            address_mappings
                .entry(mapping.control.clone())
                .or_default()
                .push(mapping.clone());
        }

        log::info!(
            "Mapping: Loaded {} control addresses ({} total mappings)",
            address_mappings.len(),
            profile.mappings.len(),
        );

        Self {
            address_mappings,
            shared_state,
            _action_registry: ActionRegistry::new(),
            debounce: std::sync::Mutex::new(DebounceState {
                last_browser_select: None,
                last_deck_load: [None; 4],
            }),
            button_edge_state: std::sync::Mutex::new(HashMap::new()),
            mode_held: std::sync::Mutex::new([None, None, None, None]),
            browse_held: std::sync::Mutex::new([false, false]),
            momentary_mode_buttons: profile.momentary_mode_buttons,
        }
    }

    /// Map a control event to one or more app messages
    ///
    /// Returns multiple messages when a per-side mode button targets multiple decks.
    /// This is the preferred entry point for the drain loop.
    pub fn map_event_multi(&self, event: &ControlEvent) -> Vec<MidiMessage> {
        let mappings = match self.address_mappings.get(&event.address) {
            Some(m) => m,
            None => {
                log::debug!("[Mapping] No mapping for {:?}", event.address);
                return Vec::new();
            }
        };

        // Select the best mapping based on current mode state
        let mapping = match self.select_mapping(mappings) {
            Some(m) => m,
            None => return Vec::new(), // No mode matches — ignore event
        };

        // Determine effective shift: per-deck if mapping has physical_deck, else global
        let shift_held = if let Some(pd) = mapping.physical_deck {
            self.shared_state.is_shift_held_for_deck(pd)
        } else {
            self.shared_state.is_shift_held_global()
        };

        // Check if this is continuous-as-button (continuous hardware mapped to momentary action)
        if matches!(event.value, ControlValue::Absolute(_)) && self.needs_edge_detection(mapping) {
            return self.handle_continuous_as_button(event, mapping, shift_held).into_iter().collect();
        }

        // Determine which action to use (shift or normal)
        let action = if shift_held {
            mapping.shift_action.as_ref().unwrap_or(&mapping.action)
        } else {
            &mapping.action
        };

        // Check for mode button actions that target multiple decks
        if action == "deck.hot_cue_mode" || action == "deck.slicer_mode" {
            if self.momentary_mode_buttons {
                return self.handle_mode_action_multi(action, event, mapping);
            } else {
                return self.handle_mode_action_toggle(action, event, mapping);
            }
        }

        // Browse mode button: toggle + notify app
        if action == "side.browse_mode" {
            return self.handle_browse_mode_action(event, mapping);
        }

        // Side loop size: encoder controls loop length for both decks on one side
        if action == "side.loop_size" {
            return self.handle_side_loop_size(event, mapping);
        }

        // Dispatch to ALL mappings matching the resolved action and mode.
        // This handles the common case where the same control has entries for
        // multiple deck_indices (e.g., one encoder mapped to loop_size for decks 0-3).
        // select_mapping() determined which action/mode to use; now we collect all
        // sibling mappings that share that action+mode and dispatch to each.
        // Global actions have no deck and run once.
        if action.starts_with("global.") {
            return self.action_to_message(action, event, mapping, 0).into_iter().collect();
        }
        let mut result: Vec<MidiMessage> = mappings.iter()
            .filter(|m| {
                let m_action = if shift_held {
                    m.shift_action.as_ref().unwrap_or(&m.action)
                } else {
                    &m.action
                };
                m_action == action && m.mode == mapping.mode
            })
            .flat_map(|m| {
                let target_decks = self.get_deck_list_param(m);
                target_decks.into_iter()
                    .filter_map(|d| self.action_to_message(action, event, m, d))
            })
            .collect();

        // Auto-close browse mode only on track load (dedicated load buttons).
        // browser.select (encoder push) stays in browse mode to allow continued browsing.
        if action == "deck.load_selected" && event.value.is_press() {
            result.extend(self.clear_browse_mode());
        }

        result
    }

    /// Map a control event to an app message (single-message convenience)
    ///
    /// This is the primary entry point for all protocols (MIDI, HID, etc.)
    /// Shift state is read from the shared state based on the mapping's physical_deck.
    pub fn map_event(&self, event: &ControlEvent) -> Option<MidiMessage> {
        let mappings = match self.address_mappings.get(&event.address) {
            Some(m) => m,
            None => {
                log::debug!("[Mapping] No mapping for {:?}", event.address);
                return None;
            }
        };

        // Select the best mapping based on current mode state
        let mapping = match self.select_mapping(mappings) {
            Some(m) => m,
            None => return None, // No mode matches — ignore event
        };

        // Determine effective shift: per-deck if mapping has physical_deck, else global
        let shift_held = if let Some(pd) = mapping.physical_deck {
            self.shared_state.is_shift_held_for_deck(pd)
        } else {
            self.shared_state.is_shift_held_global()
        };

        // Check if this is continuous-as-button (continuous hardware mapped to momentary action)
        // Use edge detection to prevent repeated triggers
        if matches!(event.value, ControlValue::Absolute(_)) && self.needs_edge_detection(mapping) {
            return self.handle_continuous_as_button(event, mapping, shift_held);
        }

        // Determine which action to use (shift or normal)
        let action = if shift_held {
            mapping.shift_action.as_ref().unwrap_or(&mapping.action)
        } else {
            &mapping.action
        };

        // Handle mode buttons (momentary or toggle)
        if action == "deck.hot_cue_mode" || action == "deck.slicer_mode" {
            let msgs = if self.momentary_mode_buttons {
                self.handle_mode_action_multi(action, event, mapping)
            } else {
                self.handle_mode_action_toggle(action, event, mapping)
            };
            return msgs.into_iter().next();
        }

        // Browse mode button: toggle + notify app
        if action == "side.browse_mode" {
            return self.handle_browse_mode_action(event, mapping).into_iter().next();
        }

        // Side loop size: encoder controls loop length for both decks on one side
        if action == "side.loop_size" {
            let msgs = self.handle_side_loop_size(event, mapping);
            return msgs.into_iter().next();
        }

        // Resolve deck index
        let deck = self.resolve_deck(mapping);

        // Convert to MidiMessage based on action
        self.action_to_message(action, event, mapping, deck)
    }

    /// Select the best mapping from a list based on current mode state
    ///
    /// Priority: browse mode (per physical deck) > pad overlay mode (per virtual deck) > unconditional
    /// Returns None if all mappings are mode-conditional and no mode matches.
    fn select_mapping<'a>(&self, mappings: &'a [ControlMapping]) -> Option<&'a ControlMapping> {
        if mappings.len() == 1 {
            let m = &mappings[0];
            // Single mapping: check if its mode matches
            return if self.mode_matches_current(m) { Some(m) } else { None };
        }

        // Check browse mode first: find the browse mapping and check its side
        if let Some(browse_mapping) = mappings.iter().find(|m| m.mode.as_deref() == Some("browse")) {
            let pd = browse_mapping.physical_deck
                .or_else(|| mappings.iter().find_map(|m| m.physical_deck))
                .unwrap_or(0);
            let browse = self.browse_held.lock().unwrap()[pd.min(1)];
            if browse {
                return Some(browse_mapping);
            }
        }

        // Then check pad overlay mode (per virtual deck)
        let deck = mappings.iter().find_map(|m| m.deck_index)
            .unwrap_or_else(|| self.resolve_deck(&mappings[0]));
        let current_mode = self.get_mode_held(deck);

        // Find a mode-conditional mapping that matches current held mode
        if let Some(ref mode) = current_mode {
            if let Some(m) = mappings.iter().find(|m| m.mode.as_ref() == Some(mode)) {
                return Some(m);
            }
        }

        // Fall back to unconditional mapping (mode: None)
        mappings.iter().find(|m| m.mode.is_none())
    }

    /// Check if a mapping's mode condition matches the current engine state
    fn mode_matches_current(&self, mapping: &ControlMapping) -> bool {
        match mapping.mode.as_deref() {
            None => true, // Unconditional always matches
            Some("browse") => {
                let pd = mapping.physical_deck.unwrap_or(0);
                self.browse_held.lock().unwrap()[pd.min(1)]
            }
            Some(mode) => {
                let deck = self.resolve_deck(mapping);
                self.get_mode_held(deck).as_deref() == Some(mode)
            }
        }
    }

    /// Handle a mode button action, potentially targeting multiple decks (per-side mode buttons)
    fn handle_mode_action_multi(
        &self,
        action: &str,
        event: &ControlEvent,
        mapping: &ControlMapping,
    ) -> Vec<MidiMessage> {
        let enabled = event.value.is_press();
        let mode_name = if action == "deck.hot_cue_mode" { "hot_cue" } else { "slicer" };

        // Get target decks from params (per-side mode buttons) or single deck
        let target_decks = self.get_deck_list_param(mapping);

        // Update mode held state
        let mode_val = if enabled { Some(mode_name) } else { None };
        self.set_mode_held_multi(&target_decks, mode_val);

        // Generate messages for each target deck
        target_decks.iter().map(|&deck| {
            let deck_action = if action == "deck.hot_cue_mode" {
                DeckAction::SetHotCueMode { enabled }
            } else {
                DeckAction::SetSlicerMode { enabled }
            };
            MidiMessage::Deck { deck, action: deck_action }
        }).collect()
    }

    /// Handle a non-momentary mode button action (toggle on/off on each press)
    ///
    /// When `momentary_mode_buttons` is false, each press toggles the mode:
    /// - If the mode is already active → deactivate (send enabled: false)
    /// - If a different mode or no mode is active → activate this mode (send enabled: true)
    fn handle_mode_action_toggle(
        &self,
        action: &str,
        event: &ControlEvent,
        mapping: &ControlMapping,
    ) -> Vec<MidiMessage> {
        if !event.value.is_press() {
            return Vec::new(); // Ignore release for toggle buttons
        }

        let mode_name = if action == "deck.hot_cue_mode" { "hot_cue" } else { "slicer" };
        let target_decks = self.get_deck_list_param(mapping);

        // Check current mode state from the first target deck
        let current = self.get_mode_held(target_decks[0]);
        let (new_mode, enabled) = if current.as_deref() == Some(mode_name) {
            (None, false) // Same mode → toggle OFF
        } else {
            (Some(mode_name), true) // Different/none → toggle ON
        };

        self.set_mode_held_multi(&target_decks, new_mode);

        target_decks.iter().map(|&deck| {
            let deck_action = if action == "deck.hot_cue_mode" {
                DeckAction::SetHotCueMode { enabled }
            } else {
                DeckAction::SetSlicerMode { enabled }
            };
            MidiMessage::Deck { deck, action: deck_action }
        }).collect()
    }

    /// Handle browse mode button action (toggle on press, ignore release)
    ///
    /// Browse mode is a toggle: press opens browse, press again closes it.
    /// Auto-closes when a track is loaded (see clear_browse_mode).
    fn handle_browse_mode_action(
        &self,
        event: &ControlEvent,
        mapping: &ControlMapping,
    ) -> Vec<MidiMessage> {
        if !event.value.is_press() {
            return Vec::new(); // Ignore release
        }
        let side = mapping.params.get("side")
            .and_then(|v| v.as_u64())
            .unwrap_or(mapping.physical_deck.unwrap_or(0) as u64) as usize;
        let mut browse = self.browse_held.lock().unwrap();
        let side_idx = side % 2;
        browse[side_idx] = !browse[side_idx]; // Toggle
        let active = browse[side_idx];
        log::debug!("Browse mode toggle: side {} = {}", side, active);
        vec![MidiMessage::Global(GlobalAction::BrowseModeChanged { side: side_idx, active })]
    }

    /// Clear browse mode for all sides (auto-close on track selection)
    /// Returns messages for any sides that were active so the app can update LED state.
    fn clear_browse_mode(&self) -> Vec<MidiMessage> {
        let mut browse = self.browse_held.lock().unwrap();
        let mut messages = Vec::new();
        for side in 0..2 {
            if browse[side] {
                browse[side] = false;
                messages.push(MidiMessage::Global(GlobalAction::BrowseModeChanged { side, active: false }));
            }
        }
        if !messages.is_empty() {
            log::debug!("Browse mode: auto-closed on track selection");
        }
        messages
    }

    /// Handle side loop size encoder (sends LoopSize to both decks on one side)
    fn handle_side_loop_size(
        &self,
        event: &ControlEvent,
        mapping: &ControlMapping,
    ) -> Vec<MidiMessage> {
        let delta = self.extract_encoder_delta(event, mapping);
        if delta == 0 {
            return Vec::new();
        }
        let target_decks = self.get_deck_list_param(mapping);
        target_decks.iter().map(|&d| {
            MidiMessage::Deck { deck: d, action: DeckAction::LoopSize(delta) }
        }).collect()
    }

    /// Get target deck list from mapping params, or resolve single deck
    fn get_deck_list_param(&self, mapping: &ControlMapping) -> Vec<usize> {
        if let Some(decks_val) = mapping.params.get("decks") {
            if let Some(seq) = decks_val.as_sequence() {
                return seq.iter()
                    .filter_map(|v| v.as_u64().map(|n| n as usize))
                    .collect();
            }
        }
        vec![self.resolve_deck(mapping)]
    }

    /// Set mode for multiple decks
    fn set_mode_held_multi(&self, decks: &[usize], mode: Option<&str>) {
        let mut state = self.mode_held.lock().unwrap();
        for &d in decks {
            if d < 4 {
                state[d] = mode.map(|s| s.to_string());
            }
        }
    }

    /// Get current mode held for a deck
    fn get_mode_held(&self, deck: usize) -> Option<String> {
        if deck < 4 {
            self.mode_held.lock().unwrap()[deck].clone()
        } else {
            None
        }
    }

    /// Check if this mapping needs continuous-as-button edge detection
    fn needs_edge_detection(&self, mapping: &ControlMapping) -> bool {
        if mapping.behavior != ControlBehavior::Momentary {
            return false;
        }
        match mapping.hardware_type {
            Some(hw_type) => hw_type.is_continuous(),
            None => false,
        }
    }

    /// Handle continuous event mapped to button action with edge detection
    fn handle_continuous_as_button(
        &self,
        event: &ControlEvent,
        mapping: &ControlMapping,
        shift_held: bool,
    ) -> Option<MidiMessage> {
        let is_pressed = event.value.as_absolute() > 0.5;

        // Get current state
        let was_pressed = {
            let state = self.button_edge_state.lock().unwrap();
            state.get(&event.address).copied().unwrap_or(false)
        };

        // Check for edge transition
        let is_press_edge = if is_pressed && !was_pressed {
            true
        } else if !is_pressed && was_pressed {
            false
        } else {
            return None; // No edge - ignore
        };

        // Update state
        {
            let mut state = self.button_edge_state.lock().unwrap();
            state.insert(event.address.clone(), is_pressed);
        }

        let action = if shift_held {
            mapping.shift_action.as_ref().unwrap_or(&mapping.action)
        } else {
            &mapping.action
        };

        let deck = self.resolve_deck(mapping);

        // Create synthetic button event
        let synthetic = ControlEvent {
            address: event.address.clone(),
            value: ControlValue::Button(is_press_edge),
        };

        log::debug!(
            "[Mapping] Continuous-as-button edge: {:?} -> {}",
            event.address,
            if is_press_edge { "PRESS" } else { "RELEASE" }
        );

        self.action_to_message(action, &synthetic, mapping, deck)
    }

    /// Resolve physical deck to virtual deck
    fn resolve_deck(&self, mapping: &ControlMapping) -> usize {
        if let Some(deck_index) = mapping.deck_index {
            deck_index
        } else if let Some(physical_deck) = mapping.physical_deck {
            self.shared_state.resolve_deck(physical_deck)
        } else {
            0
        }
    }

    /// Convert action string + control event to MidiMessage
    fn action_to_message(
        &self,
        action: &str,
        event: &ControlEvent,
        mapping: &ControlMapping,
        deck: usize,
    ) -> Option<MidiMessage> {
        let get_param = |key: &str| -> Option<usize> {
            mapping
                .params
                .get(key)
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
        };

        match action {
            // Transport
            "deck.play" => {
                if event.value.is_press() { Some(MidiMessage::deck_play(deck)) } else { None }
            }
            "deck.cue_press" => {
                if event.value.is_press() {
                    Some(MidiMessage::deck_cue_press(deck))
                } else {
                    Some(MidiMessage::deck_cue_release(deck))
                }
            }
            // Hot Cues
            "deck.hot_cue_press" | "deck.pad_press" => {
                let slot = get_param("slot").or_else(|| get_param("pad")).unwrap_or(0);
                if event.value.is_press() {
                    Some(MidiMessage::hot_cue_press(deck, slot))
                } else {
                    Some(MidiMessage::hot_cue_release(deck, slot))
                }
            }
            "deck.hot_cue_clear" => {
                let slot = get_param("slot").or_else(|| get_param("pad")).unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::HotCueClear { slot } }) } else { None }
            }

            // Loop
            "deck.toggle_loop" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleLoop }) } else { None }
            }
            "deck.loop_halve" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::LoopHalve }) } else { None }
            }
            "deck.loop_double" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::LoopDouble }) } else { None }
            }
            "deck.loop_size" => {
                // Encoder: use delta from ControlValue or fall back to MIDI interpretation
                let delta = match &event.value {
                    ControlValue::Relative(d) => *d,
                    ControlValue::Absolute(v) => {
                        // MIDI CC as encoder: convert raw value to delta
                        let mode = mapping.encoder_mode.unwrap_or(EncoderMode::Relative);
                        encoder_to_delta((*v * 127.0).round() as u8, mode)
                    }
                    _ => 0,
                };
                if delta != 0 {
                    Some(MidiMessage::Deck { deck, action: DeckAction::LoopSize(delta) })
                } else {
                    None
                }
            }
            "deck.loop_in" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::LoopIn }) } else { None }
            }
            "deck.loop_out" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::LoopOut }) } else { None }
            }

            // Beat Jump
            "deck.beat_jump_forward" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::BeatJumpForward }) } else { None }
            }
            "deck.beat_jump_backward" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::BeatJumpBackward }) } else { None }
            }

            // Slicer
            "deck.slicer_trigger" => {
                let pad = get_param("pad").unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::SlicerTrigger { pad } }) } else { None }
            }
            "deck.slicer_assign" => {
                let pad = get_param("pad").unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::SlicerAssign { pad } }) } else { None }
            }
            "deck.slicer_mode" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::SetSlicerMode { enabled: true } }) } else { None }
            }
            "deck.hot_cue_mode" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::SetHotCueMode { enabled: true } }) } else { None }
            }
            "deck.slicer_reset" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::SlicerReset }) } else { None }
            }

            // Stem control
            "deck.stem_mute" => {
                let stem = get_param("stem").unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleStemMute { stem } }) } else { None }
            }
            "deck.stem_link" => {
                let stem = get_param("stem").unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleStemLink { stem } }) } else { None }
            }
            "deck.stem_solo" => {
                let stem = get_param("stem").unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleStemSolo { stem } }) } else { None }
            }
            "deck.stem_select" => {
                let stem = get_param("stem").unwrap_or(0);
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::SelectStem { stem } }) } else { None }
            }

            // Misc deck
            "deck.slip" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleSlip }) } else { None }
            }
            "deck.key_match" => {
                if event.value.is_press() { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleKeyMatch }) } else { None }
            }
            "deck.load_selected" => {
                if event.value.is_press() {
                    let now = std::time::Instant::now();
                    if deck < 4 {
                        let mut debounce = self.debounce.lock().unwrap();
                        if let Some(last) = debounce.last_deck_load[deck] {
                            if now.duration_since(last) < std::time::Duration::from_millis(300) {
                                log::debug!("Mapping: deck.load_selected debounced for deck {}", deck);
                                return None;
                            }
                        }
                        debounce.last_deck_load[deck] = Some(now);
                    }
                    Some(MidiMessage::Deck { deck, action: DeckAction::LoadSelected })
                } else {
                    None
                }
            }
            "deck.browse_back" => {
                if event.value.is_press() {
                    Some(MidiMessage::Deck { deck, action: DeckAction::BrowseBack })
                } else {
                    None
                }
            }

            // Mixer - continuous controls
            "mixer.volume" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::mixer_volume(deck, v))
            }
            "mixer.filter" => {
                let normalized = self.extract_continuous_value(event, action, mapping, Some(3));
                normalized.map(|v| MidiMessage::mixer_filter(deck, v))
            }
            "mixer.eq_hi" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Mixer { channel: deck, action: MixerAction::SetEqHi(v) })
            }
            "mixer.eq_mid" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Mixer { channel: deck, action: MixerAction::SetEqMid(v) })
            }
            "mixer.eq_lo" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Mixer { channel: deck, action: MixerAction::SetEqLo(v) })
            }
            "mixer.cue" => {
                if event.value.is_press() { Some(MidiMessage::Mixer { channel: deck, action: MixerAction::ToggleCue }) } else { None }
            }
            "mixer.crossfader" => {
                let normalized = self.extract_continuous_value(event, "mixer.crossfader", mapping, None);
                normalized.map(|v| MidiMessage::Mixer { channel: 0, action: MixerAction::SetCrossfader(v) })
            }

            // Browser
            "browser.scroll" => {
                let delta = self.extract_encoder_delta(event, mapping);
                if delta != 0 { Some(MidiMessage::browser_scroll(delta)) } else { None }
            }
            "browser.select" => {
                if event.value.is_press() {
                    let now = std::time::Instant::now();
                    let mut debounce = self.debounce.lock().unwrap();
                    if let Some(last) = debounce.last_browser_select {
                        if now.duration_since(last) < std::time::Duration::from_millis(300) {
                            log::debug!("Mapping: browser.select debounced");
                            return None;
                        }
                    }
                    debounce.last_browser_select = Some(now);
                    // Per-deck encoder: pass resolved deck for context-aware load
                    let load_deck = mapping.physical_deck.map(|_| deck);
                    Some(MidiMessage::Browser(BrowserAction::Select { load_deck }))
                } else {
                    None
                }
            }
            "browser.back" => {
                if event.value.is_press() { Some(MidiMessage::Browser(BrowserAction::Back)) } else { None }
            }

            // FX knob of a deck. Older mappings may have macros 1 to 3, which are gone.
            "deck.fx_macro" if mapping.params.get("macro").and_then(|v| v.as_u64()).unwrap_or(0) == 0 => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Deck {
                    deck,
                    action: DeckAction::SetFx(v),
                })
            }

            // Suggestion slot faders (global)
            "global.suggestion_slot" => {
                let slot = mapping.params.get("slot").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|value| MidiMessage::Global(GlobalAction::SetSuggestionSlot { slot, value }))
            }
            // Legacy action from old mappings: drives suggestion slot 1
            "deck.suggestion_energy" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|value| MidiMessage::Global(GlobalAction::SetSuggestionSlot { slot: 0, value }))
            }

            // Global actions
            "global.master_volume" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Global(GlobalAction::SetMasterVolume(v)))
            }
            "global.cue_volume" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Global(GlobalAction::SetCueVolume(v)))
            }
            "mixer.cue_mix" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Global(GlobalAction::SetCueMix(v)))
            }
            "global.bpm" => {
                let normalized = self.extract_continuous_value(event, action, mapping, None);
                normalized.map(|v| MidiMessage::Global(GlobalAction::SetBpm(v as f64)))
            }

            // Beat length of the FX knob moved last
            "global.fx_length" => {
                let delta = self.extract_encoder_delta(event, mapping);
                if delta != 0 { Some(MidiMessage::Global(GlobalAction::FxLength(delta))) } else { None }
            }
            "global.settings_toggle" => {
                if event.value.is_press() { Some(MidiMessage::Global(GlobalAction::SettingsToggle)) } else { None }
            }

            _ => {
                log::debug!("Mapping: Unknown action '{}'", action);
                None
            }
        }
    }

    /// Extract a normalized continuous value from a control event
    ///
    /// For MIDI (Absolute with 0-127 scale): applies range normalization + deadzone
    /// For HID (Absolute with 0.0-1.0 scale): maps to range directly
    /// For buttons/relative: returns None (not a continuous event)
    fn extract_continuous_value(
        &self,
        event: &ControlEvent,
        action: &str,
        _mapping: &ControlMapping,
        center_deadzone: Option<u8>,
    ) -> Option<f32> {
        match &event.value {
            ControlValue::Absolute(v) => {
                // Convert from 0.0-1.0 to MIDI scale, apply range normalization
                let midi_value = (*v * 127.0).round() as u8;
                let range = range_for_action(action);
                Some(normalize_cc_value(midi_value, range, center_deadzone))
            }
            _ => None,
        }
    }

    /// Extract encoder delta from a control event
    fn extract_encoder_delta(&self, event: &ControlEvent, mapping: &ControlMapping) -> i32 {
        match &event.value {
            ControlValue::Relative(d) => *d,
            ControlValue::Absolute(v) => {
                // MIDI CC as encoder: convert raw value to delta
                let mode = mapping.encoder_mode.unwrap_or(EncoderMode::Relative);
                encoder_to_delta((*v * 127.0).round() as u8, mode)
            }
            _ => 0,
        }
    }

    /// Get current deck for a physical deck
    pub fn resolve_deck_for_physical(&self, physical_deck: usize) -> usize {
        self.shared_state.resolve_deck(physical_deck)
    }

    /// Set browse mode directly for a given side (0 or 1).
    /// Used by the app to force browse mode when settings UI is open via MIDI,
    /// so encoders produce Browser::Scroll instead of LoopSize.
    pub fn set_browse_mode(&self, side: usize, active: bool) {
        let mut browse = self.browse_held.lock().unwrap();
        browse[side.min(1)] = active;
    }

    /// Get current browse mode state for a given side.
    pub fn get_browse_mode(&self, side: usize) -> bool {
        let browse = self.browse_held.lock().unwrap();
        browse[side.min(1)]
    }
}

// ============================================================================
// Standalone action dispatch for learn mode (no MappingEngine needed)
// ============================================================================

/// Simplified action-to-message conversion for learn mode live mapping.
///
/// Unlike the full `MappingEngine::action_to_message`, this:
/// - Has no debounce (immediate response for testing)
/// - Uses simple 0-127 normalization for continuous values
/// - Uses default relative encoder mode for delta extraction
///
/// The `value` parameter is the raw 0-127 value from the captured event.
/// `hardware_type` determines interpretation (button press vs continuous vs encoder delta).
pub fn learn_mode_dispatch(
    action: &str,
    deck: usize,
    value: u8,
    hardware_type: crate::config::HardwareType,
    param_key: Option<&str>,
    param_value: Option<usize>,
) -> Option<MidiMessage> {
    use crate::config::HardwareType;

    let is_press = value > 0;
    let normalized = value as f32 / 127.0;
    let get_param = || param_value.unwrap_or(0);

    // Encoder delta extraction (relative mode: 1-63 positive, 65-127 negative)
    let delta = if hardware_type == HardwareType::Encoder {
        encoder_to_delta(value, EncoderMode::Relative)
    } else {
        0
    };

    match action {
        // Transport (button actions)
        "deck.play" => {
            if is_press { Some(MidiMessage::deck_play(deck)) } else { None }
        }
        "deck.cue_press" => {
            if is_press {
                Some(MidiMessage::deck_cue_press(deck))
            } else {
                Some(MidiMessage::deck_cue_release(deck))
            }
        }
        "deck.toggle_loop" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleLoop }) } else { None }
        }
        "deck.loop_size" => {
            if delta != 0 {
                Some(MidiMessage::Deck { deck, action: DeckAction::LoopSize(delta) })
            } else {
                None
            }
        }
        "deck.loop_in" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::LoopIn }) } else { None }
        }
        "deck.loop_out" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::LoopOut }) } else { None }
        }
        "deck.beat_jump_forward" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::BeatJumpForward }) } else { None }
        }
        "deck.beat_jump_backward" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::BeatJumpBackward }) } else { None }
        }
        "deck.slip" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleSlip }) } else { None }
        }
        "deck.key_match" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleKeyMatch }) } else { None }
        }

        // Hot cues / pads
        "deck.hot_cue_press" | "deck.pad_press" => {
            let slot = get_param();
            if is_press {
                Some(MidiMessage::hot_cue_press(deck, slot))
            } else {
                Some(MidiMessage::hot_cue_release(deck, slot))
            }
        }
        "deck.hot_cue_mode" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::SetHotCueMode { enabled: true } }) } else { None }
        }
        "deck.slicer_mode" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::SetSlicerMode { enabled: true } }) } else { None }
        }
        "deck.slicer_trigger" => {
            let pad = get_param();
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::SlicerTrigger { pad } }) } else { None }
        }
        "deck.slicer_reset" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::SlicerReset }) } else { None }
        }

        // Stems
        "deck.stem_mute" => {
            let stem = get_param();
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleStemMute { stem } }) } else { None }
        }
        "deck.stem_solo" => {
            let stem = get_param();
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleStemSolo { stem } }) } else { None }
        }
        "deck.stem_link" => {
            let stem = get_param();
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::ToggleStemLink { stem } }) } else { None }
        }

        // Deck load
        "deck.load_selected" => {
            if is_press { Some(MidiMessage::Deck { deck, action: DeckAction::LoadSelected }) } else { None }
        }

        // Mixer (continuous)
        "mixer.volume" => Some(MidiMessage::mixer_volume(deck, normalized)),
        "mixer.filter" => {
            // Filter is bipolar: center = 0.5 = no filter
            Some(MidiMessage::mixer_filter(deck, normalized))
        }
        "mixer.eq_hi" => Some(MidiMessage::Mixer { channel: deck, action: MixerAction::SetEqHi(normalized) }),
        "mixer.eq_mid" => Some(MidiMessage::Mixer { channel: deck, action: MixerAction::SetEqMid(normalized) }),
        "mixer.eq_lo" => Some(MidiMessage::Mixer { channel: deck, action: MixerAction::SetEqLo(normalized) }),
        "mixer.cue" => {
            if is_press { Some(MidiMessage::Mixer { channel: deck, action: MixerAction::ToggleCue }) } else { None }
        }
        "mixer.crossfader" => Some(MidiMessage::Mixer { channel: 0, action: MixerAction::SetCrossfader(normalized) }),

        // Browser
        "browser.scroll" => {
            if delta != 0 { Some(MidiMessage::browser_scroll(delta)) } else { None }
        }
        "browser.select" => {
            if is_press { Some(MidiMessage::Browser(BrowserAction::Select { load_deck: None })) } else { None }
        }

        // FX
        "deck.fx_macro" if get_param() == 0 => Some(MidiMessage::Deck { deck, action: DeckAction::SetFx(normalized) }),
        "global.fx_length" => {
            if delta != 0 { Some(MidiMessage::Global(GlobalAction::FxLength(delta))) } else { None }
        }

        // Global
        "global.master_volume" => Some(MidiMessage::Global(GlobalAction::SetMasterVolume(normalized))),
        "global.cue_volume" => Some(MidiMessage::Global(GlobalAction::SetCueVolume(normalized))),
        "mixer.cue_mix" => Some(MidiMessage::Global(GlobalAction::SetCueMix(normalized))),
        "global.bpm" => Some(MidiMessage::Global(GlobalAction::SetBpm(normalized as f64))),
        "global.settings_toggle" => {
            if is_press { Some(MidiMessage::Global(GlobalAction::SettingsToggle)) } else { None }
        }
        "global.suggestion_slot" => {
            Some(MidiMessage::Global(GlobalAction::SetSuggestionSlot { slot: get_param(), value: normalized }))
        }
        // Legacy action from old mappings: drives suggestion slot 1
        "deck.suggestion_energy" => {
            Some(MidiMessage::Global(GlobalAction::SetSuggestionSlot { slot: 0, value: normalized }))
        }

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_action_registry() {
        let registry = ActionRegistry::new();

        let volume = registry.get("mixer.volume").unwrap();
        assert!(!volume.deck_targetable);

        let play = registry.get("deck.play").unwrap();
        assert!(play.deck_targetable);

        let filter = registry.get("mixer.filter").unwrap();
        assert_eq!(filter.value_range, ControlRange::Bipolar);
    }

    #[test]
    fn test_suggestion_slot_dispatch() {
        use crate::config::HardwareType;
        let msg = learn_mode_dispatch("global.suggestion_slot", 0, 127, HardwareType::Fader, Some("slot"), Some(2));
        assert!(matches!(
            msg,
            Some(MidiMessage::Global(GlobalAction::SetSuggestionSlot { slot: 2, value })) if (value - 1.0).abs() < 1e-6
        ));
    }

    #[test]
    fn test_legacy_suggestion_energy_drives_slot_one() {
        use crate::config::HardwareType;
        let msg = learn_mode_dispatch("deck.suggestion_energy", 1, 0, HardwareType::Fader, None, None);
        assert!(matches!(
            msg,
            Some(MidiMessage::Global(GlobalAction::SetSuggestionSlot { slot: 0, value })) if value == 0.0
        ));
        assert!(ActionRegistry::new().get("deck.suggestion_energy").is_some());
    }

    #[test]
    fn test_shipped_config_loads_with_suggestion_slots() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/midi.yaml");
        let config = crate::config::load_midi_config(&path);
        let slots: Vec<u64> = config.devices.iter()
            .flat_map(|d| d.mappings.iter())
            .filter(|m| m.action == "global.suggestion_slot")
            .filter_map(|m| m.params.get("slot").and_then(|v| v.as_u64()))
            .collect();
        assert_eq!(slots, vec![0, 1]);

        // Every encoder changes the beat length of the effects with shift
        let encoders: Vec<_> = config.devices.iter()
            .flat_map(|d| d.mappings.iter())
            .filter(|m| m.action == "browser.scroll" || m.action == "deck.loop_size")
            .collect();
        assert!(!encoders.is_empty());
        assert!(encoders.iter().all(|m| m.shift_action.as_deref() == Some("global.fx_length")));
    }
}
