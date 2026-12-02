//! A scatter plot to move around in: scroll or pinch to zoom about the pointer, drag to pan.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{Circle, Margin, axis, chart, grid, scale, zoom::Transform};

use crate::data::clustered_points;

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

struct ZoomExample {
    points: Rc<[(f64, f64)]>,
    zoom: Transform,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| ZoomExample {
        points: clustered_points(300),
        zoom: Transform::IDENTITY,
    })
    .into()
}

impl Render for ZoomExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (points, zoom) = (self.points.clone(), self.zoom);
        let on_zoom = cx.listener(|this, next: &Transform, _, cx| {
            if (0.5..=40.0).contains(&next.scale) {
                this.zoom = *next;
                cx.notify();
            }
        });
        let dots = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let whole_x = scale::Linear::new(points.iter().map(|point| point.0), plot.x_range());
            let whole_y = scale::Linear::new(points.iter().map(|point| point.1), plot.y_range());
            let (left, right) = zoom.rescale_x(&whole_x.nice());
            let (bottom, top) = zoom.rescale_y(&whole_y.nice());
            let x = scale::Linear::new([left, right], plot.x_range());
            let y = scale::Linear::new([bottom, top], plot.y_range());
            let blue = plot.theme().palette[0];

            plot.draw(grid::rows(&y));
            plot.draw(grid::columns(&x));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));
            let mut inside = plot.clipped();
            for point in points.iter() {
                inside.fill(
                    Circle::new((x.at(point.0), y.at(point.1)), 3.0),
                    blue.opacity(0.6),
                );
            }
            plot.on_zoom(zoom, on_zoom);
        });
        let status = format!("Zoom {:.1}x. Scroll to zoom, drag to pan.", self.zoom.scale);
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(div().px_4().pt_3().text_sm().child(status))
            .child(dots.flex_1())
    }
}
