//! A scatter plot of 1,000,000 dots or more, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The dots are one image. A pointer move draws the same image. While a zoom or a pan lasts, the page
//! stretches the image it has, and it makes a sharp one when the view rests.
//!
//! The heat scatter page colors each dot by how dense the points are around it.

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyView, App, AppContext, Context, Hsla, IntoElement, Render, Task, Window};
use gpui_vis::{
    Circle, Margin, Point, Raster, axis, chart, grid, nearest_point, palette, scale,
    stats::Density2d, zoom::Transform,
};

use crate::{
    data::{clustered_points, roessler_attractor},
    zooming::{after_rest, carried},
};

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
    look: Look,
    zoom: Transform,
    /// Whether the view has held still since the zoom last changed.
    rested: bool,
    rest: Option<Task<()>>,
    drawn: Rc<RefCell<Option<Drawn>>>,
}

/// How the dots are filled.
#[derive(Clone)]
enum Look {
    /// One color, this opaque. Dots that overlap darken.
    Plain(f32),
    /// A color per point, by the density around it. Later dots cover earlier ones.
    Heat(Rc<[Hsla]>),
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

/// Opens the page with two loose clusters.
pub fn open(cx: &mut App) -> AnyView {
    opened(clustered_points(1_000_000), Look::Plain(0.15), cx)
}

/// Opens the page with 5,000,000 points of the Rössler attractor, the example of jupyter-scatter.
pub fn open_roessler(cx: &mut App) -> AnyView {
    opened(roessler_attractor(5_000_000), Look::Plain(0.02), cx)
}

/// Opens the page as a heat scatter: each dot takes the color of the density at its place.
///
/// The recipe is that of R's `MASS::kde2d` on 256 by 256 nodes, with a
/// reversed Spectral ramp from the least to the greatest density of a point.
pub fn open_heat(cx: &mut App) -> AnyView {
    let points = clustered_points(1_000_000);
    let density = Density2d::new(points.iter().copied(), 256);
    let at = |point: &(f64, f64)| density.as_ref().map_or(0.0, |density| density.at(*point));
    let densities: Vec<f64> = points.iter().map(at).collect();
    let (least, greatest) = densities
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(least, greatest), density| {
            (least.min(*density), greatest.max(*density))
        });
    let color = |density: &f64| palette::spectral(1.0 - (density - least) / (greatest - least));
    let colors = densities.iter().map(color).collect();
    opened(points, Look::Heat(colors), cx)
}

fn opened(points: Rc<[(f64, f64)]>, look: Look, cx: &mut App) -> AnyView {
    let widened = |extent: (f64, f64), value: f64| (extent.0.min(value), extent.1.max(value));
    let nothing = (f64::INFINITY, f64::NEG_INFINITY);
    let extent = points.iter().fold((nothing, nothing), |(x, y), point| {
        (widened(x, point.0), widened(y, point.1))
    });
    let example = BenchmarkDotsExample {
        points,
        extent,
        look,
        zoom: Transform::IDENTITY,
        rested: true,
        rest: None,
        drawn: Rc::default(),
    };
    cx.new(|_| example).into()
}

impl Render for BenchmarkDotsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (points, extent, zoom) = (self.points.clone(), self.extent, self.zoom);
        let (look, rested, drawn) = (self.look.clone(), self.rested, self.drawn.clone());
        let on_zoom = cx.listener(|this, next: &Transform, _, cx| {
            if (0.5..=400.0).contains(&next.scale) {
                this.zoom = *next;
                this.rested = false;
                this.rest = Some(after_rest(cx, |this: &mut Self| this.rested = true));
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
            let size = (plot.width(), plot.height());

            plot.draw(grid::rows(&y));
            plot.draw(grid::columns(&x));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));

            let kept = drawn
                .borrow()
                .clone()
                .filter(|kept| kept.made_for.1 == size);
            if let Some(kept) = kept
                .as_ref()
                .filter(|kept| kept.made_for.0 != zoom && !rested)
            {
                let area = carried(kept.made_for.0, zoom, size);
                plot.clipped().draw(kept.raster.stretched_over(area));
                plot.on_zoom(zoom, on_zoom);
                return;
            }
            let Drawn { dots, raster, .. } = kept
                .filter(|kept| kept.made_for.0 == zoom)
                .unwrap_or_else(|| {
                    let place = |point: &(f64, f64)| Point::new(x.at(point.0), y.at(point.1));
                    let dots: Rc<[Point]> = points.iter().map(place).collect();
                    let centers = dots.iter().copied();
                    let raster = match &look {
                        Look::Plain(opacity) => {
                            plot.rasterized_dots(centers, radius, blue.opacity(*opacity))
                        }
                        Look::Heat(colors) => plot
                            .rasterized_colored_dots(centers.zip(colors.iter().copied()), radius),
                    };
                    let made = Drawn {
                        made_for: (zoom, size),
                        dots,
                        raster,
                    };
                    drawn.replace(Some(made.clone()));
                    made
                });
            plot.draw(&raster);
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&dots, pointer, 40.0))
                .filter(|&index| {
                    (0.0..=size.0).contains(&dots[index].x)
                        && (0.0..=size.1).contains(&dots[index].y)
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
