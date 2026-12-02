//! Heatmaps of hundreds of millions of cells, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The cells are one image. A zoom or a pan asks for a new image, which is made off the main
//! thread, as are the cells when the page opens. Until an image is there, the page stretches
//! the last one, over an image of the whole grid that is made once.

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Task, Window};
use gpui_vis::{
    Label, Margin, Rect, Stroke, axis, chart, palette,
    raster::{Cells, Painting, Ramp, ramp},
    scale,
    zoom::PlaneZoom,
};

use crate::{
    data::rippled_surface,
    zooming::{Marks, OnZoom, Refining, Shown, View, on_zoom_by_axis},
};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 72.0,
};
/// The longer side of the image of the whole grid, in pixels. A texture has a greatest side,
/// 2048 on the weakest hardware, and the image is uploaded once.
const WHOLE_SIDE: usize = 2048;

struct BenchmarkHeatmapExample {
    /// The grid's columns and rows.
    size: (usize, usize),
    /// `None` until the cells are made. The first row is drawn at the top, where y is greatest.
    cells: Option<Cells>,
    /// Makes the cells off the main thread.
    _making: Task<()>,
    colors: Ramp,
    zoom: PlaneZoom,
    refining: Refining<Built>,
    /// The images of the cells.
    shown: Rc<RefCell<Shown<()>>>,
}

/// The view an image was made for and its pixels. It is made on any thread.
type Built = (View, Painting);

/// Opens the page with 16,384 by 16,384 cells, 268,435,456 in all. They take 1.4 GB with their coarser copies.
pub fn open(cx: &mut App) -> AnyView {
    opened((16_384, 16_384), cx)
}

/// Opens the page with 1,000,000 by 100 cells: far more columns than a screen has pixels, and few rows.
pub fn open_wide(cx: &mut App) -> AnyView {
    opened((1_000_000, 100), cx)
}

fn opened(size: (usize, usize), cx: &mut App) -> AnyView {
    cx.new(|cx| BenchmarkHeatmapExample {
        size,
        cells: None,
        _making: cx.spawn(async move |page, cx| {
            let make = async move { Cells::new(size.0, rippled_surface(size.0, size.1)) };
            let cells = cx.background_executor().spawn(make).await;
            page.update(cx, |page: &mut BenchmarkHeatmapExample, cx| {
                page.cells = Some(cells);
                cx.notify();
            })
            .ok();
        }),
        colors: ramp((0.0, 1.0), palette::magma),
        zoom: PlaneZoom::IDENTITY,
        refining: Refining::default(),
        shown: Rc::new(RefCell::new(Shown::default())),
    })
    .into()
}

/// Returns the x and y scales of a plot of `size` under `zoom`, for a grid of `cells` columns and rows.
fn scales(
    cells: (usize, usize),
    zoom: PlaneZoom,
    size: (f64, f64),
) -> (scale::Linear, scale::Linear) {
    let (across, down) = ((0.0, size.0), (size.1, 0.0));
    let (left, right) = zoom
        .x
        .rescale(&scale::Linear::new([0.0, cells.0 as f64], across));
    let (bottom, top) = zoom
        .y
        .rescale(&scale::Linear::new([0.0, cells.1 as f64], down));
    (
        scale::Linear::new([left, right], across),
        scale::Linear::new([bottom, top], down),
    )
}

/// Returns the pixels of `cells` as `view` shows them.
fn painted(cells: &Cells, colors: &Ramp, view: View) -> Built {
    let (columns, rows) = (cells.columns() as f64, cells.rows() as f64);
    let (x, y) = scales((cells.columns(), cells.rows()), view.zoom, view.size);
    let corner = |column: f64, row: f64| view.in_pixels((x.at(column), y.at(row)).into());
    let over = Rect::from_points(corner(0.0, rows), corner(columns, 0.0));
    let (wide, high) = view.pixels();
    (view, cells.painted(wide, high, over, colors))
}

/// Returns the pixels of the whole grid, no larger than [`WHOLE_SIDE`] and no finer than the grid.
fn whole(cells: &Cells, colors: &Ramp) -> Painting {
    let (wide, high) = (
        cells.columns().min(WHOLE_SIDE),
        cells.rows().min(WHOLE_SIDE),
    );
    let all = Rect::new(0.0, 0.0, wide as f64, high as f64);
    cells.painted(wide, high, all, colors)
}

impl Render for BenchmarkHeatmapExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (grid, cells, zoom) = (self.size, self.cells.clone(), self.zoom);
        let colors = self.colors.clone();
        let newest = self.shown.borrow().newest();
        if let (Some(cells), Some(view)) = (
            cells.clone(),
            self.refining.next(zoom, Marks::Scaling, newest),
        ) {
            let colors = colors.clone();
            let build = move || painted(&cells, &colors, view);
            self.refining
                .aim(view, cx, |page| &mut page.refining, build);
        }
        let (seen, built) = (self.refining.seen(), self.refining.built());
        let shown = self.shown.clone();
        // Far enough in for a cell to span a good part of the plot.
        let closest = (grid.0.max(grid.1) as f64 / 4.0).max(400.0);
        let on_zoom: OnZoom = Rc::new(cx.listener(move |this, next: &PlaneZoom, _, cx| {
            // Each axis stops at the edges of the grid by itself.
            let (x, y) = (
                next.x.limited(this.zoom.x, 1.0, closest),
                next.y.limited(this.zoom.y, 1.0, closest),
            );
            let plot = this.refining.seen().get();
            this.zoom = plot.map_or(PlaneZoom { x, y }, |(size, _)| PlaneZoom {
                x: x.within(size.0),
                y: y.within(size.1),
            });
            cx.notify();
        }));
        chart(move |frame| {
            on_zoom_by_axis(frame, MARGIN, zoom, &on_zoom);
            let mut plot = frame.inset(MARGIN);
            let Some(cells) = &cells else {
                plot.draw(Label::new("Making the cells").at(plot.center()).centered());
                return;
            };
            let size = (plot.width(), plot.height());
            let view = View {
                zoom,
                size,
                scale_factor: plot.scale_factor(),
                marks: Marks::Scaling,
                draft: false,
            };
            seen.set(Some((size, view.scale_factor)));
            let (x, y) = scales(grid, zoom, size);

            let mut shown = shown.borrow_mut();
            // The first frame has nothing to stretch, so it waits for its images.
            if shown.is_empty() {
                shown.over_all(plot.rasterized(whole(cells, &colors)));
            }
            let first = || shown.is_empty().then(|| painted(cells, &colors, view));
            if let Some((made, painting)) = built.take().or_else(first) {
                shown.take(made, plot.rasterized(painting), ());
            }
            shown.draw(&mut plot, zoom);
            plot.draw(axis::bottom(&x).title("Column"));
            plot.draw(axis::left(&y).title("Row"));

            let current = shown.image_of(&view).is_some();
            let hovered = plot.pointer().filter(|_| current).and_then(|pointer| {
                let (column, row) = (x.invert(pointer.x).floor(), y.invert(pointer.y).floor());
                let inside =
                    (0.0..grid.0 as f64).contains(&column) && (0.0..grid.1 as f64).contains(&row);
                inside.then_some((column, row))
            });
            if let Some((column, row)) = hovered {
                let cell = Rect::new(x.at(column), y.at(row + 1.0), x.at(column + 1.0), y.at(row));
                let outline = Stroke::new(gpui::white()).width(2.0);
                plot.clipped().stroke(cell.inflate(1.0, 1.0), outline);
                let value = cells.value(column as usize, grid.1 - 1 - row as usize);
                let at = (cell.center().x, cell.y0.max(0.0));
                plot.tooltip(at, format!("column {column}  row {row}  {value:.3}"));
            }
        })
    }
}
