//! A scatter plot of 1,000,000 dots, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The dots are one image, made again only when the zoom or the size changes. A pointer move draws the same image.

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Circle, Margin, Point, Raster, axis, chart, grid, nearest_point, scale, zoom::Transform,
};

use crate::data::clustered_points;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

struct BenchmarkDotsExample {
    points: Rc<[(f64, f64)]>,
    /// The least and greatest x, then y, found once because the points are many.
    extent: ((f64, f64), (f64, f64)),
    zoom: Transform,
    drawn: Rc<RefCell<Option<Drawn>>>,
}

/// The dots as last drawn.
#[derive(Clone)]
struct Drawn {
    /// The zoom and the plot size the rest was made for.
    made_for: (Transform, (f64, f64)),
    /// Where each point is in the plot.
    dots: Rc<[Point]>,
    raster: Raster,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let points = clustered_points(1_000_000);
    let widened = |extent: (f64, f64), value: f64| (extent.0.min(value), extent.1.max(value));
    let nothing = (f64::INFINITY, f64::NEG_INFINITY);
    let extent = points.iter().fold((nothing, nothing), |(x, y), point| {
        (widened(x, point.0), widened(y, point.1))
    });
    let example = BenchmarkDotsExample {
        points,
        extent,
        zoom: Transform::IDENTITY,
        drawn: Rc::default(),
    };
    cx.new(|_| example).into()
}

impl Render for BenchmarkDotsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (points, extent, zoom) = (self.points.clone(), self.extent, self.zoom);
        let drawn = self.drawn.clone();
        let on_zoom = cx.listener(|this, next: &Transform, _, cx| {
            if (0.5..=400.0).contains(&next.scale) {
                this.zoom = *next;
                cx.notify();
            }
        });
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let ((left, right), (bottom, top)) = extent;
            let whole_x = scale::Linear::new([left, right], plot.x_range()).nice();
            let whole_y = scale::Linear::new([bottom, top], plot.y_range()).nice();
            let (left, right) = zoom.rescale_x(&whole_x);
            let (bottom, top) = zoom.rescale_y(&whole_y);
            let x = scale::Linear::new([left, right], plot.x_range());
            let y = scale::Linear::new([bottom, top], plot.y_range());
            let (blue, orange) = (plot.theme().palette[0], plot.theme().palette[2]);
            // Dots grow as the view closes in, up to a size that is easy to point at.
            let radius = (0.75 * zoom.scale.sqrt()).clamp(0.75, 3.0);

            let made_for = (zoom, (plot.width(), plot.height()));
            let kept = drawn.borrow().clone();
            let Drawn { dots, raster, .. } = kept
                .filter(|drawn| drawn.made_for == made_for)
                .unwrap_or_else(|| {
                    let place = |point: &(f64, f64)| Point::new(x.at(point.0), y.at(point.1));
                    let dots: Rc<[Point]> = points.iter().map(place).collect();
                    let raster =
                        plot.rasterized_dots(dots.iter().copied(), radius, blue.opacity(0.15));
                    let made = Drawn {
                        made_for,
                        dots,
                        raster,
                    };
                    drawn.replace(Some(made.clone()));
                    made
                });

            plot.draw(grid::rows(&y));
            plot.draw(grid::columns(&x));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));
            plot.draw(&raster);
            let (width, height) = (plot.width(), plot.height());
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&dots, pointer, 40.0))
                .filter(|&index| {
                    (0.0..=width).contains(&dots[index].x)
                        && (0.0..=height).contains(&dots[index].y)
                });
            if let Some(index) = hovered {
                plot.fill(Circle::new(dots[index], radius.max(2.0) * 2.0), orange);
                let (x, y) = points[index];
                plot.tooltip(dots[index], format!("x {x:.2}  y {y:.2}"));
            }
            plot.on_zoom(zoom, on_zoom);
        })
    }
}
