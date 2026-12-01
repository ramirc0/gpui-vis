//! A streamgraph: stacked areas around a baseline that keeps the layers' slopes small.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Curve, Margin, chart, scale,
    shape::{self, Stack, StackOffset, StackOrder},
};

use crate::data::bumps;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 24.0,
    left: 24.0,
};

struct StreamgraphExample {
    rows: Vec<Vec<f64>>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| StreamgraphExample {
        rows: bumps(12, 120),
    })
    .into()
}

impl Render for StreamgraphExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let layers = Stack::new()
                .order(StackOrder::InsideOut)
                .offset(StackOffset::Wiggle)
                .layers(rows.iter().map(|row| row.iter().copied()));
            let x = scale::Linear::new([0.0, (rows.len() - 1) as f64], plot.x_range());
            let edges = layers.iter().flatten().flat_map(|pair| [pair.0, pair.1]);
            let y = scale::Linear::new(edges, plot.y_range());
            let palette = plot.theme().palette.clone();

            for (layer, color) in layers.iter().zip(palette.iter().cycle()) {
                let edge = |pick: fn(&(f64, f64)) -> f64| {
                    let heights = layer.iter().map(pick).enumerate();
                    heights.map(|(row, height)| (x.at(row as f64), y.at(height)))
                };
                let area =
                    shape::area_between(edge(|pair| pair.0), edge(|pair| pair.1), Curve::Basis);
                plot.fill(area, *color);
            }
        })
    }
}
