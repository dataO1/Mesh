//! What the editor knows and does, without drawing

use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use iced::widget::canvas;
use mesh_core::fx::assets::{Assets, Loaded};
use mesh_core::fx::chain::{kind_of, MAX_EFFECTS};
use mesh_core::fx::live::{self, LiveView};
use mesh_core::fx::loader::{Loader, Place};
use mesh_core::fx::param::{read_beats, show_beats, step_beats, Kind, Setting, Spec, Time, Value, BEAT_LENGTHS};
use mesh_core::fx::picture::{Picture, PictureIn, METERS};
use mesh_core::fx::follower::FollowerPoint;
use mesh_core::fx::rack::{follow, knob_amount, swing, swing_depth, Route, MAX_BANDS};
use mesh_core::fx::spectrum::Spectrum;
use mesh_core::fx::{Chain, Edit, EffectDef, EffectKind, FollowerDef, FxCommand, FxReady, FxResults, Library, Mapping, Mode, Neutral, Part, Settings, Slot, Source, StemName, Tails, KNOBS};

use super::follower::HISTORY;

/// The chain plays on the preview deck
const DECK: usize = crate::audio::PREVIEW_DECK;
/// Points of the spectrum
const POINTS: usize = 160;
/// Lengths for times that follow the chain, as multiples of its beat length
const MULTIPLES: [f32; 19] = [0.0625, 0.083, 0.125, 0.167, 0.25, 0.333, 0.375, 0.5, 0.667, 0.75, 1.0, 1.333, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 16.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Chain,
    Setup,
}

/// What turning a parameter changes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// The value of the effect
    Base,
    /// The value at the end of the left or right half
    Left,
    Right,
    /// Where the envelope follower takes the value in loud moments
    Audio,
}

impl Layer {
    pub fn source(self) -> Option<Source> {
        match self {
            Layer::Base => None,
            Layer::Left => Some(Source::Left),
            Layer::Right => Some(Source::Right),
            Layer::Audio => Some(Source::Audio),
        }
    }
}

/// A row of effects
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lane {
    pub part: usize,
    pub place: LanePlace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanePlace {
    /// Before the split, or all effects without one
    Before,
    Band(usize),
    After,
}

/// A chain in the list
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub file: String,
    pub title: String,
    pub problem: Option<String>,
}

/// Value of a mapping that is set with its own dial
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    From,
    To,
}

/// Steps that would lose changes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leave {
    Open(String),
    New,
    Close,
}

#[derive(Debug, Clone)]
pub enum FxEditorMessage {
    Page(Page),
    Leave(Leave),
    /// Answers to the question about unsaved changes
    LeaveSaved,
    LeaveUnsaved,
    Stay,
    Duplicate,
    Save,
    Revert,
    AskDelete,
    Delete,
    Name(String),
    About(String),
    Beats(i32),
    Tails(Tails),
    /// The chain's knob, 0 to 1
    Turn(f32),
    Layer(Layer),
    AddPart,
    RemovePart(usize),
    Stem(usize, StemName),
    AddSplit(usize),
    RemoveSplit(usize, usize),
    MoveSplit(usize, usize, f32),
    Pick(Option<Lane>),
    Add(String),
    Focus(usize, Option<usize>),
    Move(usize, i32),
    Remove(usize),
    Switch(usize),
    /// Effect, parameter (None is dry/wet), position on its scale
    Set(usize, Option<usize>, f32),
    Choose(usize, usize, String),
    Reset(usize, Option<usize>),
    /// Next kind of time: chain, beats, milliseconds
    TimeKind(usize, usize),
    /// Exact value as text
    Type(String),
    Enter,
    MapValue(usize, End, f32),
    MapOwnStart(usize),
    MapCurve(usize, f32),
    MapRange(usize, usize, f32),
    MapRemove(usize),
    /// Settings of the envelope follower: stem on or off, positions of dials
    FollowerStem(StemName),
    FollowerLow(f32),
    FollowerHigh(f32),
    FollowerSpeed(f32),
    // Setup page
    Mode(Mode),
    Assign(Mode, usize, Option<String>),
    NeutralAll(Neutral),
    NeutralOne(usize, Option<Neutral>),
}

/// What is shown of an effect besides its definition
pub struct Shown {
    pub loaded: Loaded,
    pub meters: [f32; METERS],
    /// Values that sound now
    pub values: Vec<f32>,
    pub mix: f32,
    /// Lowest and highest position that the envelope follower reaches now,
    /// per parameter and last for dry/wet
    swings: Vec<Option<(f32, f32)>>,
    pub picture: Option<Picture>,
    pub cache: canvas::Cache,
}

pub struct FxEditor {
    pub is_open: bool,
    pub page: Page,
    pub files: Vec<Entry>,
    /// File of the chain. None: not saved yet.
    pub file: Option<String>,
    pub chain: Chain,
    saved: Chain,
    pub settings: Settings,
    pub layer: Layer,
    pub knob: f32,
    pub focus: Option<(usize, Option<usize>)>,
    pub typed: String,
    pub picking: Option<Lane>,
    /// External effects of this build: key and name
    pub external: Vec<(String, String)>,
    pub leaving: Option<Leave>,
    pub deleting: bool,
    pub status: String,
    pub shown: Vec<Shown>,
    pub spectrum: Spectrum,
    /// What the envelope follower did in the last seconds
    pub trace: VecDeque<FollowerPoint>,
    pub bpm: f32,
    library: Library,
    loader: Loader,
    /// Changes while a new rack is built, which does not know them
    missed: Option<Vec<Edit>>,
    live: Option<LiveView>,
    passes: u32,
    assets: Assets,
    last_tick: Instant,
    commands: Vec<FxCommand>,
}

impl FxEditor {
    pub fn new(collection: &Path) -> (Self, FxResults) {
        let library = Library::open(collection);
        let (loader, results) = Loader::spawn();
        let chain = Chain::empty("New Chain");
        let editor = Self {
            is_open: false,
            page: Page::Chain,
            files: Vec::new(),
            file: None,
            saved: chain.clone(),
            chain,
            settings: library.settings(),
            layer: Layer::Base,
            knob: 0.5,
            focus: None,
            typed: String::new(),
            picking: None,
            external: Vec::new(),
            leaving: None,
            deleting: false,
            status: String::new(),
            shown: Vec::new(),
            spectrum: Spectrum::new(POINTS),
            trace: VecDeque::new(),
            bpm: 174.0,
            assets: Assets::new(library.root()),
            library,
            loader,
            missed: None,
            live: None,
            passes: 0,
            last_tick: Instant::now(),
            commands: Vec::new(),
        };
        (editor, results)
    }

    pub fn open(&mut self) -> Vec<FxCommand> {
        self.is_open = true;
        self.settings = self.library.settings();
        self.external = mesh_core::fx::external::installed();
        // Files may have changed
        self.assets = Assets::new(self.library.root());
        self.list();
        self.commands = vec![FxCommand::Mode(Mode::Deck)];
        let file = self.file.clone().filter(|f| self.files.iter().any(|e| e.file == *f && e.problem.is_none()));
        match file.or_else(|| self.files.iter().find(|e| e.problem.is_none()).map(|e| e.file.clone())) {
            Some(file) => self.load(&file),
            None => self.start(Chain::empty("New Chain"), None),
        }
        std::mem::take(&mut self.commands)
    }

    fn close(&mut self) {
        self.is_open = false;
        self.live = None;
        self.missed = None;
        self.loader.load(Place::Deck(DECK), self.library.root().to_path_buf(), Vec::new(), None);
    }

    pub fn is_changed(&self) -> bool {
        self.chain_differs() || self.file.is_none()
    }

    pub fn chain_differs(&self) -> bool {
        self.chain != self.saved
    }

    pub fn neutral(&self) -> Neutral {
        self.settings.neutral
    }

    /// Position of the knob from neutral, -1 to 1
    pub fn amount(&self) -> f32 {
        knob_amount(self.knob, self.neutral())
    }

    pub fn asset_names(&self, folder: &str, builtin: &[&str]) -> Vec<String> {
        Assets::names(self.library.root(), folder, builtin)
    }

    fn list(&mut self) {
        self.files = self
            .library
            .files()
            .into_iter()
            .map(|file| match self.library.load(&file) {
                Ok(chain) => Entry { file, title: chain.name, problem: None },
                Err(e) => Entry { title: file.clone(), file, problem: Some(e.to_string()) },
            })
            .collect();
    }

    fn load(&mut self, file: &str) {
        match self.library.load(file) {
            Ok(chain) => {
                self.status.clear();
                self.start(chain, Some(file.to_string()));
            }
            Err(e) => self.status = format!("{file}: {e}"),
        }
    }

    fn start(&mut self, chain: Chain, file: Option<String>) {
        self.trace.clear();
        self.saved = chain.clone();
        self.chain = chain;
        self.file = file;
        self.focus = None;
        self.picking = None;
        self.layer = Layer::Base;
        self.knob = if self.neutral() == Neutral::Middle { 0.5 } else { 0.0 };
        self.commands.push(FxCommand::Knob { knob: DECK, value: self.knob });
        self.rebuild();
    }

    /// A rack is ready
    pub fn accept(&mut self, ready: FxReady) -> Vec<FxCommand> {
        match ready.take().and_then(|r| self.loader.accept(r)) {
            Some(Ok(command)) => {
                let missed = self.missed.take().unwrap_or_default();
                [command, FxCommand::Arm { deck: DECK }].into_iter().chain(missed.into_iter().map(|edit| FxCommand::Edit { knob: DECK, edit })).collect()
            }
            Some(Err(e)) => {
                self.status = e;
                Vec::new()
            }
            None => Vec::new(),
        }
    }

    /// Build the chain anew, after changes that need it
    fn rebuild(&mut self) {
        let meters = [0.0; METERS];
        let mut shown = Vec::new();
        for def in self.chain.effects() {
            let loaded = kind_of(&def.kind).and_then(|kind| self.assets.load(kind, |key| def.asset(key))).unwrap_or_else(|e| {
                self.status = e;
                Loaded::default()
            });
            shown.push(Shown { loaded, meters, values: Vec::new(), mix: 0.0, swings: Vec::new(), picture: None, cache: canvas::Cache::new() });
        }
        self.shown = shown;
        if let Err(e) = self.chain.check() {
            self.status = e.text;
            return;
        }
        let (sender, view) = live::channel(self.shown.len());
        view.select(self.focus.map_or(0, |f| f.0));
        self.live = Some(view);
        self.missed = Some(Vec::new());
        let slot = Slot { knob: DECK, chain: self.chain.clone(), neutral: self.neutral(), beats: None };
        self.loader.load(Place::Deck(DECK), self.library.root().to_path_buf(), vec![slot], Some(sender));
    }

    /// A change the running rack can follow
    fn edit(&mut self, edit: Edit) {
        if let Some(missed) = &mut self.missed {
            missed.push(edit);
        }
        self.commands.push(FxCommand::Edit { knob: DECK, edit });
    }

    /// Update meters and pictures, about 30 times per second
    pub fn tick(&mut self, bpm: f64) {
        let passed = self.last_tick.elapsed().as_secs_f32();
        if !self.is_open || passed < 0.03 {
            return;
        }
        self.last_tick = Instant::now();
        self.bpm = if bpm > 0.0 { bpm as f32 } else { 174.0 };
        if let Some(live) = &mut self.live {
            let passes = live.passes();
            let runs = passes != self.passes;
            self.passes = passes;
            for (i, s) in self.shown.iter_mut().enumerate() {
                s.meters = if runs { live.meters(i) } else { [0.0; METERS] };
            }
            let audio = live.audio();
            self.spectrum.push(&audio, passed);
            self.trace.extend(live.follower());
            let old = self.trace.len().saturating_sub(HISTORY);
            self.trace.drain(..old);
        }
        self.draw();
    }

    fn draw(&mut self) {
        let amount = self.amount();
        let list = |source| -> Vec<Route> { self.chain.moves(source).iter().filter_map(|m| Route::new(&self.chain, m).ok()).collect() };
        let (routes, audio) = (list(Source::half(amount > 0.0)), list(Source::Audio));
        let out = self.trace.back().map_or(0.0, |p| p.out);
        // At neutral the rings show the whole way
        let depth = if amount == 0.0 { 1.0 } else { swing_depth(amount) };
        let (beats, bpm) = (self.chain.beats, self.bpm);
        for (i, (def, shown)) in self.chain.effects().zip(&mut self.shown).enumerate() {
            let Ok(kind) = kind_of(&def.kind) else { continue };
            let Ok(settings) = def.settings(kind) else { continue };
            shown.values.clear();
            shown.swings.clear();
            for (p, (spec, setting)) in kind.params.iter().zip(settings).enumerate() {
                let scale = |s| spec.to_unit(real(s, beats, bpm));
                let own = scale(setting);
                let mut unit = if amount == 0.0 { own } else { follow(routes.iter().filter(|r| r.moves(i, Some(p))), own, amount.abs(), scale) };
                let music = || audio.iter().filter(|r| r.moves(i, Some(p)));
                let at = |out| swing(music(), own, unit, out, depth, true, scale);
                let way = music().next().map(|_| (at(0.0), at(1.0)));
                shown.swings.push(way);
                if way.is_some() && amount != 0.0 {
                    unit = at(out);
                }
                shown.values.push(if unit == own { real(setting, beats, bpm) } else { spec.from_unit(unit) });
            }
            shown.mix = def.mix(kind);
            if amount != 0.0 {
                shown.mix = follow(routes.iter().filter(|r| r.moves(i, None)), shown.mix, amount.abs(), |s| real(s, beats, bpm));
            }
            let music = || audio.iter().filter(|r| r.moves(i, None));
            let at = |out| swing(music(), def.mix(kind), shown.mix, out, depth, false, |s| real(s, beats, bpm));
            let way = music().next().map(|_| (at(0.0), at(1.0)));
            if way.is_some() && amount != 0.0 {
                shown.mix = at(out);
            }
            shown.swings.push(way);
            let asset = kind.params.iter().find(|s| matches!(s.kind, Kind::Asset { .. })).and_then(|s| def.asset(s.key)).unwrap_or("");
            let picture = (kind.picture)(&PictureIn {
                p: &shown.values,
                m: &shown.meters,
                bpm,
                asset,
                table: shown.loaded.table.as_deref(),
                impulse: shown.loaded.impulse.as_deref(),
            });
            shown.picture = Some(picture);
            shown.cache.clear();
        }
    }

    pub fn update(&mut self, message: FxEditorMessage) -> Vec<FxCommand> {
        use FxEditorMessage::*;
        if !matches!(message, Delete) {
            self.deleting = false;
        }
        match message {
            Page(page) => self.page = page,
            Leave(step) => {
                if self.chain != self.saved {
                    self.leaving = Some(step);
                } else {
                    self.leave(step);
                }
            }
            LeaveSaved => {
                self.save();
                if self.chain == self.saved {
                    if let Some(step) = self.leaving.take() {
                        self.leave(step);
                    }
                }
            }
            LeaveUnsaved => {
                if let Some(step) = self.leaving.take() {
                    self.leave(step);
                }
            }
            Stay => self.leaving = None,
            Duplicate => {
                self.chain.name += " copy";
                self.file = None;
                self.status = "This is a copy now. Save it to keep it.".into();
            }
            Save => self.save(),
            Revert => {
                let (chain, file) = (self.saved.clone(), self.file.clone());
                self.start(chain, file);
            }
            AskDelete => self.deleting = true,
            Delete => self.delete(),
            Name(name) => self.chain.name = name,
            About(about) => self.chain.about = about,
            Beats(steps) => {
                self.chain.beats = step_beats(self.chain.beats, steps);
                self.edit(Edit::Beats(self.chain.beats));
            }
            Tails(tails) => {
                self.chain.tails = tails;
                self.edit(Edit::Tails(tails));
            }
            Turn(value) => self.turn(value),
            Layer(layer) => {
                self.layer = layer;
                self.show_typed();
                // To hear where the knob leads
                match layer {
                    self::Layer::Base => {}
                    self::Layer::Left => self.turn(0.0),
                    self::Layer::Right => self.turn(1.0),
                    self::Layer::Audio if self.amount() == 0.0 => self.turn(1.0),
                    self::Layer::Audio => {}
                }
            }
            AddPart => {
                self.chain.parts.push(Part::default());
                self.rebuild();
            }
            RemovePart(part) => {
                if part < self.chain.parts.len() {
                    self.chain.parts.remove(part);
                    self.focus = None;
                    self.tidy();
                }
            }
            Stem(part, stem) => {
                let Some(p) = self.chain.parts.get_mut(part) else { return Vec::new() };
                if !p.has(stem as usize) {
                    p.stems.push(stem);
                    p.stems.sort_by_key(|s| *s as usize);
                } else if p.stems.len() > 1 {
                    p.stems.retain(|s| *s != stem);
                }
                self.rebuild();
            }
            AddSplit(part) => self.add_split(part),
            RemoveSplit(part, index) => self.remove_split(part, index),
            MoveSplit(part, index, unit) => self.move_split(part, index, unit),
            Pick(lane) => self.picking = lane,
            Add(key) => self.add(&key),
            Focus(effect, param) => self.set_focus(effect, param),
            Move(effect, by) => self.shift(effect, by),
            Remove(effect) => {
                if let Some((lane, at)) = self.locate(effect) {
                    self.lane_mut(lane).remove(at);
                    self.focus = None;
                    self.tidy();
                }
            }
            Switch(effect) => {
                let Some(def) = self.chain.effects_mut().nth(effect) else { return Vec::new() };
                def.on = !def.on;
                let on = def.on;
                self.edit(Edit::On { effect, on });
            }
            Set(effect, param, unit) => {
                self.set_focus(effect, param);
                let value = self.value_at(effect, param, unit);
                self.put(effect, param, value);
            }
            Choose(effect, param, choice) => {
                self.set_focus(effect, Some(param));
                self.put_base(effect, Some(param), Value::Text(choice));
            }
            Reset(effect, param) => {
                self.set_focus(effect, param);
                match self.layer.source() {
                    Some(source) => {
                        let set = self.target_name(effect, param);
                        self.chain.moves_mut(source).retain(|m| m.set != set);
                        self.rebuild();
                    }
                    None => {
                        if let Some(value) = self.default_of(effect, param) {
                            self.put(effect, param, value);
                        }
                    }
                }
                self.show_typed();
            }
            TimeKind(effect, param) => self.next_time_kind(effect, param),
            Type(text) => self.typed = text,
            Enter => self.enter(),
            MapValue(index, end, unit) => {
                let Some((effect, param)) = self.mapped(index) else { return Vec::new() };
                let value = self.value_at(effect, param, unit);
                self.map(index, |m| match end {
                    End::From => m.from = Some(value),
                    End::To => m.to = value,
                });
            }
            MapOwnStart(index) => {
                let own = self.mapped(index).and_then(|(effect, param)| self.own(effect, param));
                self.map(index, |m| m.from = if m.from.is_some() { None } else { own });
            }
            MapCurve(index, curve) => self.map(index, |m| m.curve = (curve * 20.0).round() / 20.0),
            MapRange(index, end, at) => self.map(index, |m| {
                let at = (at * 20.0).round() / 20.0;
                m.range[end] = if end == 0 { at.min(m.range[1] - 0.05).max(0.0) } else { at.max(m.range[0] + 0.05).min(1.0) };
            }),
            MapRemove(index) => {
                if let Some(source) = self.layer.source() {
                    let side = self.chain.moves_mut(source);
                    if index < side.len() {
                        side.remove(index);
                        self.rebuild();
                    }
                }
            }
            FollowerStem(stem) => {
                let parts = &self.chain.parts;
                let all: Vec<StemName> = StemName::ALL.into_iter().filter(|s| parts.iter().any(|p| p.has(*s as usize))).collect();
                let mut stems = if self.chain.follower.stems.is_empty() { all.clone() } else { self.chain.follower.stems.clone() };
                if !stems.contains(&stem) {
                    stems.push(stem);
                    stems.sort_by_key(|s| *s as usize);
                } else if stems.len() > 1 {
                    stems.retain(|s| *s != stem);
                }
                self.chain.follower.stems = if stems == all { Vec::new() } else { stems };
                self.rebuild();
            }
            FollowerLow(unit) => self.set_follower(|f| f.low_cut = cut_hz(unit).clamp(20.0, (0.5 * f.high_cut).min(5_000.0)).round()),
            FollowerHigh(unit) => self.set_follower(|f| f.high_cut = cut_hz(unit).clamp((2.0 * f.low_cut).max(100.0), 20_000.0).round()),
            FollowerSpeed(unit) => self.set_follower(|f| f.speed = (4f32.powf(2.0 * unit - 1.0) * 20.0).round() / 20.0),
            Mode(mode) => self.set_up(|s| s.mode = mode),
            Assign(mode, knob, file) => self.set_up(|s| s.chains_mut(mode)[knob.min(KNOBS - 1)] = file),
            NeutralAll(neutral) => {
                self.set_up(|s| s.neutral = neutral);
                self.edit(Edit::Neutral(neutral));
                self.layer = self::Layer::Base;
                self.turn(if neutral == Neutral::Middle { 0.5 } else { 0.0 });
            }
            NeutralOne(knob, neutral) => self.set_up(|s| s.knobs[knob.min(KNOBS - 1)] = neutral),
        }
        std::mem::take(&mut self.commands)
    }

    fn leave(&mut self, step: Leave) {
        match step {
            Leave::Open(file) => self.load(&file),
            Leave::New => {
                self.status.clear();
                self.start(Chain::empty("New Chain"), None);
            }
            Leave::Close => {
                // Changes that were not wanted are gone
                self.chain = self.saved.clone();
                self.close();
            }
        }
    }

    fn save(&mut self) {
        if let Err(e) = self.chain.check() {
            self.status = format!("Not saved: {}", e.text);
            return;
        }
        let file = self.file.clone().unwrap_or_else(|| self.library.free_name(&self.chain.name));
        match self.library.save(&file, &self.chain) {
            Ok(()) => {
                self.status = format!("Saved as {file}.yaml");
                self.saved = self.chain.clone();
                self.file = Some(file);
                self.list();
            }
            Err(e) => self.status = format!("Not saved: {e}"),
        }
    }

    fn delete(&mut self) {
        self.deleting = false;
        if let Some(file) = self.file.take() {
            if let Err(e) = self.library.delete(&file) {
                self.status = format!("Not deleted: {e}");
                self.file = Some(file);
                return;
            }
            self.set_up(|s| {
                for place in s.global.iter_mut().chain(&mut s.decks) {
                    if place.as_ref() == Some(&file) {
                        *place = None;
                    }
                }
            });
            self.status = format!("Deleted {}", self.saved.name);
        }
        self.list();
        match self.files.iter().find(|e| e.problem.is_none()).map(|e| e.file.clone()) {
            Some(next) => {
                let status = self.status.clone();
                self.load(&next);
                self.status = status;
            }
            None => self.start(Chain::empty("New Chain"), None),
        }
    }

    fn set_up(&mut self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings);
        if let Err(e) = self.library.save_settings(&self.settings) {
            self.status = format!("Settings not saved: {e}");
        }
    }

    fn set_follower(&mut self, change: impl FnOnce(&mut FollowerDef)) {
        let f = &mut self.chain.follower;
        change(f);
        let edit = Edit::Follower { low_cut: f.low_cut, high_cut: f.high_cut, speed: f.speed };
        self.edit(edit);
    }

    /// Way of a dial that the envelope follower moves
    pub fn swing(&self, effect: usize, param: Option<usize>) -> Option<(f32, f32)> {
        let swings = &self.shown.get(effect)?.swings;
        *swings.get(param.unwrap_or(swings.len().checked_sub(1)?))?
    }

    fn turn(&mut self, value: f32) {
        // Snaps to neutral in the middle
        let value = if self.neutral() == Neutral::Middle && (value - 0.5).abs() < 0.015 { 0.5 } else { value.clamp(0.0, 1.0) };
        self.knob = value;
        self.commands.push(FxCommand::Knob { knob: DECK, value });
    }

    // ── Structure ───────────────────────────────────────────────────────────

    /// Row and place in the row of an effect
    pub fn locate(&self, effect: usize) -> Option<(Lane, usize)> {
        let mut left = effect;
        for (part, p) in self.chain.parts.iter().enumerate() {
            let bands = p.bands.iter().enumerate().map(|(i, b)| (LanePlace::Band(i), b.len()));
            for (place, len) in [(LanePlace::Before, p.effects.len())].into_iter().chain(bands).chain([(LanePlace::After, p.after.len())]) {
                if left < len {
                    return Some((Lane { part, place }, left));
                }
                left -= len;
            }
        }
        None
    }

    pub fn lane(&self, lane: Lane) -> &[EffectDef] {
        let p = &self.chain.parts[lane.part];
        match lane.place {
            LanePlace::Before => &p.effects,
            LanePlace::Band(b) => &p.bands[b],
            LanePlace::After => &p.after,
        }
    }

    fn lane_mut(&mut self, lane: Lane) -> &mut Vec<EffectDef> {
        let p = &mut self.chain.parts[lane.part];
        match lane.place {
            LanePlace::Before => &mut p.effects,
            LanePlace::Band(b) => &mut p.bands[b],
            LanePlace::After => &mut p.after,
        }
    }

    /// Number of the first effect of a row
    pub fn first_of(&self, lane: Lane) -> usize {
        let p = &self.chain.parts[lane.part];
        let before: usize = self.chain.parts[..lane.part].iter().map(|p| p.all().count()).sum();
        before
            + match lane.place {
                LanePlace::Before => 0,
                LanePlace::Band(b) => p.effects.len() + p.bands[..b].iter().map(Vec::len).sum::<usize>(),
                LanePlace::After => p.effects.len() + p.bands.iter().map(Vec::len).sum::<usize>(),
            }
    }

    fn add(&mut self, key: &str) {
        let Some(lane) = self.picking.take() else { return };
        if self.chain.effects().count() >= MAX_EFFECTS {
            self.status = format!("A chain can have {MAX_EFFECTS} effects");
            return;
        }
        if let Err(e) = kind_of(key) {
            self.status = e;
            return;
        }
        let base = key.rsplit(':').next().unwrap_or(key).replace('.', "_");
        let taken = |id: &str| self.chain.effects().any(|e| e.id == id);
        let id = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}{n}") }).find(|id| !taken(id)).unwrap_or(base.clone());
        self.lane_mut(lane).push(EffectDef::new(key, &id));
        let effect = self.first_of(lane) + self.lane(lane).len() - 1;
        self.rebuild();
        self.set_focus(effect, None);
    }

    /// Move an effect within its row, and at the end into the next row
    fn shift(&mut self, effect: usize, by: i32) {
        let Some((lane, at)) = self.locate(effect) else { return };
        let to = at as i32 + by;
        if (0..self.lane(lane).len() as i32).contains(&to) {
            self.lane_mut(lane).swap(at, to as usize);
            self.focus = Some((self.first_of(lane) + to as usize, None));
        } else {
            let lanes: Vec<Lane> = (0..self.chain.parts.len()).flat_map(|part| self.lanes(part)).collect();
            let now = lanes.iter().position(|l| *l == lane).unwrap_or(0) as i32;
            let Some(next) = usize::try_from(now + by).ok().and_then(|i| lanes.get(i)).copied() else { return };
            let def = self.lane_mut(lane).remove(at);
            let row = self.lane_mut(next);
            let place = if by > 0 { 0 } else { row.len() };
            row.insert(place, def);
            self.focus = Some((self.first_of(next) + place, None));
        }
        self.rebuild();
    }

    pub fn lanes(&self, part: usize) -> Vec<Lane> {
        let bands = self.chain.parts[part].bands.len();
        let mut all = vec![LanePlace::Before];
        all.extend((0..bands).map(LanePlace::Band));
        if bands > 0 {
            all.push(LanePlace::After);
        }
        all.into_iter().map(|place| Lane { part, place }).collect()
    }

    fn add_split(&mut self, part: usize) {
        let Some(p) = self.chain.parts.get_mut(part) else { return };
        if p.split.len() + 2 > MAX_BANDS {
            self.status = format!("{MAX_BANDS} bands are the limit");
            return;
        }
        match p.split.last() {
            None => {
                p.split.push(150.0);
                p.bands = vec![Vec::new(), Vec::new()];
            }
            Some(last) => {
                let hz = (last * 18_000.0).sqrt().round();
                if hz <= last * 1.05 {
                    return;
                }
                p.split.push(hz);
                p.bands.push(Vec::new());
            }
        }
        self.focus = None;
        self.rebuild();
    }

    /// Without the frequency its two bands become one
    fn remove_split(&mut self, part: usize, index: usize) {
        let Some(p) = self.chain.parts.get_mut(part).filter(|p| index < p.split.len()) else { return };
        p.split.remove(index);
        let upper = p.bands.remove(index + 1);
        p.bands[index].extend(upper);
        if p.split.is_empty() {
            p.effects.extend(p.bands.drain(..).flatten());
            p.effects.append(&mut p.after);
        }
        self.focus = None;
        self.rebuild();
    }

    fn move_split(&mut self, part: usize, index: usize, unit: f32) {
        let Some(split) = self.chain.parts.get_mut(part).map(|p| &mut p.split).filter(|s| index < s.len()) else { return };
        let lowest = index.checked_sub(1).map_or(20.0, |i| split[i] * 1.1);
        let highest = split.get(index + 1).map_or(18_000.0, |f| f / 1.1);
        let hz = split_hz(unit).clamp(lowest, highest).round();
        split[index] = hz;
        self.edit(Edit::Split { part, index, hz });
    }

    /// Mappings of effects that are gone go too
    fn tidy(&mut self) {
        for source in Source::ALL {
            let keep: Vec<bool> = self.chain.moves(source).iter().map(|m| self.chain.target(&m.set).is_ok()).collect();
            let mut keep = keep.iter();
            self.chain.moves_mut(source).retain(|_| *keep.next().unwrap_or(&true));
        }
        self.rebuild();
    }

    // ── Values ──────────────────────────────────────────────────────────────

    pub fn def(&self, effect: usize) -> Option<(&EffectDef, &'static EffectKind)> {
        let def = self.chain.effects().nth(effect)?;
        Some((def, kind_of(&def.kind).ok()?))
    }

    fn spec(&self, effect: usize, param: Option<usize>) -> Option<&'static Spec> {
        self.def(effect)?.1.params.get(param?)
    }

    /// `reverb.decay`
    pub fn target_name(&self, effect: usize, param: Option<usize>) -> String {
        let id = self.def(effect).map_or("", |(d, _)| d.id.as_str());
        format!("{id}.{}", self.spec(effect, param).map_or("mix", |s| s.key))
    }

    fn default_of(&self, effect: usize, param: Option<usize>) -> Option<Value> {
        let (_, kind) = self.def(effect)?;
        Some(match param {
            Some(p) => kind.params.get(p)?.default_value(),
            None => Value::Number(kind.default_mix),
        })
    }

    /// Value of the effect itself
    fn own(&self, effect: usize, param: Option<usize>) -> Option<Value> {
        let (def, kind) = self.def(effect)?;
        match param {
            Some(p) => def.get(kind.params.get(p)?.key).cloned().or_else(|| self.default_of(effect, param)),
            None => Some(Value::Number(def.mix(kind))),
        }
    }

    pub fn mapping(&self, source: Source, effect: usize, param: Option<usize>) -> Option<(usize, &Mapping)> {
        let set = self.target_name(effect, param);
        // The last one wins at the end of the knob
        self.chain.moves(source).iter().enumerate().rev().find(|(_, m)| m.set == set)
    }

    /// Value that the current layer shows
    pub fn value(&self, effect: usize, param: Option<usize>) -> Option<Value> {
        let mapped = self.layer.source().and_then(|source| self.mapping(source, effect, param)).map(|(_, m)| m.to.clone());
        mapped.or_else(|| self.own(effect, param))
    }

    /// Position of a value on its scale
    pub fn unit(&self, effect: usize, param: Option<usize>, value: &Value) -> f32 {
        match (self.spec(effect, param), value) {
            (Some(spec), _) => spec.read(value).map_or(0.0, |s| spec.to_unit(real(s, self.chain.beats, self.bpm))),
            (None, Value::Number(n)) => *n,
            _ => 0.0,
        }
    }

    pub fn own_unit(&self, effect: usize, param: Option<usize>) -> f32 {
        self.own(effect, param).map_or(0.0, |v| self.unit(effect, param, &v))
    }

    /// Value as people read it
    pub fn show(&self, effect: usize, param: Option<usize>, value: &Value) -> String {
        match (self.spec(effect, param), value) {
            (Some(spec), Value::Number(n)) if spec.kind != Kind::Time => spec.show(*n),
            (Some(spec), v) if spec.kind == Kind::Time => match Time::read(v) {
                Ok(Time::Chain(x)) => format!("{x}x"),
                Ok(Time::Beats(b)) => format!("{} bt", show_beats(b)),
                Ok(Time::Ms(ms)) => format!("{ms} ms"),
                Err(_) => "?".into(),
            },
            (None, Value::Number(n)) => format!("{:.0} %", n * 100.0),
            (_, v) => v.to_string(),
        }
    }

    /// Value for a position on the scale. Times keep their kind.
    fn value_at(&self, effect: usize, param: Option<usize>, unit: f32) -> Value {
        let Some(spec) = self.spec(effect, param) else { return Value::Number((unit.clamp(0.0, 1.0) * 100.0).round() / 100.0) };
        if spec.kind != Kind::Time {
            return Value::Number(round(spec.from_unit(unit)).clamp(spec.min, spec.max));
        }
        let now = self.value(effect, param).and_then(|v| Time::read(&v).ok()).unwrap_or(Time::Chain(1.0));
        Value::Text(time_near(now, spec.from_unit(unit), self.chain.beats, self.bpm).to_string())
    }

    fn next_time_kind(&mut self, effect: usize, param: usize) {
        self.set_focus(effect, Some(param));
        let Some(now) = self.value(effect, Some(param)).and_then(|v| Time::read(&v).ok()) else { return };
        let next = match now {
            Time::Chain(_) => Time::Beats(1.0),
            Time::Beats(_) => Time::Ms(1.0),
            Time::Ms(_) => Time::Chain(1.0),
        };
        let beats = now.beats(self.chain.beats, self.bpm);
        let value = time_near(next, beats, self.chain.beats, self.bpm).to_string();
        self.put(effect, Some(param), Value::Text(value));
    }

    /// Write a value into the current layer
    fn put(&mut self, effect: usize, param: Option<usize>, value: Value) {
        let Some(source) = self.layer.source() else { return self.put_base(effect, param, value) };
        if self.spec(effect, param).is_some_and(|s| s.is_stepped()) {
            return self.put_base(effect, param, value);
        }
        if source == Source::Audio && !self.chain.can_follow_audio(effect, param) {
            self.status = "Lengths cannot follow the music".into();
            return;
        }
        match self.mapping(source, effect, param).map(|(i, _)| i) {
            Some(index) => self.map(index, |m| m.to = value),
            None => {
                let set = self.target_name(effect, param);
                self.chain.moves_mut(source).push(Mapping::new(set, value));
                self.rebuild();
            }
        }
        self.show_typed();
    }

    fn put_base(&mut self, effect: usize, param: Option<usize>, value: Value) {
        let Some((_, kind)) = self.def(effect) else { return };
        let Some(def) = self.chain.effects_mut().nth(effect) else { return };
        match param {
            None => {
                let Value::Number(mix) = value else { return };
                def.mix = Some(mix);
                self.edit(Edit::Mix { effect, mix });
            }
            Some(param) => {
                let spec = &kind.params[param];
                let Ok(setting) = spec.read(&value) else { return };
                def.set(spec.key, value);
                if matches!(spec.kind, Kind::Asset { .. }) {
                    self.rebuild();
                } else {
                    self.edit(Edit::Param { effect, param, value: setting });
                }
            }
        }
        self.show_typed();
    }

    fn set_focus(&mut self, effect: usize, param: Option<usize>) {
        if self.focus.map(|f| f.0) != Some(effect) {
            self.spectrum.clear();
        }
        self.focus = Some((effect, param));
        if let Some(live) = &self.live {
            live.select(effect);
        }
        self.show_typed();
    }

    fn show_typed(&mut self) {
        self.typed = match self.focus {
            Some((effect, param)) => self.value(effect, param).map_or(String::new(), |v| v.to_string()),
            None => String::new(),
        };
    }

    /// Take the typed value
    fn enter(&mut self) {
        let Some((effect, param)) = self.focus else { return };
        let text = self.typed.trim();
        let value = match text.parse::<f32>() {
            Ok(n) if self.spec(effect, param).is_none_or(|s| !matches!(s.kind, Kind::Choice(_) | Kind::Time)) => Value::Number(n),
            _ => Value::Text(text.to_string()),
        };
        let checked = match (self.spec(effect, param), &value) {
            (Some(spec), v) => spec.read(v).map(|_| ()),
            (None, Value::Number(n)) if (0.0..=1.0).contains(n) => Ok(()),
            (None, _) => Err("`mix` must be between 0 and 1".into()),
        };
        match checked {
            Ok(()) => {
                self.status.clear();
                self.put(effect, param, value);
            }
            Err(e) => self.status = e,
        }
    }

    // ── Mappings of the current layer ───────────────────────────────────────

    /// Effect and parameter of a mapping
    pub fn mapped(&self, index: usize) -> Option<(usize, Option<usize>)> {
        let m = self.chain.moves(self.layer.source()?).get(index)?;
        self.chain.target(&m.set).ok()
    }

    fn map(&mut self, index: usize, change: impl FnOnce(&mut Mapping)) {
        let Some(source) = self.layer.source() else { return };
        let Some(m) = self.chain.moves_mut(source).get_mut(index) else { return };
        change(m);
        let m = m.clone();
        match Route::new(&self.chain, &m) {
            Ok(route) => self.edit(Edit::Route { source, index: index as u16, route }),
            Err(e) => self.status = e,
        }
        self.show_typed();
    }
}

/// Position of a frequency or speed on the dials of the envelope follower
pub fn cut_unit(hz: f32) -> f32 {
    (hz / 20.0).ln() / 1_000f32.ln()
}
fn cut_hz(unit: f32) -> f32 {
    20.0 * 1_000f32.powf(unit)
}
pub fn speed_unit(speed: f32) -> f32 {
    0.5 + 0.5 * speed.ln() / 4f32.ln()
}

/// Real value, times in beats
fn real(setting: Setting, beats: f32, bpm: f32) -> f32 {
    match setting {
        Setting::Plain(v) => v,
        Setting::Time(t) => t.beats(beats, bpm),
    }
}

/// Three significant digits
fn round(v: f32) -> f32 {
    if v == 0.0 {
        return 0.0;
    }
    let scale = 10f32.powi(2 - v.abs().log10().floor() as i32);
    let rounded = (v * scale).round() / scale;
    // Nothing below a thousandth
    (rounded * 1_000.0).round() / 1_000.0
}

/// A time of the same kind as `kind`, near a length in beats
fn time_near(kind: Time, beats: f32, chain_beats: f32, bpm: f32) -> Time {
    let nearest = |all: &[f32], x: f32| all.iter().copied().min_by(|a, b| (a / x).ln().abs().total_cmp(&(b / x).ln().abs())).unwrap_or(x);
    match kind {
        Time::Chain(_) => Time::Chain(nearest(&MULTIPLES, beats / chain_beats)),
        Time::Beats(_) => Time::Beats(read_beats(&show_beats(nearest(&BEAT_LENGTHS, beats))).unwrap_or(beats)),
        Time::Ms(_) => Time::Ms(round(beats * 60_000.0 / bpm).max(1.0)),
    }
}

/// Crossover frequency for a position, 20 Hz to 18 kHz
pub fn split_hz(unit: f32) -> f32 {
    20.0 * 900f32.powf(unit.clamp(0.0, 1.0))
}

pub fn split_unit(hz: f32) -> f32 {
    (hz / 20.0).ln() / 900f32.ln()
}

#[cfg(test)]
mod tests {
    use super::FxEditorMessage as Msg;
    use super::*;

    fn editor() -> (tempfile::TempDir, FxEditor, FxResults) {
        let dir = tempfile::tempdir().unwrap();
        let (mut editor, results) = FxEditor::new(dir.path());
        editor.open();
        (dir, editor, results)
    }

    /// Everything can be built, saved and read again
    #[test]
    fn a_chain_is_built_from_nothing() {
        let (_dir, mut e, mut results) = editor();
        e.update(Msg::Leave(Leave::New));
        e.update(Msg::Name("Test".into()));
        e.update(Msg::Stem(0, StemName::Vocals));
        e.update(Msg::AddSplit(0));
        let band = Lane { part: 0, place: LanePlace::Band(1) };
        for key in ["phaser", "phaser", "echo"] {
            e.update(Msg::Pick(Some(band)));
            e.update(Msg::Add(key.into()));
        }
        assert_eq!(e.chain.effects().map(|e| e.id.clone()).collect::<Vec<_>>(), ["phaser", "phaser2", "echo"]);

        // Left and right get their own values, the base stays
        let own = e.own_unit(2, None);
        e.update(Msg::Layer(Layer::Right));
        e.update(Msg::Set(2, None, 0.8));
        e.update(Msg::Layer(Layer::Left));
        e.update(Msg::Set(2, None, 0.3));
        assert_eq!(e.own_unit(2, None), own);
        assert_eq!(e.chain.knob.right[0].to, Value::Number(0.8));
        assert_eq!(e.chain.knob.left[0].set, "echo.mix");

        // Changes during the build are sent again with the new rack
        let commands = loop {
            let commands = e.accept(FxReady::new(results.blocking_recv().unwrap()));
            if !commands.is_empty() {
                break commands;
            }
        };
        assert!(matches!(commands[..], [FxCommand::Deck { rack: Some(_), .. }, FxCommand::Arm { .. }, ..]), "{}", e.status);

        // An effect takes its mappings with it
        e.update(Msg::Move(2, -1));
        assert_eq!(e.focus, Some((1, None)));
        e.update(Msg::Remove(1));
        assert!(e.chain.knob.left.is_empty() && e.chain.knob.right.is_empty());
        e.update(Msg::RemoveSplit(0, 0));
        assert_eq!((e.chain.parts[0].effects.len(), e.chain.parts[0].bands.len()), (2, 0));

        e.update(Msg::Save);
        assert_eq!(e.file.as_deref(), Some("test"), "{}", e.status);
        assert!(!e.is_changed());
        assert_eq!(e.library.load("test").unwrap(), e.chain);
    }

    #[test]
    fn the_music_moves_dials() {
        let (_dir, mut e, _results) = editor();
        e.update(Msg::Leave(Leave::New));
        e.update(Msg::Pick(Some(Lane { part: 0, place: LanePlace::Before })));
        e.update(Msg::Add("phaser".into()));
        let param = |key| e.def(0).unwrap().1.param(key);
        let (center, rate) = (param("center"), param("rate"));
        e.update(Msg::Layer(Layer::Audio));
        assert!(e.amount() == 1.0, "to hear it");
        e.update(Msg::Set(0, center, 0.9));
        e.update(Msg::Set(0, rate, 0.9));
        assert_eq!(e.chain.follower.moves.iter().map(|m| m.set.as_str()).collect::<Vec<_>>(), ["phaser.center"]);
        // The ring begins at the value of the effect, the dot follows the music
        e.trace.push_back(FollowerPoint { out: 0.5, ..Default::default() });
        e.draw();
        let (quiet, loud) = e.swing(0, center).unwrap();
        assert!((quiet - e.own_unit(0, center)).abs() < 1e-3 && (loud - 0.9).abs() < 1e-2, "{quiet} {loud}");
        let now = e.def(0).unwrap().1.params[center.unwrap()].to_unit(e.shown[0].values[center.unwrap()]);
        assert!(now > quiet + 0.1 && now < loud - 0.1);
        assert_eq!(e.swing(0, rate), None);

        e.update(Msg::FollowerStem(StemName::Drums));
        e.update(Msg::FollowerSpeed(1.0));
        e.update(Msg::FollowerLow(1.0));
        assert_eq!((e.chain.follower.stems.len(), e.chain.follower.speed, e.chain.follower.low_cut), (3, 4.0, 5_000.0));
        e.chain.check().unwrap();
        e.update(Msg::Reset(0, center));
        assert!(e.chain.follower.moves.is_empty());
    }

    #[test]
    fn unsaved_changes_are_not_lost() {
        let (_dir, mut e, _results) = editor();
        let first = e.file.clone();
        e.update(Msg::Beats(1));
        e.update(Msg::Leave(Leave::Close));
        assert!(e.is_open && e.leaving.is_some());
        e.update(Msg::Stay);
        e.update(Msg::Leave(Leave::New));
        e.update(Msg::LeaveUnsaved);
        assert_eq!(e.file, None);
        e.update(Msg::Leave(Leave::Open(first.clone().unwrap())));
        assert!(e.file == first && !e.is_changed());
    }

    #[test]
    fn times_keep_their_kind() {
        let (_dir, mut e, _results) = editor();
        e.update(Msg::Leave(Leave::New));
        e.update(Msg::Pick(Some(Lane { part: 0, place: LanePlace::Before })));
        e.update(Msg::Add("echo".into()));
        let time = e.def(0).unwrap().1.param("time").unwrap();
        let shown = |e: &FxEditor| e.value(0, Some(time)).unwrap().to_string();
        assert!(shown(&e).ends_with('x'));
        e.update(Msg::Set(0, Some(time), 0.5));
        assert!(shown(&e).ends_with('x'));
        e.update(Msg::TimeKind(0, time));
        assert!(read_beats(&shown(&e)).is_some());
        e.update(Msg::TimeKind(0, time));
        assert!(shown(&e).ends_with("ms"));
        e.update(Msg::Type("1/8T".into()));
        e.update(Msg::Enter);
        assert_eq!(shown(&e), "1/8T");
        e.update(Msg::Type("soon".into()));
        e.update(Msg::Enter);
        assert!(shown(&e) == "1/8T" && !e.status.is_empty());
    }

    #[test]
    fn deleted_chains_leave_the_knobs() {
        let (_dir, mut e, _results) = editor();
        e.update(Msg::Leave(Leave::Open("build-up".into())));
        e.update(Msg::AskDelete);
        e.update(Msg::Delete);
        assert!(e.settings.global[3].is_none() && e.files.iter().all(|f| f.file != "build-up"));
        assert_eq!(e.library.settings(), e.settings);
    }
}
