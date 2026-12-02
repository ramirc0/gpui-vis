//! A scatter plot. The dot nearest the pointer grows and shows its values in a tooltip.
//!
//! The page with 10,000 dots also zooms with the wheel or a pinch and pans with a drag.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Margin, axis, chart, grid, nearest_point, scale, zoom::Transform};

use crate::data::clustered_points;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

struct DotsExample {
    points: Rc<[(f64, f64)]>,
    radius: f64,
    /// `None` on the page that does not zoom.
    zoom: Option<Transform>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| DotsExample {
        points: clustered_points(300),
        radius: 3.0,
        zoom: None,
    })
    .into()
}

/// Opens the page with 10,000 dots, to show what a redraw costs. This page zooms and pans.
pub fn open_many(cx: &mut App) -> AnyView {
    cx.new(|_| DotsExample {
        points: clustered_points(10_000),
        radius: 1.5,
        zoom: Some(Transform::IDENTITY),
    })
    .into()
}

impl Render for DotsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (points, radius, zoom) = (self.points.clone(), self.radius, self.zoom);
        let on_zoom = cx.listener(|this, next: &Transform, _, cx| {
            if (0.5..=40.0).contains(&next.scale) {
                this.zoom = Some(*next);
                cx.notify();
            }
        });
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let whole_x = scale::Linear::new(points.iter().map(|point| point.0), plot.x_range());
            let whole_y = scale::Linear::new(points.iter().map(|point| point.1), plot.y_range());
            let shown = zoom.unwrap_or(Transform::IDENTITY);
            let (left, right) = shown.rescale_x(&whole_x.nice());
            let (bottom, top) = shown.rescale_y(&whole_y.nice());
            let x = scale::Linear::new([left, right], plot.x_range());
            let y = scale::Linear::new([bottom, top], plot.y_range());
            let dots: Vec<_> = points
                .iter()
                .map(|point| (x.at(point.0), y.at(point.1)))
                .collect();
            let (width, height) = (plot.width(), plot.height());
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&dots, pointer, 40.0))
                .filter(|&index| {
                    let (x, y) = dots[index];
                    (0.0..=width).contains(&x) && (0.0..=height).contains(&y)
                });
            let (blue, orange) = (plot.theme().palette[0], plot.theme().palette[2]);

            plot.draw(grid::rows(&y));
            plot.draw(grid::columns(&x));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));
            let mut inside = match zoom {
                Some(_) => plot.clipped(),
                None => plot.inset(Margin::default()),
            };
            for (index, &dot) in dots.iter().enumerate() {
                if hovered != Some(index) {
                    inside.fill(Circle::new(dot, radius), blue.opacity(0.6));
                }
            }
            if let Some(index) = hovered {
                plot.fill(Circle::new(dots[index], radius * 2.0), orange);
                let (x, y) = points[index];
                plot.tooltip(dots[index], format!("x {x:.2}  y {y:.2}"));
            }
            if let Some(zoom) = zoom {
                plot.on_zoom(zoom, on_zoom);
            }
        })
    }
}
