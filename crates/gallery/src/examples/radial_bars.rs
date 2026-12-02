//! Letter frequencies as bars around a circle: a band scale for the angle and a radial scale for the length.

use std::f64::consts::TAU;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Label, Point, chart, format::Format, scale, shape};

use crate::data::LETTER_FREQUENCIES;

/// The angle left free on each side of twelve o'clock, for the ring labels.
const GAP: f64 = 0.16;

struct RadialBarsExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| RadialBarsExample).into()
}

impl Render for RadialBarsExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let outer = (frame.width().min(frame.height()) / 2.0 - 28.0).max(0.0);
            let inner = outer * 0.3;
            let mut wheel = frame.translated(frame.center());
            let letters = LETTER_FREQUENCIES.iter().map(|(letter, _)| *letter);
            let angle = scale::Band::new(letters, (GAP, TAU - GAP)).padding(0.15);
            let frequencies = LETTER_FREQUENCIES.iter().map(|(_, frequency)| *frequency);
            let radius = scale::Radial::new(frequencies, (inner, outer))
                .including(0.0)
                .nice();
            let (blue, grid, axis) = (
                wheel.theme().palette[0],
                wheel.theme().grid,
                wheel.theme().axis,
            );
            let percent: Format = ".0%".parse().expect("a valid specifier");

            let rings = radius.ticks(4);
            for ring in &rings {
                wheel.stroke(Circle::new(Point::ORIGIN, ring.position), grid);
            }
            for (letter, frequency) in LETTER_FREQUENCIES {
                let start = angle.at(letter);
                let bar = shape::Sector::new(
                    inner,
                    radius.at(frequency),
                    start,
                    start + angle.bandwidth(),
                );
                wheel.fill(bar.corner_radius(2.0).path(), blue);
                let name = Label::new(letter).centered();
                wheel.draw(name.at(shape::polar(angle.center(letter), outer + 12.0)));
            }
            for ring in rings.into_iter().skip(1) {
                let share = Label::new(percent.text(ring.value)).size(10.0).color(axis);
                wheel.draw(share.at((0.0, -ring.position)).centered());
            }
        })
    }
}
