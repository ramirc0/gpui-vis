//! A scatter plot of 1,000,000 dots or more, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The dots are one image. A pointer move draws the same image. A zoom or a pan asks for a new
//! image, which is made off the main thread, as are the points when the page opens. Until an
//! image is there, the page stretches the last one. See `zooming` for drafts and full images.
//! The hovered dot is looked up among the points near the pointer, whatever the image shows.
//!
//! The heat scatter page colors each dot by how dense the points are around it.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Mutex},
};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Task, Window};
use gpui_vis::{
    Circle, Label, Margin, Point, PointGrid, Rect, Theme, axis, chart, grid, nearest_point,
    palette,
    raster::{Coverage, Levels, Painting, bgra},
    scale,
    stats::Density2d,
    zoom::PlaneZoom,
};

use crate::{
    data::{clustered_points, roessler_attractor},
    zooming::{Marks, OnZoom, Refining, Shown, View, on_zoom_by_axis},
};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

/// How far from the pointer a dot may lie and be the hovered one.
const HOVER_REACH: f64 = 40.0;

struct BenchmarkDotsExample {
    /// `None` until the points are made.
    data: Option<Data>,
    /// Makes the points off the main thread.
    _making: Task<()>,
    zoom: PlaneZoom,
    refining: Refining<Built>,
    /// The images of the dots.
    shown: Rc<RefCell<Shown>>,
}

/// What an image is made from. A clone shares the points.
#[derive(Clone)]
struct Data {
    points: Arc<[(f64, f64)]>,
    /// The points by place, so that hover takes only the ones near the pointer.
    grid: Arc<PointGrid>,
    /// The least and greatest x, then y, found once because the points are many.
    extent: ((f64, f64), (f64, f64)),
    look: Look,
}

/// How the dots are filled, in the bytes of an image.
#[derive(Clone)]
enum Look {
    /// One color. Dots that overlap darken.
    Plain {
        color: [u8; 4],
        /// Each point counts once. A dot that stands for a crowd counts as often as the crowd is large.
        dots: Arc<Levels<f32>>,
        /// The counts of the last image, kept for their memory. Fresh memory for a
        /// window of counts costs more than painting the dots into it.
        counts: Arc<Mutex<Coverage>>,
    },
    /// A color per point, by the density around it. A dot covers the ones below it in the plot.
    Heat(Arc<Levels<[u8; 4]>>),
}

/// The view an image was made for and the image's pixels. It is made on any thread.
type Built = (View, Painting);

/// Opens the page with two loose clusters.
pub fn open(cx: &mut App) -> AnyView {
    opened(|| Data::plain(&clustered_points(1_000_000), 0.15), cx)
}

/// Opens the page with 5,000,000 points of the Rössler attractor, the example of jupyter-scatter.
pub fn open_roessler(cx: &mut App) -> AnyView {
    opened(|| Data::plain(&roessler_attractor(5_000_000), 0.02), cx)
}

/// Opens the page with 20,000,000 points in two loose clusters.
///
/// So many are painted through levels of detail: where dots cover a spot
/// many times over, one dot stands for the crowd.
pub fn open_crowd(cx: &mut App) -> AnyView {
    opened(|| Data::plain(&clustered_points(20_000_000), 0.01), cx)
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
            let dots = points.iter().copied().zip(densities.iter().map(color));
            Data::of(&points, Look::Heat(Arc::new(Levels::new(dots, mean_color))))
        },
        cx,
    )
}

/// Returns the mean of `colors`, channel by channel.
fn mean_color(colors: &[[u8; 4]]) -> [u8; 4] {
    let sums = colors.iter().fold([0usize; 4], |sums, color| {
        std::array::from_fn(|channel| sums[channel] + usize::from(color[channel]))
    });
    sums.map(|sum| (sum / colors.len()) as u8)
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
        zoom: PlaneZoom::IDENTITY,
        refining: Refining::default(),
        shown: Rc::new(RefCell::new(Shown::default())),
    })
    .into()
}

impl Data {
    /// Returns dots in the theme's first color, each this opaque.
    fn plain(points: &[(f64, f64)], opacity: f32) -> Self {
        let color = bgra(Theme::default().palette[0].opacity(opacity));
        let dots = Levels::new(points.iter().map(|point| (*point, 1.0)), |weights| {
            weights.iter().sum()
        });
        let look = Look::Plain {
            color,
            dots: Arc::new(dots),
            counts: Arc::default(),
        };
        Self::of(points, look)
    }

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
    fn scales(&self, zoom: PlaneZoom, size: (f64, f64)) -> (scale::Linear, scale::Linear) {
        let ((left, right), (bottom, top)) = self.extent;
        let (across, down) = ((0.0, size.0), (size.1, 0.0));
        let whole_x = scale::Linear::new([left, right], across).nice();
        let whole_y = scale::Linear::new([bottom, top], down).nice();
        let (left, right) = zoom.x.rescale(&whole_x);
        let (bottom, top) = zoom.y.rescale(&whole_y);
        (
            scale::Linear::new([left, right], across),
            scale::Linear::new([bottom, top], down),
        )
    }

    /// Returns the indices of the points whose dots may reach into `shown`, an area of a plot with these scales.
    fn indices_near(&self, shown: Rect, x: &scale::Linear, y: &scale::Linear) -> Vec<usize> {
        let value = |across: f64, down: f64| Point::new(x.invert(across), y.invert(down));
        let area = Rect::from_points(value(shown.x0, shown.y0), value(shown.x1, shown.y1));
        self.grid.indices_near(area)
    }

    /// Returns the pixels of the dots that `view` shows.
    fn painted(&self, view: View) -> Built {
        let (x, y) = self.scales(view.zoom, view.size);
        let (columns, rows) = view.pixels();
        // The part of the data that the image's pixels span.
        let (shown, pixels) = (view.extent(), view.pixels_per_unit());
        let far = (
            shown.x0 + columns as f64 / pixels,
            shown.y0 + rows as f64 / pixels,
        );
        let over = Rect::new(
            x.invert(shown.x0),
            y.invert(shown.y0),
            x.invert(far.0),
            y.invert(far.1),
        );
        let radius = radius(view.zoom) * pixels;
        let painting = match &self.look {
            Look::Plain {
                color,
                dots,
                counts,
            } => {
                // One build runs at a time, so the lock is free.
                let mut counts = counts
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                counts.reset(columns, rows);
                counts.add_levels(dots, over, radius);
                counts.painted(*color)
            }
            Look::Heat(dots) => {
                let mut painting = Painting::new(columns, rows);
                painting.add_levels(dots, over, radius);
                painting.finished()
            }
        };
        (view, painting)
    }
}

/// Returns the radius of a dot. Dots grow as the view closes in, up to a size that is easy to point at.
fn radius(zoom: PlaneZoom) -> f64 {
    // The square root of the zoom, taken as the mean of the two axes.
    (0.75 * (zoom.x.scale * zoom.y.scale).powf(0.25)).clamp(0.75, 3.0)
}

impl Render for BenchmarkDotsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (data, zoom) = (self.data.clone(), self.zoom);
        let newest = self.shown.borrow().newest();
        if let (Some(data), Some(view)) =
            (data.clone(), self.refining.next(zoom, Marks::Fixed, newest))
        {
            let build = move || data.painted(view);
            self.refining
                .aim(view, cx, |page| &mut page.refining, build);
        }
        let (seen, built) = (self.refining.seen(), self.refining.built());
        let shown = self.shown.clone();
        let on_zoom: OnZoom = Rc::new(cx.listener(|this, next: &PlaneZoom, _, cx| {
            this.zoom = PlaneZoom {
                x: next.x.limited(this.zoom.x, 0.5, 400.0),
                y: next.y.limited(this.zoom.y, 0.5, 400.0),
            };
            cx.notify();
        }));
        chart(move |frame| {
            on_zoom_by_axis(frame, MARGIN, zoom, &on_zoom);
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
                marks: Marks::Fixed,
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
            let mut shown = shown.borrow_mut();
            let first = || shown.is_empty().then(|| data.painted(view));
            if let Some((made, painting)) = built.take().or_else(first) {
                shown.take(made, plot.rasterized(painting));
            }
            shown.draw(&mut plot, zoom);
            let Some(pointer) = plot.pointer() else {
                return;
            };
            let near = Rect::from_center_size(pointer, (2.0 * HOVER_REACH, 2.0 * HOVER_REACH));
            let indices = data.indices_near(near, &x, &y);
            let place = |index: &usize| {
                let point = data.points[*index];
                Point::new(x.at(point.0), y.at(point.1))
            };
            let dots: Vec<Point> = indices.iter().map(place).collect();
            let hovered = nearest_point(&dots, pointer, HOVER_REACH).filter(|&nearest| {
                let dot = dots[nearest];
                (0.0..=size.0).contains(&dot.x) && (0.0..=size.1).contains(&dot.y)
            });
            if let Some(nearest) = hovered {
                let dot = dots[nearest];
                plot.fill(Circle::new(dot, radius(zoom).max(2.0) * 2.0), orange);
                let (x, y) = data.points[indices[nearest]];
                plot.tooltip(dot, format!("x {x:.2}  y {y:.2}"));
            }
        })
    }
}
