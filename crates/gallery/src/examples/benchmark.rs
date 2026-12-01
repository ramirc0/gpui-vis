//! A line through 100,000 points with a crosshair, to show what a redraw costs.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Curve, Line, Margin, axis, chart, grid, scale, shape};

use crate::data::random_walk;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 56.0,
};

struct BenchmarkExample {
    walk: Rc<[f64]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| BenchmarkExample {
        walk: random_walk(100_000),
    })
    .into()
}

impl Render for BenchmarkExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let walk = self.walk.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let last = (walk.len() - 1) as f64;
            let x = scale::Linear::new([0.0, last], plot.x_range());
            let y = scale::Linear::new(walk.iter().copied(), plot.y_range()).nice();
            let blue = plot.theme().palette[0];
            let steps = walk
                .iter()
                .enumerate()
                .map(|(step, value)| (x.at(step as f64), y.at(*value)));

            plot.draw(grid::rows(&y));
            plot.stroke(shape::line(steps, Curve::Linear), blue);
            plot.draw(axis::bottom(&x).title("Step"));
            plot.draw(axis::left(&y));

            if let Some(pointer) = plot.pointer() {
                let step = x.invert(pointer.x).round().clamp(0.0, last);
                let (px, py) = (x.at(step), y.at(walk[step as usize]));
                plot.stroke(Line::new((px, 0.0), (px, plot.height())), plot.theme().axis);
                plot.fill(Circle::new((px, py), 4.0), blue);
                plot.tooltip((px, py), format!("step {step}  {:.1}", walk[step as usize]));
            }
        })
    }
}
