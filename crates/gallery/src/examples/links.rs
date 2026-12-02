//! Each kind of link, from one source to three targets. The radial kinds grow from the middle of their cell.

use std::f64::consts::TAU;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Circle, Frame, Label, Margin, Point, Stroke, chart,
    shape::{self, Link, link},
};

const KINDS: [(&str, Link); 8] = [
    ("Horizontal", Link::Horizontal),
    ("Vertical", Link::Vertical),
    ("Radial", Link::Radial),
    ("Line", Link::Line),
    ("Curve { bend: 0.2 }", Link::Curve { bend: 0.2 }),
    (
        "StepHorizontal { at: 0.5 }",
        Link::StepHorizontal { at: 0.5 },
    ),
    ("StepVertical { at: 0.5 }", Link::StepVertical { at: 0.5 }),
    ("StepRadial", Link::StepRadial),
];
const COLUMNS: usize = 4;
const ROWS: usize = 2;

struct LinksExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| LinksExample).into()
}

/// Draws each edge with `kind`, then a dot on every end.
fn tree(frame: &mut Frame<'_>, kind: Link, edges: &[(Point, Point)]) {
    let (blue, orange) = (frame.theme().palette[0], frame.theme().palette[2]);
    for &(source, target) in edges {
        frame.stroke(link(source, target, kind), Stroke::new(blue).width(1.5));
    }
    for &(source, target) in edges {
        frame.fill(Circle::new(source, 4.0), orange);
        frame.fill(Circle::new(target, 4.0), blue);
    }
}

impl Render for LinksExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let (width, height) = (frame.width() / COLUMNS as f64, frame.height() / ROWS as f64);
            for (index, (name, kind)) in KINDS.into_iter().enumerate() {
                let (column, row) = ((index % COLUMNS) as f64, (index / COLUMNS) as f64);
                let mut cell = frame.inset(Margin {
                    top: row * height + 44.0,
                    right: (COLUMNS as f64 - 1.0 - column) * width + 24.0,
                    bottom: (ROWS as f64 - 1.0 - row) * height + 20.0,
                    left: column * width + 24.0,
                });
                let (right, bottom) = (cell.width(), cell.height());
                cell.draw(Label::new(name).at((right / 2.0, -22.0)).centered());
                let thirds = [0.0, 0.5, 1.0];
                match kind {
                    Link::Radial | Link::StepRadial => {
                        let outer = right.min(bottom) / 2.0;
                        let branch = |turn: f64| shape::polar(turn * TAU, outer * 0.45);
                        let leaf = |turn: f64| shape::polar(turn * TAU, outer);
                        let mut edges = Vec::new();
                        for turn in [0.0, 1.0 / 3.0, 2.0 / 3.0] {
                            edges.push((Point::ORIGIN, branch(turn)));
                            edges.push((branch(turn), leaf(turn - 0.09)));
                            edges.push((branch(turn), leaf(turn + 0.09)));
                        }
                        tree(&mut cell.translated(cell.center()), kind, &edges);
                    }
                    Link::Vertical | Link::StepVertical { .. } => {
                        let source = Point::new(right / 2.0, 0.0);
                        let edges = thirds.map(|share| (source, Point::new(share * right, bottom)));
                        tree(&mut cell, kind, &edges);
                    }
                    _ => {
                        let source = Point::new(0.0, bottom / 2.0);
                        let edges = thirds.map(|share| (source, Point::new(right, share * bottom)));
                        tree(&mut cell, kind, &edges);
                    }
                }
            }
        })
    }
}
