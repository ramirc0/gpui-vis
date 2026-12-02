//! A heatmap of how many points fall in each cell of a grid. The cell under the pointer shows its count.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Label, Margin, Rect, Stroke, axis,
    bin::{Bins, Thresholds},
    chart,
    kurbo::Size,
    palette, scale,
};

use crate::data::clustered_points;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 96.0,
    bottom: 40.0,
    left: 48.0,
};
/// The size of the color key beside the plot.
const KEY: (f64, f64) = (14.0, 160.0);

struct HeatmapExample {
    points: Rc<[(f64, f64)]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| HeatmapExample {
        points: clustered_points(4000),
    })
    .into()
}

impl Render for HeatmapExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let points = self.points.clone();
        chart(move |frame| {
            let size = Size::new(frame.width(), frame.height());
            let mut plot = frame.inset(MARGIN);
            let text = plot.theme().text;
            let rows = Bins::new()
                .domain((2.0, 9.0))
                .thresholds(Thresholds::Count(14));
            let columns = Bins::new()
                .domain((-1.0, 10.0))
                .thresholds(Thresholds::Count(22))
                .of(points.iter(), |point| point.0);
            let cells: Vec<_> = columns
                .iter()
                .flat_map(|column| {
                    let rows = rows.of(column.items.iter(), |point| point.1);
                    rows.into_iter().map(move |row| (column, row))
                })
                .collect();
            let counts = cells.iter().map(|(_, row)| row.items.len() as f64);
            let color = scale::Sequential::new(counts.chain([0.0]), palette::viridis);
            let x = scale::Linear::new([-1.0, 10.0], plot.x_range());
            let y = scale::Linear::new([2.0, 9.0], plot.y_range());

            let mut hovered = None;
            for (column, row) in &cells {
                let cell = Rect::new(x.at(column.x0), y.at(row.x1), x.at(column.x1), y.at(row.x0));
                let count = row.items.len();
                if let Some(fill) = color.get(count as f64) {
                    plot.fill(cell.inset(-0.5), fill);
                }
                if plot.pointer().is_some_and(|pointer| cell.contains(pointer)) {
                    hovered = Some((cell, count));
                }
            }
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));
            if let Some((cell, count)) = hovered {
                plot.stroke(cell, Stroke::new(gpui::white()).width(2.0));
                plot.tooltip((cell.center().x, cell.y0), format!("{count} points"));
            }

            let key = Margin {
                top: MARGIN.top + 16.0,
                right: MARGIN.right - 24.0 - KEY.0,
                bottom: size.height - MARGIN.top - 16.0 - KEY.1,
                left: size.width - MARGIN.right + 24.0,
            };
            let mut key = frame.inset(key);
            let counts = scale::Linear::new([color.domain().0, color.domain().1], key.y_range());
            for step in 0..key.height() as usize {
                let band = Rect::new(0.0, step as f64, key.width(), step as f64 + 1.0);
                if let Some(fill) = color.get(counts.invert(step as f64 + 0.5)) {
                    key.fill(band, fill);
                }
            }
            key.draw(axis::right(&counts).ticks(5));
            key.draw(Label::new("Points").color(text).at((0.0, -10.0)));
        })
    }
}
