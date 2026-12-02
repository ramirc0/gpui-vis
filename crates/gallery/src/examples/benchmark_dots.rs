//! A scatter plot of 1,000,000 dots or more, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The dots are one image. A pointer move draws the same image. A zoom or a pan asks for a new
//! image, which is made off the main thread. Until it is there, the page stretches the last one
//! over an image of all the dots, so no part of the plot is bare.
//!
//! The heat scatter page colors each dot by how dense the points are around it.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Circle, Margin, Point, Raster, Theme, axis, chart, grid, nearest_point, palette,
    raster::{Coverage, Painting, bgra},
    scale,
    stats::Density2d,
    zoom::Transform,
};

use crate::{
    data::{clustered_points, roessler_attractor},
    zooming::{Refining, View, bare, carried},
};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

struct BenchmarkDotsExample {
    data: Data,
    zoom: Transform,
    refining: Refining<Built>,
    /// The dots as last drawn.
    drawn: Rc<RefCell<Option<Drawn>>>,
    /// An image of all the dots, for the parts of the plot that the last image does not reach.
    whole: Rc<RefCell<Option<Raster>>>,
}

/// What an image is made from. A clone shares the points.
#[derive(Clone)]
struct Data {
    points: Arc<[(f64, f64)]>,
    /// The least and greatest x, then y, found once because the points are many.
    extent: ((f64, f64), (f64, f64)),
    look: Look,
}

/// How the dots are filled, in the bytes of an image.
#[derive(Clone)]
enum Look {
    /// One color. Dots that overlap darken.
    Plain([u8; 4]),
    /// A color per point, by the density around it. Later dots cover earlier ones.
    Heat(Arc<[[u8; 4]]>),
}

/// The view an image was made for, where each point lies in it, and the image's pixels. It is made on any thread.
type Built = (View, Vec<Point>, Painting);

/// The dots as last drawn.
#[derive(Clone)]
struct Drawn {
    view: View,
    dots: Rc<[Point]>,
    raster: Raster,
}

/// Opens the page with two loose clusters.
pub fn open(cx: &mut App) -> AnyView {
    opened(clustered_points(1_000_000), plain(0.15), cx)
}

/// Opens the page with 5,000,000 points of the Rössler attractor, the example of jupyter-scatter.
pub fn open_roessler(cx: &mut App) -> AnyView {
    opened(roessler_attractor(5_000_000), plain(0.02), cx)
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
    let color = |density: &f64| {
        bgra(palette::spectral(
            1.0 - (density - least) / (greatest - least),
        ))
    };
    let colors = densities.iter().map(color).collect();
    opened(points, Look::Heat(colors), cx)
}

/// Returns the look of dots in the theme's first color, each this opaque.
fn plain(opacity: f32) -> Look {
    Look::Plain(bgra(Theme::default().palette[0].opacity(opacity)))
}

fn opened(points: Rc<[(f64, f64)]>, look: Look, cx: &mut App) -> AnyView {
    let widened = |extent: (f64, f64), value: f64| (extent.0.min(value), extent.1.max(value));
    let nothing = (f64::INFINITY, f64::NEG_INFINITY);
    let extent = points.iter().fold((nothing, nothing), |(x, y), point| {
        (widened(x, point.0), widened(y, point.1))
    });
    let example = BenchmarkDotsExample {
        data: Data {
            points: points.iter().copied().collect(),
            extent,
            look,
        },
        zoom: Transform::IDENTITY,
        refining: Refining::default(),
        drawn: Rc::default(),
        whole: Rc::default(),
    };
    cx.new(|_| example).into()
}

impl Data {
    /// Returns the x and y scales of a plot of `size` under `zoom`.
    fn scales(&self, zoom: Transform, size: (f64, f64)) -> (scale::Linear, scale::Linear) {
        let ((left, right), (bottom, top)) = self.extent;
        let (across, down) = ((0.0, size.0), (size.1, 0.0));
        let whole_x = scale::Linear::new([left, right], across).nice();
        let whole_y = scale::Linear::new([bottom, top], down).nice();
        let (left, right) = zoom.rescale_x(&whole_x);
        let (bottom, top) = zoom.rescale_y(&whole_y);
        (
            scale::Linear::new([left, right], across),
            scale::Linear::new([bottom, top], down),
        )
    }

    /// Returns where each point lies in `view` and the pixels of the dots there.
    fn painted(&self, view: View) -> Built {
        let (x, y) = self.scales(view.zoom, view.size);
        let place = |point: &(f64, f64)| Point::new(x.at(point.0), y.at(point.1));
        let dots: Vec<Point> = self.points.iter().map(place).collect();
        let (columns, rows) = (view.pixels(view.size.0), view.pixels(view.size.1));
        let in_pixels = |dot: &Point| (dot.to_vec2() * view.scale_factor).to_point();
        let centers = dots.iter().map(in_pixels);
        let radius = radius(view.zoom) * view.scale_factor;
        let painting = match &self.look {
            Look::Plain(color) => {
                let mut coverage = Coverage::new(columns, rows);
                coverage.add_discs(centers, radius);
                coverage.painted(*color)
            }
            Look::Heat(colors) => {
                let mut painting = Painting::new(columns, rows);
                painting.add_discs(centers.zip(colors.iter().copied()), radius);
                painting
            }
        };
        (view, dots, painting)
    }
}

/// Returns the radius of a dot. Dots grow as the view closes in, up to a size that is easy to point at.
fn radius(zoom: Transform) -> f64 {
    (0.75 * zoom.scale.sqrt()).clamp(0.75, 3.0)
}

impl Render for BenchmarkDotsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (data, zoom) = (self.data.clone(), self.zoom);
        let shown = self.drawn.borrow().as_ref().map(|drawn| drawn.view);
        if let Some(view) = self.refining.view(zoom) {
            let data = data.clone();
            let build = move || data.painted(view);
            self.refining
                .aim(view, shown, cx, |page| &mut page.refining, build);
        }
        let (seen, built) = (self.refining.seen(), self.refining.built());
        let (drawn, whole) = (self.drawn.clone(), self.whole.clone());
        let on_zoom = cx.listener(|this, next: &Transform, _, cx| {
            if (0.5..=400.0).contains(&next.scale) {
                this.zoom = *next;
                cx.notify();
            }
        });
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let size = (plot.width(), plot.height());
            let view = View {
                zoom,
                size,
                scale_factor: plot.scale_factor(),
            };
            seen.set(Some((size, view.scale_factor)));
            let (x, y) = data.scales(zoom, size);
            let orange = plot.theme().palette[2];

            plot.draw(grid::rows(&y));
            plot.draw(grid::columns(&x));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));

            // The first frame has nothing to stretch, so it waits for its image.
            let first = || drawn.borrow().is_none().then(|| data.painted(view));
            let fresh = built.take().or_else(first);
            if let Some((view, dots, painting)) = fresh {
                let raster = plot.rasterized(painting);
                if view.zoom == Transform::IDENTITY {
                    whole.replace(Some(raster.clone()));
                }
                drawn.replace(Some(Drawn {
                    view,
                    dots: dots.into(),
                    raster,
                }));
            }
            let Some(Drawn {
                view: made,
                dots,
                raster,
            }) = drawn.borrow().clone()
            else {
                return;
            };
            plot.on_zoom(zoom, on_zoom);
            if made != view {
                let covered = carried(made.zoom, zoom, size);
                if let Some(whole) = whole.borrow().as_ref() {
                    let all = carried(Transform::IDENTITY, zoom, size);
                    for strip in bare(size, covered) {
                        let margin = Margin {
                            top: strip.y0,
                            right: size.0 - strip.x1,
                            bottom: size.1 - strip.y1,
                            left: strip.x0,
                        };
                        let mut part = plot.inset(margin);
                        part.clipped()
                            .draw(whole.stretched_over(all - strip.origin().to_vec2()));
                    }
                }
                plot.clipped().draw(raster.stretched_over(covered));
                return;
            }
            plot.draw(&raster);
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&dots, pointer, 40.0))
                .filter(|&index| {
                    (0.0..=size.0).contains(&dots[index].x)
                        && (0.0..=size.1).contains(&dots[index].y)
                });
            if let Some(index) = hovered {
                plot.fill(
                    Circle::new(dots[index], radius(zoom).max(2.0) * 2.0),
                    orange,
                );
                let (x, y) = data.points[index];
                plot.tooltip(dots[index], format!("x {x:.2}  y {y:.2}"));
            }
        })
    }
}
