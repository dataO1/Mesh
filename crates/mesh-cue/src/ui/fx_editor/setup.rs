//! Which chain belongs to which knob, and how knobs work

use iced::widget::{column, container, pick_list, row, text, Space};
use iced::{Alignment, Element, Length};
use mesh_core::fx::{Mode, Neutral, KNOBS};
use mesh_widgets::sz;

use super::state::{FxEditor, FxEditorMessage as Msg};
use super::view::{choice, panel, DIM, RIGHT, TEXT};

/// An entry of a list of chains
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pick {
    file: Option<String>,
    title: String,
}

impl std::fmt::Display for Pick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.title)
    }
}

pub fn view(editor: &FxEditor) -> Element<'_, Msg> {
    let s = &editor.settings;
    let title = |t| text(t).size(sz(14.0)).color(TEXT);
    let hint = |t| text(t).size(sz(11.0)).color(DIM);
    let mode = column![
        title("Mode of the player"),
        hint("Global: four chains for everything you hear, one per FX knob. Per deck: each deck has its own chain and knob."),
        row![
            choice("Global", s.mode == Mode::Global, RIGHT, Msg::Mode(Mode::Global)),
            choice("Per deck", s.mode == Mode::Deck, RIGHT, Msg::Mode(Mode::Deck)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(6);
    let chains = row![list(editor, "Global chains", "Knob", Mode::Global), list(editor, "Chains per deck", "Deck", Mode::Deck)].spacing(12);

    let mut knobs = column![
        title("Neutral point of the knobs"),
        hint("Where a knob does nothing. Middle is for knobs that snap in the middle: each half has its own effect. At zero only the right half of a chain is used."),
        row![
            text("All knobs").size(sz(12.0)).color(TEXT).width(Length::Fixed(80.0)),
            choice("middle", s.neutral == Neutral::Middle, RIGHT, Msg::NeutralAll(Neutral::Middle)),
            choice("zero", s.neutral == Neutral::Zero, RIGHT, Msg::NeutralAll(Neutral::Zero)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(6);
    for knob in 0..KNOBS {
        let own = s.knobs[knob];
        knobs = knobs.push(
            row![
                text(format!("Knob {}", knob + 1)).size(sz(12.0)).color(DIM).width(Length::Fixed(80.0)),
                choice("as above", own.is_none(), TEXT, Msg::NeutralOne(knob, None)),
                choice("middle", own == Some(Neutral::Middle), RIGHT, Msg::NeutralOne(knob, Some(Neutral::Middle))),
                choice("zero", own == Some(Neutral::Zero), RIGHT, Msg::NeutralOne(knob, Some(Neutral::Zero))),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }
    column![
        mode,
        chains,
        container(knobs).padding(12).width(Length::Fill).style(|_| panel(super::view::WELL, super::view::TRACK)),
        Space::new().height(Length::Fill),
        hint("Saved at once. The next USB export takes all of this to the stick."),
    ]
    .spacing(16)
    .height(Length::Fill)
    .into()
}

fn list<'a>(editor: &'a FxEditor, title: &'a str, place: &'a str, mode: Mode) -> Element<'a, Msg> {
    let none = Pick { file: None, title: "No FX".into() };
    let options: Vec<Pick> = std::iter::once(none.clone()).chain(editor.files.iter().map(|e| Pick { file: Some(e.file.clone()), title: e.title.clone() })).collect();
    let mut all = column![text(title).size(sz(14.0)).color(TEXT)].spacing(6);
    for (knob, chosen) in editor.settings.chains(mode).iter().enumerate() {
        let now = options.iter().find(|o| o.file == *chosen).cloned().unwrap_or_else(|| Pick { file: chosen.clone(), title: format!("{} (missing)", chosen.as_deref().unwrap_or("")) });
        all = all.push(
            row![
                text(format!("{place} {}", knob + 1)).size(sz(12.0)).color(DIM).width(Length::Fixed(60.0)),
                pick_list(options.clone(), Some(now), move |p: Pick| Msg::Assign(mode, knob, p.file)).text_size(sz(12.0)).width(Length::Fixed(240.0)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }
    container(all).padding(12).width(Length::Fill).style(|_| panel(super::view::WELL, super::view::TRACK)).into()
}
