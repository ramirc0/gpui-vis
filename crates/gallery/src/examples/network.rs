//! A network of acquaintances at fixed places. The person nearest the pointer keeps their ties bright.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Label, Line, Margin, Point, Stroke, chart, nearest_point, scale};

use crate::data::{Acquaintances, acquaintances};

const MARGIN: Margin = Margin {
    top: 32.0,
    right: 48.0,
    bottom: 32.0,
    left: 48.0,
};

struct NetworkExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| NetworkExample).into()
}

impl Render for NetworkExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let Acquaintances { people, ties } = acquaintances();
            let mut plot = frame.inset(MARGIN);
            let (palette, text, axis, surface) = (
                plot.theme().palette.clone(),
                plot.theme().text,
                plot.theme().axis,
                plot.theme().surface,
            );
            let x = scale::Linear::new([0.0, 1.0], plot.x_range());
            let y = scale::Linear::new([0.0, 1.0], (0.0, plot.height()));
            let places: Vec<Point> = people
                .iter()
                .map(|(_, place)| Point::new(x.at(place.0), y.at(place.1)))
                .collect();
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&places, pointer, 40.0));
            let knows = |a: usize, b: usize| ties.contains(&(a, b)) || ties.contains(&(b, a));

            for &(a, b) in &ties {
                let is_lit = hovered.is_some_and(|person| person == a || person == b);
                let stroke = if is_lit {
                    Stroke::new(palette[2]).width(2.5)
                } else {
                    Stroke::new(axis.opacity(0.6)).width(1.5)
                };
                plot.stroke(Line::new(places[a], places[b]), stroke);
            }
            for (person, (name, _)) in people.iter().enumerate() {
                let degree = (0..people.len())
                    .filter(|&other| knows(person, other))
                    .count();
                let radius = 5.0 + 1.5 * degree as f64;
                let is_lit = hovered.is_none_or(|lit| lit == person || knows(lit, person));
                let color = if hovered == Some(person) {
                    palette[2]
                } else {
                    palette[0]
                };
                let disc = Circle::new(places[person], radius);
                // A faded disc would let its ties show through.
                plot.fill(disc, surface);
                plot.fill(disc, color.opacity(if is_lit { 1.0 } else { 0.3 }));
                let name = Label::new(*name).color(text.opacity(if is_lit { 1.0 } else { 0.4 }));
                plot.draw(name.at(places[person] + (0.0, -radius - 9.0)).centered());
            }
            if let Some(person) = hovered {
                let friends = (0..people.len())
                    .filter(|&other| knows(person, other))
                    .count();
                let tip = format!("{} knows {friends} people", people[person].0);
                plot.tooltip(places[person], tip);
            }
        })
    }
}
