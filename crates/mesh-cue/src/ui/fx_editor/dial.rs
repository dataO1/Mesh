//! Dial for one value: the value, where each knob half takes it, and where
//! it is now. Drag up and down, with Shift for fine steps. Double-click or
//! right-click puts it back.

use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, path::Arc, Canvas, Event, Path, Stroke};
use iced::{keyboard, mouse, Color, Element, Length, Point, Radians, Rectangle, Renderer, Theme};

use super::view::{AUDIO, DIM, LEFT, RIGHT, TEXT, TRACK};

/// Way in pixels from one end to the other
const TRAVEL: f32 = 180.0;
/// Opening at the bottom, as part of the circle
const GAP: f32 = 0.25;

pub struct Dial<'a, M> {
    /// 0 to 1
    pub value: f32,
    /// Where the arc of the value begins
    pub origin: f32,
    pub color: Color,
    /// Ways of the left half, the right half and the envelope follower: from, to
    pub ways: [Option<(f32, f32)>; 3],
    /// Where the value is now
    pub now: Option<f32>,
    pub focused: bool,
    pub on_change: Box<dyn Fn(f32) -> M + 'a>,
    pub on_reset: Option<M>,
}

impl<'a, M: Clone + 'a> Dial<'a, M> {
    pub fn new(value: f32, color: Color, on_change: impl Fn(f32) -> M + 'a) -> Self {
        Self { value, origin: 0.0, color, ways: [None; 3], now: None, focused: false, on_change: Box::new(on_change), on_reset: None }
    }

    pub fn view(self, size: f32) -> Element<'a, M> {
        Canvas::new(self).width(Length::Fixed(size)).height(Length::Fixed(size)).into()
    }
}

#[derive(Default)]
pub struct Interaction {
    /// Pointer height and exact value while dragging
    drag: Option<(f32, f32)>,
    clicked: Option<Instant>,
    fine: bool,
}

fn angle(unit: f32) -> Radians {
    Radians(TAU * (0.25 + GAP / 2.0 + unit.clamp(0.0, 1.0) * (1.0 - GAP)))
}

impl<M: Clone> canvas::Program<M> for Dial<'_, M> {
    type State = Interaction;

    fn update(&self, state: &mut Interaction, event: &Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<canvas::Action<M>> {
        let reset = || self.on_reset.clone().map(|m| canvas::Action::publish(m).and_capture());
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => {
                state.fine = m.shift();
                None
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let at = cursor.position_over(bounds)?;
                if state.clicked.take().is_some_and(|t| t.elapsed() < Duration::from_millis(300)) {
                    return reset();
                }
                state.clicked = Some(Instant::now());
                state.drag = Some((at.y, self.value));
                Some(canvas::Action::capture())
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) if cursor.is_over(bounds) => reset(),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.drag.take()?;
                Some(canvas::Action::capture())
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let (y, value) = state.drag?;
                let way = if state.fine { 8.0 * TRAVEL } else { TRAVEL };
                let value = (value + (y - position.y) / way).clamp(0.0, 1.0);
                state.drag = Some((position.y, value));
                Some(canvas::Action::publish((self.on_change)(value)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(&self, state: &Interaction, renderer: &Renderer, _: &Theme, bounds: Rectangle, cursor: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let outer = bounds.width.min(bounds.height) / 2.0 - 1.5;
        let arc = |radius: f32, from: f32, to: f32| {
            let (a, b) = if from <= to { (from, to) } else { (to, from) };
            Path::new(|p| p.arc(Arc { center, radius, start_angle: angle(a), end_angle: angle(b) }))
        };
        let line = |color: Color, width: f32| Stroke::default().with_color(color).with_width(width).with_line_cap(canvas::LineCap::Round);
        let at = |unit: f32, radius: f32| {
            let a = angle(unit).0;
            Point::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        };

        let inner = outer - 4.0;
        frame.stroke(&arc(inner, 0.0, 1.0), line(TRACK, 3.0));
        if (self.value - self.origin).abs() > 0.002 {
            frame.stroke(&arc(inner, self.origin, self.value), line(self.color, 3.0));
        }
        // Ways of the two halves around the dial, that of the music inside
        for (way, color, radius) in [(self.ways[0], LEFT, outer), (self.ways[1], RIGHT, outer), (self.ways[2], AUDIO, inner - 3.8)] {
            if let Some((from, to)) = way {
                frame.stroke(&arc(radius, from, to), line(Color { a: 0.85, ..color }, 1.8));
                frame.fill(&Path::circle(at(to, radius), 2.0), color);
            }
        }
        let bright = state.drag.is_some() || self.focused || cursor.is_over(bounds);
        frame.stroke(&Path::line(at(self.value, inner * 0.35), at(self.value, inner - 3.0)), line(if bright { TEXT } else { DIM }, 2.0));
        if let Some(now) = self.now {
            frame.fill(&Path::circle(at(now, inner), 2.6), TEXT);
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, state: &Interaction, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        if state.drag.is_some() {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }
}
