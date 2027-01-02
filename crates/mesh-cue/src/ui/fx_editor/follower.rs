//! Panel of the envelope follower: what it hears, which range it has
//! learned, and how far it moves its dials

use std::collections::VecDeque;

use iced::widget::canvas::{self, Canvas, Frame, Path, Stroke, Text};
use iced::widget::{column, container, row, text, Row};
use iced::{mouse, Alignment, Color, Element, Length, Pixels, Point, Rectangle, Renderer, Size, Theme};
use mesh_core::fx::follower::FollowerPoint;
use mesh_core::fx::StemName;
use mesh_widgets::sz;

use super::dial::Dial;
use super::state::{cut_unit, speed_unit, FxEditor, FxEditorMessage as Msg};
use super::view::{choice, panel, AUDIO, DIM, EDGE, GRID, TEXT, WELL};

/// Points that fit into the picture, 5 seconds
pub const HISTORY: usize = 940;

pub fn view<'a>(editor: &'a FxEditor, colors: [Color; 4]) -> Element<'a, Msg> {
    let def = &editor.chain.follower;
    let now = editor.trace.back().copied();
    let note = |t: String| text(t).size(sz(10.0)).color(DIM);
    let learned = match now {
        Some(p) => column![
            note(format!("learned range {:.0} to {:.0} dB", p.low, p.high)),
            note(format!("attack {:.0} ms, release {:.0} ms", p.attack_ms, p.release_ms)),
        ],
        None => column![note("Play the track, it learns threshold,".into()), note("range, attack and release itself".into())],
    };
    let about = column![
        text("Envelope follower").size(sz(12.0)).color(AUDIO),
        note("Louder music moves dials further".into()),
        learned.spacing(1),
    ]
    .spacing(4)
    .width(Length::Fixed(190.0));

    let picture = Canvas::new(Trace { points: &editor.trace }).width(Length::Fill).height(Length::Fixed(104.0));

    // Without a choice it hears all stems of the chain
    let hears = |s: StemName| if def.stems.is_empty() { editor.chain.parts.iter().any(|p| p.has(s as usize)) } else { def.stems.contains(&s) };
    let stems = StemName::ALL.into_iter().map(|s| choice(s.name(), hears(s), colors[s as usize], Msg::FollowerStem(s)));
    let dial = |name: &'static str, unit: f32, value: String, message: fn(f32) -> Msg, reset: f32| {
        let mut dial = Dial::new(unit, AUDIO, message);
        dial.on_reset = Some(message(reset));
        column![text(name).size(sz(9.0)).color(DIM), dial.view(30.0), text(value).size(sz(9.0)).color(TEXT)].spacing(1).align_x(Alignment::Center).width(Length::Fixed(64.0))
    };
    let settings = column![
        row![text("hears").size(sz(10.0)).color(DIM), Row::with_children(stems).spacing(3)].spacing(6).align_y(Alignment::Center),
        row![
            dial("above", cut_unit(def.low_cut), format!("{:.0} Hz", def.low_cut), Msg::FollowerLow, cut_unit(120.0)),
            dial("below", cut_unit(def.high_cut), format!("{:.0} Hz", def.high_cut), Msg::FollowerHigh, 1.0),
            dial("speed", speed_unit(def.speed), format!("{:.2}x", def.speed), Msg::FollowerSpeed, 0.5),
        ]
        .spacing(6),
    ]
    .spacing(6);
    container(row![about, picture, settings].spacing(14).align_y(Alignment::Center)).padding(8).width(Length::Fill).style(|_| panel(WELL, EDGE)).into()
}

struct Trace<'a> {
    points: &'a VecDeque<FollowerPoint>,
}

impl canvas::Program<Msg> for Trace<'_> {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let (w, h) = (bounds.width, bounds.height);
        // Levels on top, what comes out below
        let top = (0.0, h * 0.54);
        let bottom = (h * 0.60, h - 1.0);
        let y = |(from, to): (f32, f32), v: f32| to - v.clamp(0.0, 1.0) * (to - from);
        let rule = |frame: &mut Frame, at: f32, color: Color| frame.stroke(&Path::line(Point::new(0.0, at), Point::new(w, at)), Stroke::default().with_color(color).with_width(1.0));
        for v in [0.0, 0.5, 1.0] {
            rule(&mut frame, y(bottom, v), GRID);
        }
        let Some(last) = self.points.back() else { return vec![frame.into_geometry()] };

        // The learned range keeps its place, the music moves around it
        let range = (last.high - last.low).max(1.0);
        let scale = |db: f32| (db - (last.low - 0.8 * range)) / (2.2 * range);
        let (high, low) = (y(top, scale(last.high)), y(top, scale(last.low)));
        frame.fill_rectangle(Point::new(0.0, high), Size::new(w, low - high), Color { a: 0.10, ..AUDIO });
        let mut names = Vec::new();
        for (at, db) in [(high, last.high), (low, last.low)] {
            rule(&mut frame, at, Color { a: 0.35, ..AUDIO });
            names.push((at, format!("{db:.0} dB")));
        }

        let x = |i: usize| w - 8.0 - (self.points.len() - 1 - i) as f32 * (w - 8.0) / HISTORY as f32;
        let line = |value: &dyn Fn(&FollowerPoint) -> f32| {
            Path::new(|p| self.points.iter().enumerate().for_each(|(i, v)| if i == 0 { p.move_to(Point::new(x(i), value(v))) } else { p.line_to(Point::new(x(i), value(v))) }))
        };
        let area = |value: &dyn Fn(&FollowerPoint) -> f32, floor: f32| {
            Path::new(|p| {
                p.move_to(Point::new(x(0), floor));
                self.points.iter().enumerate().for_each(|(i, v)| p.line_to(Point::new(x(i), value(v))));
                p.line_to(Point::new(x(self.points.len() - 1), floor));
                p.close();
            })
        };
        let input = |p: &FollowerPoint| y(top, scale(p.input));
        let level = |p: &FollowerPoint| y(top, scale(p.level));
        let out = |p: &FollowerPoint| y(bottom, p.out);
        frame.fill(&area(&input, top.1), Color { a: 0.16, ..TEXT });
        frame.stroke(&line(&level), Stroke::default().with_color(Color { a: 0.75, ..TEXT }).with_width(1.2));
        frame.fill(&area(&out, bottom.1), Color { a: 0.22, ..AUDIO });
        frame.stroke(&line(&out), Stroke::default().with_color(AUDIO).with_width(1.8));
        for (at, name) in names {
            frame.fill_rectangle(Point::new(0.0, at - 6.0), Size::new(34.0, 12.0), Color { a: 0.8, ..WELL });
            frame.fill_text(Text { content: name, position: Point::new(3.0, at - 6.0), color: AUDIO, size: Pixels(9.0), ..Text::default() });
        }
        let end = Point::new(w - 8.0, out(last));
        frame.fill(&Path::circle(end, 6.0), Color { a: 0.25, ..AUDIO });
        frame.fill(&Path::circle(end, 3.2), AUDIO);
        vec![frame.into_geometry()]
    }
}
