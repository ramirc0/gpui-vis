//! A heatmap of 1,048,576 cells, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The cells are one image. A zoom or a pan asks for a new image, which is made off the main
//! thread. Until it is there, the page stretches the last one over an image of all the cells.

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Margin, Raster, Rect, Stroke, axis, chart, palette,
    raster::{Cells, Painting, bgra},
    scale,
    zoom::Transform,
};

use crate::{
    data::rippled_surface,
    zooming::{Refining, View, bare, carried},
};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 56.0,
};
/// The number of cells along each side.
const SIDE: usize = 1024;

struct BenchmarkHeatmapExample {
    /// Row by row. The first row is drawn at the top, where y is greatest.
    values: Rc<[f32]>,
    cells: Cells,
    zoom: Transform,
    refining: Refining<Built>,
    /// The image as last drawn, with the view it was made for.
    drawn: Rc<RefCell<Option<(View, Raster)>>>,
    /// An image of all the cells, for the parts of the plot that the last image does not reach.
    whole: Rc<RefCell<Option<Raster>>>,
}

/// The view an image was made for and its pixels. It is made on any thread.
type Built = (View, Painting);

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let values = rippled_surface(SIDE);
    let colors = values
        .iter()
        .map(|value| bgra(palette::magma(f64::from(*value))));
    let example = BenchmarkHeatmapExample {
        cells: Cells::new(SIDE, colors),
        values,
        zoom: Transform::IDENTITY,
        refining: Refining::default(),
        drawn: Rc::default(),
        whole: Rc::default(),
    };
    cx.new(|_| example).into()
}

/// Returns the x and y scales of a plot of `size` under `zoom`.
fn scales(zoom: Transform, size: (f64, f64)) -> (scale::Linear, scale::Linear) {
    let (side, across, down) = (SIDE as f64, (0.0, size.0), (size.1, 0.0));
    let (left, right) = zoom.rescale_x(&scale::Linear::new([0.0, side], across));
    let (bottom, top) = zoom.rescale_y(&scale::Linear::new([0.0, side], down));
    (
        scale::Linear::new([left, right], across),
        scale::Linear::new([bottom, top], down),
    )
}

/// Returns the pixels of `cells` as `view` shows them.
fn painted(cells: &Cells, view: View) -> Built {
    let (x, y) = scales(view.zoom, view.size);
    let side = SIDE as f64;
    let over = Rect::new(x.at(0.0), y.at(side), x.at(side), y.at(0.0));
    let over = over.scale_from_origin(view.scale_factor);
    let (columns, rows) = (view.pixels(view.size.0), view.pixels(view.size.1));
    (view, cells.painted(columns, rows, over))
}

impl Render for BenchmarkHeatmapExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (values, cells, zoom) = (self.values.clone(), self.cells.clone(), self.zoom);
        let shown = self.drawn.borrow().as_ref().map(|(view, _)| *view);
        if let Some(view) = self.refining.view(zoom) {
            let cells = cells.clone();
            let build = move || painted(&cells, view);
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
            let (side, size) = (SIDE as f64, (plot.width(), plot.height()));
            let view = View {
                zoom,
                size,
                scale_factor: plot.scale_factor(),
            };
            seen.set(Some((size, view.scale_factor)));
            let (x, y) = scales(zoom, size);

            // The first frame has nothing to stretch, so it waits for its image.
            let first = || drawn.borrow().is_none().then(|| painted(&cells, view));
            if let Some((view, painting)) = built.take().or_else(first) {
                let raster = plot.rasterized(painting);
                if view.zoom == Transform::IDENTITY {
                    whole.replace(Some(raster.clone()));
                }
                drawn.replace(Some((view, raster)));
            }
            let Some((made, raster)) = drawn.borrow().clone() else {
                return;
            };
            if made == view {
                plot.draw(&raster);
            } else {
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
            }
            plot.draw(axis::bottom(&x).title("Column"));
            plot.draw(axis::left(&y).title("Row"));

            let hovered = plot.pointer().filter(|_| made == view).and_then(|pointer| {
                let (column, row) = (x.invert(pointer.x).floor(), y.invert(pointer.y).floor());
                let inside = (0.0..side).contains(&column) && (0.0..side).contains(&row);
                inside.then_some((column, row))
            });
            if let Some((column, row)) = hovered {
                let cell = Rect::new(x.at(column), y.at(row + 1.0), x.at(column + 1.0), y.at(row));
                let outline = Stroke::new(gpui::white()).width(2.0);
                plot.clipped().stroke(cell.inflate(1.0, 1.0), outline);
                let value = values[(SIDE - 1 - row as usize) * SIDE + column as usize];
                let at = (cell.center().x, cell.y0);
                plot.tooltip(at, format!("column {column}  row {row}  {value:.3}"));
            }
            plot.on_zoom(zoom, on_zoom);
        })
    }
}
