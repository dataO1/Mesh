//! The editor's page for one chain

use iced::widget::{button, column, container, mouse_area, pick_list, row, scrollable, slider, text, text_input, Row, Space};
use iced::{Alignment, Background, Border, Color, Element, Length};
use mesh_core::fx::effects;
use mesh_core::fx::param::{Kind, Spec, Value};
use mesh_core::fx::rack::NEUTRAL_ZONE;
use mesh_core::fx::{show_beats, EffectKind, Neutral, Source, StemName, Tails};
use mesh_widgets::sz;

use super::dial::Dial;
use super::state::{split_hz, split_unit, End, FxEditor, FxEditorMessage as Msg, Lane, LanePlace, Layer, Leave, Page};
use super::{picture, setup};
use crate::ui::message::Message;

pub const WELL: Color = Color::from_rgb(0.07, 0.07, 0.085);
const PANEL: Color = Color::from_rgb(0.10, 0.10, 0.12);
const CARD: Color = Color::from_rgb(0.145, 0.145, 0.17);
pub const EDGE: Color = Color::from_rgb(0.24, 0.24, 0.28);
pub const GRID: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.08);
pub const TRACK: Color = Color::from_rgb(0.26, 0.26, 0.30);
pub const TEXT: Color = Color::from_rgb(0.92, 0.92, 0.94);
pub const DIM: Color = Color::from_rgb(0.56, 0.56, 0.62);
const WARN: Color = Color::from_rgb(0.95, 0.55, 0.35);
/// Colours of the two knob halves
pub const LEFT: Color = Color::from_rgb(0.98, 0.62, 0.25);
pub const RIGHT: Color = Color::from_rgb(0.30, 0.78, 0.95);

/// Colour of the envelope follower
pub const AUDIO: Color = Color::from_rgb(0.66, 0.92, 0.36);

const PICTURE: (f32, f32) = (216.0, 116.0);
const CELL: f32 = 66.0;

type El<'a> = Element<'a, Msg>;

pub fn view<'a>(editor: &'a FxEditor, playing: bool, has_track: bool, stems: [Color; 4]) -> Element<'a, Message> {
    let page: El = match editor.page {
        Page::Chain => row![files(editor), chain(editor, stems)].spacing(10).height(Length::Fill).into(),
        Page::Setup => setup::view(editor),
    };
    let transport = button(text(if playing { "Stop" } else { "Play" }).size(sz(12.0)))
        .padding([5, 14])
        .style(if playing { button::primary } else { button::secondary })
        .on_press_maybe(has_track.then_some(Message::FxEditorPlay));
    let hint = text(if has_track { "" } else { "Load a track to hear the chain" }).size(sz(11.0)).color(DIM);
    let tab = |name, page| {
        button(text(name).size(sz(12.0)))
            .padding([5, 14])
            .style(if editor.page == page { button::primary } else { button::secondary })
            .on_press(Message::FxEditor(Msg::Page(page)))
    };
    let head = row![
        text("Effects").size(sz(18.0)).color(TEXT),
        tab("Chains", Page::Chain),
        tab("Knobs and decks", Page::Setup),
        Space::new().width(Length::Fill),
        hint,
        transport,
        button(text("Close").size(sz(12.0))).padding([5, 14]).style(button::secondary).on_press(Message::FxEditor(Msg::Leave(Leave::Close))),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let status = text(&editor.status).size(sz(11.0)).color(WARN);
    container(column![head, page.map(Message::FxEditor), status].spacing(8))
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| panel(PANEL, EDGE))
        .into()
}

pub fn panel(back: Color, edge: Color) -> container::Style {
    container::Style { background: Some(Background::Color(back)), border: Border { color: edge, width: 1.0, radius: 5.0.into() }, ..Default::default() }
}

fn small<'a>(name: impl text::IntoFragment<'a>, message: Option<Msg>) -> button::Button<'a, Msg> {
    button(text(name).size(sz(11.0))).padding([3, 8]).style(button::secondary).on_press_maybe(message)
}

/// A switch drawn as a button
pub fn choice<'a>(name: impl text::IntoFragment<'a>, on: bool, color: Color, message: Msg) -> El<'a> {
    button(text(name).size(sz(11.0)))
        .padding([3, 9])
        .style(move |_, status| {
            let hover = matches!(status, button::Status::Hovered);
            button::Style {
                background: Some(Background::Color(if on { Color { a: 0.85, ..color } } else if hover { EDGE } else { CARD })),
                text_color: if !on { DIM } else if 0.3 * color.r + 0.6 * color.g + 0.1 * color.b > 0.4 { Color::BLACK } else { Color::WHITE },
                border: Border { color: if on { color } else { EDGE }, width: 1.0, radius: 4.0.into() },
                ..Default::default()
            }
        })
        .on_press(message)
        .into()
}

// ── List of chains ──────────────────────────────────────────────────────────

fn files(editor: &FxEditor) -> El<'_> {
    let entry = |e: &'_ super::state::Entry| -> El<'_> {
        let open = editor.file.as_ref() == Some(&e.file);
        let (title, color) = match &e.problem {
            Some(_) => (format!("{} (unreadable)", e.title), WARN),
            None => (e.title.clone(), if open { TEXT } else { DIM }),
        };
        button(text(title).size(sz(12.0)).color(color))
            .width(Length::Fill)
            .padding([5, 8])
            .style(move |_, status| button::Style {
                background: (open || matches!(status, button::Status::Hovered)).then_some(Background::Color(if open { EDGE } else { CARD })),
                border: Border { radius: 4.0.into(), ..Default::default() },
                ..Default::default()
            })
            .on_press(Msg::Leave(Leave::Open(e.file.clone())))
            .into()
    };
    let list = scrollable(column(editor.files.iter().map(entry)).spacing(2)).height(Length::Fill);
    let delete: El = if editor.deleting {
        row![button(text("Really delete").size(sz(11.0))).padding([3, 8]).style(button::danger).on_press(Msg::Delete), small("Keep", Some(Msg::Stay))].spacing(4).into()
    } else {
        small("Delete", editor.file.is_some().then_some(Msg::AskDelete)).into()
    };
    container(column![
        row![small("New", Some(Msg::Leave(Leave::New))), small("Copy", Some(Msg::Duplicate))].spacing(4),
        list,
        delete,
    ]
    .spacing(8))
    .padding(8)
    .width(Length::Fixed(190.0))
    .height(Length::Fill)
    .style(|_| panel(WELL, EDGE))
    .into()
}

// ── The chain ───────────────────────────────────────────────────────────────

fn chain<'a>(editor: &'a FxEditor, stems: [Color; 4]) -> El<'a> {
    let c = &editor.chain;
    let title = row![
        text_input("Name", &c.name).on_input(Msg::Name).size(sz(14.0)).padding(5).width(Length::Fixed(200.0)),
        text_input("What the knob does", &c.about).on_input(Msg::About).size(sz(12.0)).padding(6).width(Length::Fill),
        small("-", Some(Msg::Beats(-1))),
        container(text(format!("{} {}", show_beats(c.beats), if c.beats > 1.0 { "beats" } else { "beat" })).size(sz(12.0)).color(TEXT)).center_x(Length::Fixed(80.0)),
        small("+", Some(Msg::Beats(1))),
        text("Tails").size(sz(11.0)).color(DIM),
        choice("ring", c.tails == Tails::Ring, TEXT, Msg::Tails(Tails::Ring)),
        choice("cut", c.tails == Tails::Cut, TEXT, Msg::Tails(Tails::Cut)),
        small("Revert", (editor.chain_differs()).then_some(Msg::Revert)),
        button(text("Save").size(sz(12.0))).padding([4, 14]).style(button::primary).on_press_maybe(editor.is_changed().then_some(Msg::Save)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let middle: El = if editor.leaving.is_some() {
        container(
            column![
                text(format!("{} has changes that are not saved.", c.name)).size(sz(14.0)).color(TEXT),
                row![
                    button(text("Save").size(sz(12.0))).padding([5, 14]).style(button::primary).on_press(Msg::LeaveSaved),
                    button(text("Discard").size(sz(12.0))).padding([5, 14]).style(button::danger).on_press(Msg::LeaveUnsaved),
                    button(text("Go on editing").size(sz(12.0))).padding([5, 14]).style(button::secondary).on_press(Msg::Stay),
                ]
                .spacing(8),
            ]
            .spacing(14)
            .align_x(Alignment::Center),
        )
        .center(Length::Fill)
        .into()
    } else if let Some(lane) = editor.picking {
        menu(editor, lane)
    } else {
        let parts = (0..c.parts.len()).map(|p| part(editor, p, stems));
        let more = row![small("+ Part for other stems", Some(Msg::AddPart))];
        scrollable(column(parts).push(more).spacing(8)).width(Length::Fill).height(Length::Fill).into()
    };
    let mut all = column![title, middle];
    if editor.layer == Layer::Audio || !c.follower.moves.is_empty() {
        all = all.push(super::follower::view(editor, stems));
    }
    all.push(knob(editor)).spacing(8).width(Length::Fill).height(Length::Fill).into()
}

/// All effects to choose from
fn menu(editor: &FxEditor, lane: Lane) -> El<'_> {
    let card = |key: String, name: String, help: &'static str, color: Color| -> El<'_> {
        button(column![text(name).size(sz(13.0)).color(color), text(help).size(sz(10.0)).color(DIM)].spacing(2))
            .width(Length::Fixed(210.0))
            .height(Length::Fixed(68.0))
            .padding(7)
            .style(|_, status| button::Style {
                background: Some(Background::Color(if matches!(status, button::Status::Hovered) { EDGE } else { CARD })),
                border: Border { color: EDGE, width: 1.0, radius: 4.0.into() },
                ..Default::default()
            })
            .on_press(Msg::Add(key))
            .into()
    };
    let mut groups: Vec<&str> = Vec::new();
    effects::ALL.iter().for_each(|k| if !groups.contains(&k.group) { groups.push(k.group) });
    let mut all = column![row![
        text(format!("Add an effect: {}", lane_name(editor, lane))).size(sz(14.0)).color(TEXT),
        Space::new().width(Length::Fill),
        small("Cancel", Some(Msg::Pick(None))),
    ]]
    .spacing(10);
    for group in groups {
        let cards = effects::ALL.iter().filter(|k| k.group == group).map(|k| card(k.key.into(), k.name.into(), k.help, group_color(group)));
        all = all.push(text(group).size(sz(11.0)).color(DIM)).push(Row::with_children(cards).spacing(6).wrap().vertical_spacing(6.0));
    }
    if !editor.external.is_empty() {
        let cards = editor.external.iter().map(|(key, name)| card(key.clone(), name.clone(), "Only in builds with this feature", group_color("External")));
        all = all.push(text("Plugins and patches").size(sz(11.0)).color(DIM)).push(Row::with_children(cards).spacing(6).wrap().vertical_spacing(6.0));
    }
    scrollable(all.width(Length::Fill)).height(Length::Fill).into()
}

fn group_color(group: &str) -> Color {
    match group {
        "Time" => Color::from_rgb(0.45, 0.70, 0.98),
        "Modulation" => Color::from_rgb(0.78, 0.56, 0.97),
        "Tone" => Color::from_rgb(0.97, 0.72, 0.36),
        "Dynamics" => Color::from_rgb(0.48, 0.85, 0.58),
        "Generators" => Color::from_rgb(0.96, 0.50, 0.58),
        _ => Color::from_rgb(0.7, 0.7, 0.75),
    }
}

fn hz_name(hz: f32) -> String {
    if hz >= 1_000.0 { format!("{:.1}k", hz / 1_000.0) } else { format!("{hz:.0}") }
}

fn lane_name(editor: &FxEditor, lane: Lane) -> String {
    let split = &editor.chain.parts[lane.part].split;
    match lane.place {
        LanePlace::Before if split.is_empty() => "Whole sound".into(),
        LanePlace::Before => "Before the split".into(),
        LanePlace::After => "After the split".into(),
        LanePlace::Band(0) => format!("Below {} Hz", hz_name(split[0])),
        LanePlace::Band(b) if b == split.len() => format!("Above {} Hz", hz_name(split[b - 1])),
        LanePlace::Band(b) => format!("{} to {} Hz", hz_name(split[b - 1]), hz_name(split[b])),
    }
}

fn part<'a>(editor: &'a FxEditor, index: usize, colors: [Color; 4]) -> El<'a> {
    let p = &editor.chain.parts[index];
    let stems = StemName::ALL.into_iter().map(|s| choice(s.name(), p.has(s as usize), colors[s as usize], Msg::Stem(index, s)));
    let splits = p.split.iter().enumerate().map(|(i, hz)| {
        row![
            Dial::new(split_unit(*hz), TEXT, move |u| Msg::MoveSplit(index, i, u)).view(24.0),
            text(format!("{} Hz", hz_name(split_hz(split_unit(*hz))))).size(sz(11.0)).color(TEXT),
            small("x", Some(Msg::RemoveSplit(index, i))),
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .into()
    });
    let head = row![
        Row::with_children(stems).spacing(3),
        Space::new().width(10),
        Row::with_children(splits).spacing(10),
        small("+ Split", Some(Msg::AddSplit(index))),
        Space::new().width(Length::Fill),
        small("Remove part", (editor.chain.parts.len() > 1).then_some(Msg::RemovePart(index))),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    let lanes = editor.lanes(index).into_iter().map(|l| lane(editor, l));
    container(column![head].extend(lanes).spacing(8)).padding(8).width(Length::Fill).style(|_| panel(WELL, EDGE)).into()
}

fn lane(editor: &FxEditor, lane: Lane) -> El<'_> {
    let first = editor.first_of(lane);
    let devices = editor.lane(lane).iter().enumerate().filter_map(|(i, _)| device(editor, first + i));
    let add = button(text("+").size(sz(18.0))).padding([4, 12]).style(button::secondary).on_press(Msg::Pick(Some(lane)));
    let all = Row::with_children(devices).push(add).spacing(6).align_y(Alignment::Center).width(Length::Fill).wrap().vertical_spacing(6.0);
    row![
        container(text(lane_name(editor, lane)).size(sz(10.0)).color(DIM)).width(Length::Fixed(72.0)),
        container(all).width(Length::Fill),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

// ── One effect ──────────────────────────────────────────────────────────────

fn device(editor: &FxEditor, index: usize) -> Option<El<'_>> {
    let Some((def, kind)) = editor.def(index) else {
        // Not part of this build
        return Some(container(text("This effect is not in this build").size(sz(11.0)).color(WARN)).padding(10).style(|_| panel(CARD, EDGE)).into());
    };
    let shown = editor.shown.get(index)?;
    let focused = editor.focus.is_some_and(|f| f.0 == index);
    let color = group_color(kind.group);
    let on = def.on;
    let head = row![
        choice(if on { "on" } else { "off" }, on, color, Msg::Switch(index)),
        text(kind.name).size(sz(13.0)).color(if on { TEXT } else { DIM }),
        text(if def.id == def.kind { "" } else { &def.id }).size(sz(10.0)).color(DIM),
        Space::new().width(Length::Fill),
        small("<", Some(Msg::Move(index, -1))),
        small(">", Some(Msg::Move(index, 1))),
        small("x", Some(Msg::Remove(index))),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    // Two rows of values: choices first, then the dials
    let mut cells: Vec<El> = Vec::new();
    for (p, spec) in kind.params.iter().enumerate() {
        cells.push(cell(editor, index, p, spec, color));
    }
    cells.push(dial_cell(editor, index, None, "Dry/wet", color, shown.mix));
    let mut columns = Row::new().spacing(4);
    let mut cells = cells.into_iter();
    while let Some(top) = cells.next() {
        let mut both = column![top].spacing(4);
        if let Some(bottom) = cells.next() {
            both = both.push(bottom);
        }
        columns = columns.push(both);
    }
    let spectrum = focused.then(|| editor.spectrum.levels());
    let body = row![picture::view(shown, spectrum, color, on, PICTURE.0, PICTURE.1), columns].spacing(8);
    let width = PICTURE.0 + 8.0 + (kind.params.len() + 1).div_ceil(2) as f32 * (CELL + 4.0) + 12.0;
    let edge = if focused { color } else { EDGE };
    let card = container(column![head, body].spacing(6)).padding(8).width(Length::Fixed(width)).style(move |_| panel(CARD, edge));
    Some(mouse_area(card).on_press(Msg::Focus(index, editor.focus.filter(|f| f.0 == index).and_then(|f| f.1))).into())
}

fn cell<'a>(editor: &'a FxEditor, effect: usize, param: usize, spec: &'static Spec, color: Color) -> El<'a> {
    let options = match spec.kind {
        Kind::Choice(options) => options.iter().map(|o| o.to_string()).collect::<Vec<_>>(),
        Kind::Asset { folder, builtin } => editor.asset_names(folder, builtin),
        _ => {
            let now = editor.shown.get(effect).and_then(|s| s.values.get(param)).map_or(0.0, |v| spec.to_unit(*v));
            return dial_cell(editor, effect, Some(param), spec.name, color, now);
        }
    };
    let chosen = editor.def(effect).and_then(|(d, _)| d.get(spec.key).cloned()).unwrap_or_else(|| spec.default_value());
    let chosen = match (spec.kind, chosen) {
        // `on: true` is the second of two choices
        (Kind::Choice(all), Value::Switch(on)) => all[on as usize].to_string(),
        (_, v) => v.to_string(),
    };
    let list = pick_list(options, Some(chosen), move |o| Msg::Choose(effect, param, o)).text_size(sz(10.0)).padding([3, 4]).width(Length::Fixed(CELL));
    container(column![text(spec.name).size(sz(9.0)).color(DIM), list].spacing(8).align_x(Alignment::Center)).width(Length::Fixed(CELL)).height(Length::Fixed(62.0)).into()
}

fn dial_cell<'a>(editor: &'a FxEditor, effect: usize, param: Option<usize>, name: &'static str, color: Color, now: f32) -> El<'a> {
    let value = editor.value(effect, param);
    let unit = value.as_ref().map_or(0.0, |v| editor.unit(effect, param, v));
    let own = editor.own_unit(effect, param);
    let way = |source: Source| {
        let (_, m) = editor.mapping(source, effect, param)?;
        Some((m.from.as_ref().map_or(own, |f| editor.unit(effect, param, f)), editor.unit(effect, param, &m.to)))
    };
    let ways = [if editor.neutral() == Neutral::Middle { way(Source::Left) } else { None }, way(Source::Right), editor.swing(effect, param)];
    let in_layer = editor.layer.source().map(|source| editor.mapping(source, effect, param).is_some());
    let mut dial = Dial::new(unit, match editor.layer {
        Layer::Base => color,
        Layer::Left => LEFT,
        Layer::Right => RIGHT,
        Layer::Audio => AUDIO,
    }, move |u| Msg::Set(effect, param, u));
    if in_layer == Some(false) {
        // Not moved by this layer
        dial.color = DIM;
    }
    let spec = param.and_then(|p| Some(&editor.def(effect)?.1.params[p]));
    if spec.is_some_and(|s| s.min < 0.0 && s.max > 0.0) {
        dial.origin = spec.map_or(0.0, |s| s.to_unit(0.0));
    }
    dial.ways = ways;
    dial.now = (editor.amount() != 0.0 && (now - unit).abs() > 0.004).then_some(now);
    dial.focused = editor.focus == Some((effect, param));
    dial.on_reset = Some(Msg::Reset(effect, param));
    let shown = value.map_or(String::new(), |v| editor.show(effect, param, &v));
    let value: El = match (spec.map(|s| s.kind), param) {
        // A click changes between multiples of the chain, beats and milliseconds
        (Some(Kind::Time), Some(p)) => button(text(shown).size(sz(9.0)).color(TEXT)).padding(0).style(button::text).on_press(Msg::TimeKind(effect, p)).into(),
        _ => text(shown).size(sz(9.0)).color(TEXT).into(),
    };
    container(column![text(name).size(sz(9.0)).color(DIM).wrapping(text::Wrapping::None), dial.view(34.0), value].spacing(1).align_x(Alignment::Center))
        .width(Length::Fixed(CELL))
        .height(Length::Fixed(62.0))
        .center_x(Length::Fixed(CELL))
        .clip(true)
        .into()
}

// ── The knob ────────────────────────────────────────────────────────────────

fn knob(editor: &FxEditor) -> El<'_> {
    let middle = editor.neutral() == Neutral::Middle;
    let amount = editor.amount();
    let mut big = Dial::new(editor.knob, if amount < 0.0 { LEFT } else { RIGHT }, Msg::Turn);
    big.origin = if middle { 0.5 } else { 0.0 };
    big.on_reset = Some(Msg::Turn(big.origin));
    let position = if editor.knob.max(big.origin) - editor.knob.min(big.origin) <= NEUTRAL_ZONE {
        "neutral, off".to_string()
    } else {
        format!("{} {:.0} %", if amount < 0.0 { "left" } else { "right" }, amount.abs() * 100.0)
    };
    let dial = column![text("Knob").size(sz(11.0)).color(DIM), big.view(74.0), text(position).size(sz(11.0)).color(TEXT)].spacing(3).align_x(Alignment::Center);

    let mut layers = row![text("Dials set").size(sz(11.0)).color(DIM), choice("effect values", editor.layer == Layer::Base, TEXT, Msg::Layer(Layer::Base))].spacing(4).align_y(Alignment::Center);
    if middle {
        layers = layers.push(choice("end of left half", editor.layer == Layer::Left, LEFT, Msg::Layer(Layer::Left)));
    }
    layers = layers.push(choice(if middle { "end of right half" } else { "end of the knob" }, editor.layer == Layer::Right, RIGHT, Msg::Layer(Layer::Right)));
    layers = layers.push(choice("envelope follower", editor.layer == Layer::Audio, AUDIO, Msg::Layer(Layer::Audio)));

    let focus: El = match editor.focus.and_then(|(e, p)| Some((p, editor.def(e)?.1))) {
        Some((param, kind)) => about(editor, param, kind),
        None => text("Choose a value to see what it does and to type it in.").size(sz(11.0)).color(DIM).into(),
    };
    let left = column![layers, focus].spacing(8).width(Length::Fixed(530.0));
    container(row![dial, left, mappings(editor)].spacing(16)).padding(10).width(Length::Fill).height(Length::Fixed(190.0)).style(|_| panel(WELL, EDGE)).into()
}

/// Name, help and exact value of the chosen parameter
fn about<'a>(editor: &'a FxEditor, param: Option<usize>, kind: &'static EffectKind) -> El<'a> {
    let spec = param.map(|p| &kind.params[p]);
    let (name, help) = spec.map_or(("Dry/wet", "How much of the effect is heard, 0 to 1"), |s| (s.name, s.help));
    let range = match spec {
        Some(s) if matches!(s.kind, Kind::Linear | Kind::Log | Kind::Signed) => format!("{} to {} {}", s.min, s.max, s.unit),
        Some(s) if s.kind == Kind::Time => "1x follows the chain, 1/4 is beats, 120ms is fixed".into(),
        _ => String::new(),
    };
    column![
        text(format!("{}: {name}", kind.name)).size(sz(12.0)).color(TEXT),
        text(help).size(sz(11.0)).color(DIM),
        row![
            text_input("", &editor.typed).on_input(Msg::Type).on_submit(Msg::Enter).size(sz(12.0)).padding(4).width(Length::Fixed(90.0)),
            text(range).size(sz(10.0)).color(DIM),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(4)
    .into()
}

/// What the chosen half or the envelope follower moves
fn mappings(editor: &FxEditor) -> El<'_> {
    let Some(source) = editor.layer.source() else {
        return container(text("In neutral the chain is off. Turn the knob to hear it.\nChoose a half, then turn dials to where that half should take them.\nChoose envelope follower, then turn dials to where the loudest moments should take them.\nRings show the ways: orange for left, blue for right, green for the music.").size(sz(11.0)).color(DIM))
            .center_y(Length::Fill)
            .width(Length::Fill)
            .into();
    };
    let (color, empty) = match source {
        Source::Left => (LEFT, "This half does nothing yet. Turn a dial of an effect."),
        Source::Right => (RIGHT, "This half does nothing yet. Turn a dial of an effect."),
        Source::Audio => (AUDIO, "The music moves nothing yet. Turn a dial of an effect to where the loudest moments should take it.\nIt moves by that way from wherever the knob has it."),
    };
    let list = editor.chain.moves(source);
    if list.is_empty() {
        return container(text(empty).size(sz(11.0)).color(DIM)).center_y(Length::Fill).width(Length::Fill).into();
    }
    let wide = |t: &'static str, w: f32| text(t).size(sz(9.0)).color(DIM).width(Length::Fixed(w));
    let head = row![wide("moves", 120.0), wide(if source == Source::Audio { "quiet" } else { "start" }, 92.0), wide(if source == Source::Audio { "loud" } else { "end" }, 82.0), wide("curve: early to late", 100.0), wide("part of the way", 150.0)].spacing(8);
    let rows = list.iter().enumerate().filter_map(|(i, m)| {
        let (effect, param) = editor.mapped(i)?;
        let end = |v: &Value, which: End| {
            row![
                Dial::new(editor.unit(effect, param, v), color, move |u| Msg::MapValue(i, which, u)).view(22.0),
                text(editor.show(effect, param, v)).size(sz(10.0)).color(TEXT),
            ]
            .spacing(3)
            .align_y(Alignment::Center)
        };
        let start: El = match &m.from {
            Some(from) => row![end(from, End::From), small("x", Some(Msg::MapOwnStart(i)))].spacing(2).align_y(Alignment::Center).into(),
            None => small("as set", Some(Msg::MapOwnStart(i))).into(),
        };
        let line = row![
            button(text(&m.set).size(sz(11.0)).color(TEXT)).padding(0).width(Length::Fixed(120.0)).style(button::text).on_press(Msg::Focus(effect, param)),
            container(start).width(Length::Fixed(92.0)),
            container(end(&m.to, End::To)).width(Length::Fixed(82.0)),
            slider(-1.0..=1.0f32, m.curve, move |c| Msg::MapCurve(i, c)).step(0.05f32).width(Length::Fixed(100.0)),
            slider(0.0..=1.0f32, m.range[0], move |r| Msg::MapRange(i, 0, r)).step(0.05f32).width(Length::Fixed(71.0)),
            slider(0.0..=1.0f32, m.range[1], move |r| Msg::MapRange(i, 1, r)).step(0.05f32).width(Length::Fixed(71.0)),
            small("x", Some(Msg::MapRemove(i))),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        Some(line.into())
    });
    column![head, scrollable(column(rows).spacing(3).padding(iced::Padding::default().right(10))).height(Length::Fill)].spacing(4).width(Length::Fill).into()
}
