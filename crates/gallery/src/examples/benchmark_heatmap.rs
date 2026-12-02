//! A heatmap of 1,048,576 cells, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The cells are one image. While a zoom or a pan lasts, the page stretches the image it has,
//! and it makes a sharp one when the view rests.

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Task, Window};
use gpui_vis::{
    Margin, Raster, Rect, Stroke, axis, chart, palette, raster::Cells, scale, zoom::Transform,
};

use crate::{
    data::rippled_surface,
    zooming::{after_rest, carried},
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
    /// Whether the view has held still since the zoom last changed.
    rested: bool,
    rest: Option<Task<()>>,
    /// The image, with the zoom and the plot size it was made for.
    drawn: Rc<RefCell<Option<Drawn>>>,
}

type Drawn = ((Transform, (f64, f64)), Raster);

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let values = rippled_surface(SIDE);
    let colors = values.iter().map(|value| palette::magma(f64::from(*value)));
    let example = BenchmarkHeatmapExample {
        cells: Cells::new(SIDE, colors),
        values,
        zoom: Transform::IDENTITY,
        rested: true,
        rest: None,
        drawn: Rc::default(),
    };
    cx.new(|_| example).into()
}

impl Render for BenchmarkHeatmapExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (values, cells, zoom) = (self.values.clone(), self.cells.clone(), self.zoom);
        let (rested, drawn) = (self.rested, self.drawn.clone());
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
            let side = SIDE as f64;
            let whole_x = scale::Linear::new([0.0, side], plot.x_range());
            let whole_y = scale::Linear::new([0.0, side], plot.y_range());
            let (left, right) = zoom.rescale_x(&whole_x);
            let (bottom, top) = zoom.rescale_y(&whole_y);
            let x = scale::Linear::new([left, right], plot.x_range());
            let y = scale::Linear::new([bottom, top], plot.y_range());
            let size = (plot.width(), plot.height());

            let kept = drawn
                .borrow()
                .clone()
                .filter(|(made_for, _)| made_for.1 == size);
            let mut inside = plot.clipped();
            match kept {
                Some(((made, _), raster)) if made != zoom && !rested => {
                    inside.draw(raster.stretched_over(carried(made, zoom, size)));
                }
                Some(((made, _), raster)) if made == zoom => inside.draw(&raster),
                _ => {
                    let over = Rect::new(x.at(0.0), y.at(side), x.at(side), y.at(0.0));
                    let raster = inside.rasterized_cells(&cells, over);
                    inside.draw(&raster);
                    drawn.replace(Some(((zoom, size), raster)));
                }
            }
            plot.draw(axis::bottom(&x).title("Column"));
            plot.draw(axis::left(&y).title("Row"));

            let hovered = plot.pointer().filter(|_| rested).and_then(|pointer| {
                let (column, row) = (x.invert(pointer.x).floor(), y.invert(pointer.y).floor());
                let inside = (0.0..side).contains(&column) && (0.0..side).contains(&row);
                inside.then_some((column, row))
            });
            if let Some((column, row)) = hovered {
                let cell = Rect::new(x.at(column), y.at(row + 1.0), x.at(column + 1.0), y.at(row));
                plot.clipped().stroke(
                    cell.inflate(1.0, 1.0),
                    Stroke::new(gpui::white()).width(2.0),
                );
                let value = values[(SIDE - 1 - row as usize) * SIDE + column as usize];
                let at = (cell.center().x, cell.y0);
                plot.tooltip(at, format!("column {column}  row {row}  {value:.3}"));
            }
            plot.on_zoom(zoom, on_zoom);
        })
    }
}
