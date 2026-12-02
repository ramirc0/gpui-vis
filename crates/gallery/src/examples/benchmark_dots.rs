//! A scatter plot of 1,000,000 dots or more, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The dots are one image. A pointer move draws the same image. A zoom or a pan asks for a new
//! image, which is made off the main thread, as are the points when the page opens. Until an
//! image is there, the page stretches the last one. See `zooming` for drafts and full images.
//!
//! The heat scatter page colors each dot by how dense the points are around it.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Task, Window};
use gpui_vis::{
    Circle, Label, Margin, Point, PointGrid, Raster, Rect, Theme, axis, chart, grid, nearest_point,
    palette,
    raster::{Coverage, Painting, bgra},
    scale,
    stats::Density2d,
    zoom::Transform,
};

use crate::{
    data::{clustered_points, roessler_attractor},
    zooming::{Refining, View, draw_carried},
};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

struct BenchmarkDotsExample {
    /// `None` until the points are made.
    data: Option<Data>,
    /// Makes the points off the main thread.
    _making: Task<()>,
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
    /// The points by place, so that an image takes only the ones in view.
    grid: Arc<PointGrid>,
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

/// The view an image was made for, the points in it, and the image's pixels. It is made on any thread.
type Built = (View, InView, Painting);

/// The points an image shows.
struct InView {
    /// Which points they are, ascending.
    indices: Vec<usize>,
    /// Where each lies in the plot.
    dots: Vec<Point>,
}

/// The dots as last drawn.
#[derive(Clone)]
struct Drawn {
    view: View,
    points: Rc<InView>,
    raster: Raster,
}

/// Opens the page with two loose clusters.
pub fn open(cx: &mut App) -> AnyView {
    opened(|| Data::of(&clustered_points(1_000_000), plain(0.15)), cx)
}

/// Opens the page with 5,000,000 points of the Rössler attractor, the example of jupyter-scatter.
pub fn open_roessler(cx: &mut App) -> AnyView {
    opened(|| Data::of(&roessler_attractor(5_000_000), plain(0.02)), cx)
}

/// Opens the page as a heat scatter: each dot takes the color of the density around it.
///
/// The density is that of R's `MASS::kde2d` on 256 by 256 nodes, blended
/// between the nodes, with a reversed Spectral ramp from the least to the
/// greatest density of a point.
pub fn open_heat(cx: &mut App) -> AnyView {
    opened(
        || {
            let points = clustered_points(1_000_000);
            let density = Density2d::new(points.iter().copied(), 256);
            let around = |point: &(f64, f64)| {
                let density = density.as_ref();
                density.map_or(0.0, |density| density.interpolated(*point))
            };
            let densities: Vec<f64> = points.iter().map(around).collect();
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
            Data::of(&points, Look::Heat(densities.iter().map(color).collect()))
        },
        cx,
    )
}

/// Returns the look of dots in the theme's first color, each this opaque.
fn plain(opacity: f32) -> Look {
    Look::Plain(bgra(Theme::default().palette[0].opacity(opacity)))
}

/// Opens a page that shows what `make` returns, once it has run off the main thread.
fn opened(make: fn() -> Data, cx: &mut App) -> AnyView {
    cx.new(|cx| BenchmarkDotsExample {
        data: None,
        _making: cx.spawn(async move |page, cx| {
            let data = cx.background_executor().spawn(async move { make() }).await;
            page.update(cx, |page: &mut BenchmarkDotsExample, cx| {
                page.data = Some(data);
                cx.notify();
            })
            .ok();
        }),
        zoom: Transform::IDENTITY,
        refining: Refining::default(),
        drawn: Rc::default(),
        whole: Rc::default(),
    })
    .into()
}

impl Data {
    fn of(points: &[(f64, f64)], look: Look) -> Self {
        let widened = |extent: (f64, f64), value: f64| (extent.0.min(value), extent.1.max(value));
        let nothing = (f64::INFINITY, f64::NEG_INFINITY);
        let extent = points.iter().fold((nothing, nothing), |(x, y), point| {
            (widened(x, point.0), widened(y, point.1))
        });
        Self {
            points: points.into(),
            grid: Arc::new(PointGrid::new(points.iter().copied(), 256)),
            extent,
            look,
        }
    }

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

    /// Returns the points that `view` shows and the pixels of their dots.
    fn painted(&self, view: View) -> Built {
        let (x, y) = self.scales(view.zoom, view.size);
        // A dot whose center lies just past the image still reaches into it.
        let reach = radius(view.zoom);
        let shown = view.extent().inflate(reach, reach);
        let value = |across: f64, down: f64| Point::new(x.invert(across), y.invert(down));
        let area = Rect::from_points(value(shown.x0, shown.y0), value(shown.x1, shown.y1));
        let indices = self.grid.indices_near(area);
        let place = |index: &usize| {
            let point = self.points[*index];
            Point::new(x.at(point.0), y.at(point.1))
        };
        let dots: Vec<Point> = indices.iter().map(place).collect();
        let (columns, rows) = view.pixels();
        let centers = dots.iter().map(|dot| view.in_pixels(*dot));
        let radius = radius(view.zoom) * view.pixels_per_unit();
        let painting = match &self.look {
            Look::Plain(color) => {
                let mut coverage = Coverage::new(columns, rows);
                coverage.add_discs(centers, radius);
                coverage.painted(*color)
            }
            Look::Heat(colors) => {
                let mut painting = Painting::new(columns, rows);
                let colors = indices.iter().map(|index| colors[*index]);
                painting.add_discs(centers.zip(colors), radius);
                painting.finished()
            }
        };
        (view, InView { indices, dots }, painting)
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
        if let (Some(data), Some(view)) = (data.clone(), self.refining.next(zoom, shown)) {
            let build = move || data.painted(view);
            self.refining
                .aim(view, cx, |page| &mut page.refining, build);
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
            let Some(data) = &data else {
                plot.draw(Label::new("Making the points").at(plot.center()).centered());
                return;
            };
            let size = (plot.width(), plot.height());
            let view = View {
                zoom,
                size,
                scale_factor: plot.scale_factor(),
                draft: false,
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
            if let Some((made, points, painting)) = built.take().or_else(first) {
                let raster = plot.rasterized(painting);
                if made
                    == (View {
                        zoom: Transform::IDENTITY,
                        ..view
                    })
                {
                    whole.replace(Some(raster.clone()));
                }
                drawn.replace(Some(Drawn {
                    view: made,
                    points: Rc::new(points),
                    raster,
                }));
            }
            let Some(Drawn {
                view: made,
                points,
                raster,
            }) = drawn.borrow().clone()
            else {
                return;
            };
            draw_carried(&mut plot, &raster, &made, zoom, whole.borrow().as_ref());
            plot.on_zoom(zoom, on_zoom);
            if !made.shows_what(&view) {
                return;
            }
            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest_point(&points.dots, pointer, 40.0))
                .filter(|&nearest| {
                    let dot = points.dots[nearest];
                    (0.0..=size.0).contains(&dot.x) && (0.0..=size.1).contains(&dot.y)
                });
            if let Some(nearest) = hovered {
                let dot = points.dots[nearest];
                plot.fill(Circle::new(dot, radius(zoom).max(2.0) * 2.0), orange);
                let (x, y) = data.points[points.indices[nearest]];
                plot.tooltip(dot, format!("x {x:.2}  y {y:.2}"));
            }
        })
    }
}
