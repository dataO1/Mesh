//! Draws what an effect does, with the audio that runs through it

use iced::widget::canvas::{self, Canvas, Frame, Path, Stroke, Text};
use iced::{mouse, Color, Element, Length, Pixels, Point, Rectangle, Renderer, Size, Theme};
use mesh_core::fx::picture::Picture;

use super::state::{FxEditorMessage, Shown};
use super::view::{DIM, GRID, TEXT, WELL};

struct View<'a> {
    shown: &'a Shown,
    /// Before and after, for the selected effect
    spectrum: Option<&'a [(f32, f32, f32)]>,
    color: Color,
    on: bool,
}

pub fn view<'a>(shown: &'a Shown, spectrum: Option<&'a [(f32, f32, f32)]>, color: Color, on: bool, width: f32, height: f32) -> Element<'a, FxEditorMessage> {
    Canvas::new(View { shown, spectrum, color, on }).width(Length::Fixed(width)).height(Length::Fixed(height)).into()
}

/// Maps values to the picture
struct Plot {
    size: Size,
}

impl Plot {
    fn hz(&self, hz: f32) -> f32 {
        (hz.max(1.0) / 20.0).ln() / 1_000f32.ln() * self.size.width
    }

    fn y(&self, v: f32, low: f32, high: f32) -> f32 {
        (1.0 - (v - low) / (high - low)).clamp(0.0, 1.0) * (self.size.height - 2.0) + 1.0
    }

    fn line(&self, points: impl Iterator<Item = Point>) -> Path {
        Path::new(|p| {
            for (i, at) in points.enumerate() {
                if i == 0 { p.move_to(at) } else { p.line_to(at) }
            }
        })
    }

    /// Closed down to `floor`
    fn area(&self, points: &[Point], floor: f32) -> Path {
        Path::new(|p| {
            let (Some(first), Some(last)) = (points.first(), points.last()) else { return };
            p.move_to(Point::new(first.x, floor));
            points.iter().for_each(|at| p.line_to(*at));
            p.line_to(Point::new(last.x, floor));
            p.close();
        })
    }
}

fn faint(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

fn stroke(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default().with_color(color).with_width(width)
}

fn label(frame: &mut Frame, text: String, at: Point, right: bool) {
    frame.fill_text(Text {
        content: text,
        position: at,
        color: DIM,
        size: Pixels(9.0),
        align_x: if right { iced::widget::text::Alignment::Right } else { iced::widget::text::Alignment::Left },
        ..Text::default()
    });
}

impl canvas::Program<FxEditorMessage> for View<'_> {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let color = if self.on { self.color } else { DIM };
        let picture = self.shown.cache.draw(renderer, bounds.size(), |frame| {
            let plot = Plot { size: bounds.size() };
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), WELL);
            if let Some(levels) = self.spectrum {
                spectrum(frame, &plot, levels, color);
            }
            if let Some(picture) = &self.shown.picture {
                draw(frame, &plot, picture, color);
            }
        });
        vec![picture]
    }
}

fn spectrum(frame: &mut Frame, plot: &Plot, levels: &[(f32, f32, f32)], color: Color) {
    let points = |after: bool| -> Vec<Point> { levels.iter().map(|(hz, a, b)| Point::new(plot.hz(*hz), plot.y(if after { *b } else { *a }, -72.0, 6.0))).collect() };
    frame.fill(&plot.area(&points(false), plot.size.height), faint(TEXT, 0.10));
    frame.fill(&plot.area(&points(true), plot.size.height), faint(color, 0.22));
}

fn grid_hz(frame: &mut Frame, plot: &Plot) {
    for (hz, name) in [(100.0, "100"), (1_000.0, "1k"), (10_000.0, "10k")] {
        let x = plot.hz(hz);
        frame.stroke(&Path::line(Point::new(x, 0.0), Point::new(x, plot.size.height)), stroke(GRID, 1.0));
        label(frame, name.into(), Point::new(x + 2.0, plot.size.height - 12.0), false);
    }
}

fn draw(frame: &mut Frame, plot: &Plot, picture: &Picture, color: Color) {
    let Size { width: w, height: h } = plot.size;
    let across = |y: f32| Path::line(Point::new(0.0, y), Point::new(w, y));
    match picture {
        Picture::Response { left, right, range_db: (low, high) } => {
            grid_hz(frame, plot);
            if *low < 0.0 && *high > 0.0 {
                frame.stroke(&across(plot.y(0.0, *low, *high)), stroke(GRID, 1.0));
            }
            let curve = |points: &[(f32, f32)]| plot.line(points.iter().map(|(hz, db)| Point::new(plot.hz(*hz), plot.y(*db, *low, *high))));
            if !right.is_empty() {
                frame.stroke(&curve(right), stroke(faint(color, 0.5), 1.5));
            }
            frame.stroke(&curve(left), stroke(color, 2.0));
        }
        Picture::LevelCurve { curve, input_db, reduction_db } => {
            let (low, high) = (-60.0, 0.0);
            let x = |db: f32| ((db - low) / (high - low)).clamp(0.0, 1.0) * w;
            frame.stroke(&Path::line(Point::new(0.0, h), Point::new(w, 0.0)), stroke(GRID, 1.0));
            frame.stroke(&plot.line(curve.iter().map(|(i, o)| Point::new(x(*i), plot.y(*o, low, high)))), stroke(color, 2.0));
            if *input_db > low {
                let out = curve.iter().min_by(|a, b| (a.0 - input_db).abs().total_cmp(&(b.0 - input_db).abs())).map_or(low, |c| c.1);
                frame.fill(&Path::circle(Point::new(x(*input_db), plot.y(out, low, high)), 3.5), TEXT);
            }
            // Gain change as a bar from the top right
            let bar = (reduction_db.abs() / 24.0).min(1.0) * h;
            frame.fill_rectangle(Point::new(w - 6.0, 0.0), Size::new(6.0, bar), faint(color, 0.8));
            label(frame, format!("{reduction_db:.1} dB"), Point::new(w - 9.0, 3.0), true);
        }
        Picture::WaveCurve { curve, peak } => {
            let at = |x: f32, y: f32| Point::new((x + 1.0) / 2.0 * w, plot.y(y, -1.1, 1.1));
            frame.stroke(&across(h / 2.0), stroke(GRID, 1.0));
            frame.stroke(&Path::line(Point::new(w / 2.0, 0.0), Point::new(w / 2.0, h)), stroke(GRID, 1.0));
            let (x0, x1) = (at(-peak.min(1.0), 0.0).x, at(peak.min(1.0), 0.0).x);
            frame.fill_rectangle(Point::new(x0, 0.0), Size::new((x1 - x0).max(0.0), h), faint(TEXT, 0.07));
            frame.stroke(&plot.line(curve.iter().map(|(x, y)| at(*x, *y))), stroke(color, 2.0));
        }
        Picture::Echoes { taps, seconds, beat_seconds } => {
            let seconds = seconds.max(0.01);
            let mut beat = 0.0;
            // Not more lines than can be told apart
            let step = beat_seconds.max(seconds / 32.0);
            while beat < seconds {
                let x = beat / seconds * w;
                frame.stroke(&Path::line(Point::new(x, 0.0), Point::new(x, h)), stroke(GRID, 1.0));
                beat += step;
            }
            frame.stroke(&across(h / 2.0), stroke(GRID, 1.0));
            for t in taps.iter().filter(|t| t.seconds <= seconds) {
                // Left goes up, right down
                let x = t.seconds / seconds * (w - 4.0) + 2.0;
                let (up, down) = ((1.0 - t.side).min(1.0), (1.0 + t.side).min(1.0));
                let size = t.level.clamp(0.0, 1.0) * (h / 2.0 - 4.0);
                frame.stroke(&Path::line(Point::new(x, h / 2.0 - size * up), Point::new(x, h / 2.0 + size * down)), stroke(faint(color, 0.35 + 0.65 * t.level.clamp(0.0, 1.0)), 3.0));
            }
            label(frame, "L".into(), Point::new(3.0, 3.0), false);
            label(frame, "R".into(), Point::new(3.0, h - 12.0), false);
        }
        Picture::Decay { curve, seconds } => {
            let seconds = seconds.max(0.01);
            let points: Vec<Point> = curve.iter().map(|(t, db)| Point::new(t / seconds * w, plot.y(*db, -60.0, 0.0))).collect();
            frame.fill(&plot.area(&points, h), faint(color, 0.25));
            frame.stroke(&plot.line(points.iter().copied()), stroke(color, 2.0));
            label(frame, format!("{seconds:.1} s"), Point::new(w - 3.0, 3.0), true);
        }
        Picture::Cycle { left, right, now } => {
            frame.stroke(&across(h / 2.0), stroke(GRID, 1.0));
            let high = left.iter().chain(right).fold(1.0f32, |m, v| m.max(v.abs()));
            let low = if left.iter().chain(right).all(|v| *v >= 0.0) { 0.0 } else { -high };
            let curve = |c: &[f32]| {
                let last = (c.len().max(2) - 1) as f32;
                plot.line(c.iter().enumerate().map(|(i, v)| Point::new(i as f32 / last * w, plot.y(*v, low, high))))
            };
            if !right.is_empty() {
                frame.stroke(&curve(right), stroke(faint(color, 0.5), 1.5));
            }
            frame.stroke(&curve(left), stroke(color, 2.0));
            let x = now.rem_euclid(1.0) * w;
            frame.stroke(&Path::line(Point::new(x, 0.0), Point::new(x, h)), stroke(TEXT, 1.0));
        }
        Picture::Bands(bands) => {
            grid_hz(frame, plot);
            for b in bands {
                let (x0, x1) = (plot.hz(b.low_hz.max(20.0)), plot.hz(b.high_hz.min(20_000.0)));
                let level = plot.y(b.level_db, -60.0, 6.0);
                frame.fill_rectangle(Point::new(x0 + 1.0, level), Size::new((x1 - x0 - 2.0).max(0.0), h - level), faint(TEXT, 0.13));
                // Gain change from the middle line
                let gain = plot.y(b.gain_db, -24.0, 24.0);
                let (top, size) = (gain.min(h / 2.0), (gain - h / 2.0).abs().max(1.5));
                frame.fill_rectangle(Point::new(x0 + 1.0, top), Size::new((x1 - x0 - 2.0).max(0.0), size), faint(color, 0.8));
                label(frame, format!("{:+.1}", b.gain_db), Point::new(x0 + 4.0, 3.0), false);
            }
        }
        Picture::Grains { grains, origin, seconds } => {
            let x = |at: f32| (1.0 - at) * w;
            for g in grains {
                let size = (g.length * w).max(3.0);
                // Higher pitch sits higher
                let y = plot.y(g.pitch, -26.0, 26.0) - 4.0;
                frame.fill_rectangle(Point::new(x(g.at), y), Size::new(size, 8.0), faint(color, 0.2 + 0.8 * g.level.clamp(0.0, 1.0)));
            }
            frame.stroke(&across(h / 2.0), stroke(GRID, 1.0));
            let now = x(*origin).clamp(1.0, w - 1.0);
            frame.stroke(&Path::line(Point::new(now, 0.0), Point::new(now, h)), stroke(TEXT, 1.0));
            label(frame, format!("-{seconds:.1} s"), Point::new(3.0, h - 12.0), false);
        }
        Picture::Field { width, pan, mono_below } => {
            let center = Point::new(w / 2.0 * (1.0 + 0.8 * pan), h - 8.0);
            let reach = h - 18.0;
            let spread = (width / 2.0).clamp(0.0, 1.0) * 1.25;
            let edge = |a: f32| Point::new(center.x + reach * a.sin(), center.y - reach * a.cos());
            let fan = Path::new(|p| {
                p.move_to(center);
                (0..=16).for_each(|i| p.line_to(edge(-spread + 2.0 * spread * i as f32 / 16.0)));
                p.close();
            });
            frame.fill(&fan, faint(color, 0.3));
            frame.stroke(&fan, stroke(color, 1.5));
            label(frame, "L".into(), Point::new(3.0, 3.0), false);
            label(frame, "R".into(), Point::new(w - 3.0, 3.0), true);
            if *mono_below > 20.5 {
                label(frame, format!("mono below {mono_below:.0} Hz"), Point::new(3.0, h - 12.0), false);
            }
        }
    }
}
