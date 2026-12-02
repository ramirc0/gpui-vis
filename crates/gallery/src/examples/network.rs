//! Zachary's karate club at fixed places, colored by the side each member took when the club split. The member nearest the pointer keeps their ties bright.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Label, Line, Margin, Point, Stroke, chart, nearest_point, scale};

use crate::data::{Club, Faction, karate_club};

const MARGIN: Margin = Margin {
    top: 32.0,
    right: 48.0,
    bottom: 32.0,
    left: 48.0,
};
const SIDES: [(Faction, &str); 2] = [
    (Faction::Instructor, "Stayed with the instructor"),
    (Faction::Officer, "Left with the officer"),
];

struct NetworkExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| NetworkExample).into()
}

impl Render for NetworkExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let Club { members, ties } = karate_club();
            let mut plot = frame.inset(MARGIN);
            let (palette, text, axis, surface) = (
                plot.theme().palette.clone(),
                plot.theme().text,
                plot.theme().axis,
                plot.theme().surface,
            );
            let color_of = |faction: Faction| match faction {
                Faction::Instructor => palette[0],
                Faction::Officer => palette[1],
            };
            let x = scale::Linear::new([0.0, 1.0], plot.x_range());
            let y = scale::Linear::new([0.0, 1.0], (0.0, plot.height()));
            let places: Vec<Point> = members
                .iter()
                .map(|(place, _)| Point::new(x.at(place.0), y.at(place.1)))
                .collect();
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&places, pointer, 30.0));
            let knows = |a: usize, b: usize| ties.contains(&(a, b)) || ties.contains(&(b, a));
            let ties_of = |member: usize| {
                let others = 0..members.len();
                others.filter(|&other| knows(member, other)).count()
            };

            for &(a, b) in &ties {
                let is_lit = hovered.is_some_and(|member| member == a || member == b);
                let stroke = if is_lit {
                    Stroke::new(text).width(2.0)
                } else {
                    let faded = if hovered.is_some() { 0.25 } else { 0.6 };
                    Stroke::new(axis.opacity(faded)).width(1.0)
                };
                plot.stroke(Line::new(places[a], places[b]), stroke);
            }
            for (member, (_, faction)) in members.iter().enumerate() {
                let radius = 4.0 + 0.8 * ties_of(member) as f64;
                let is_lit = hovered.is_none_or(|lit| lit == member || knows(lit, member));
                let disc = Circle::new(places[member], radius);
                // A faded disc would let its ties show through.
                plot.fill(disc, surface);
                plot.fill(
                    disc,
                    color_of(*faction).opacity(if is_lit { 1.0 } else { 0.3 }),
                );
                let number = Label::new((member + 1).to_string())
                    .size(11.0)
                    .color(text.opacity(if is_lit { 1.0 } else { 0.4 }));
                plot.draw(number.at(places[member] + (0.0, -radius - 8.0)).centered());
            }
            for (row, (faction, side)) in SIDES.into_iter().enumerate() {
                let at = Point::new(0.0, plot.height() - 22.0 * (1 - row) as f64);
                plot.fill(Circle::new(at, 5.0), color_of(faction));
                plot.draw(Label::new(side).at(at + (10.0, 0.0)));
            }
            if let Some(member) = hovered {
                let tip = format!("Member {} has {} ties", member + 1, ties_of(member));
                plot.tooltip(places[member], tip);
            }
        })
    }
}
