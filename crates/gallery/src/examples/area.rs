//! A band between each city's monthly lows and highs, with a line through the middle.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Curve, Label, Margin, Stroke, axis, chart, grid, scale, shape};

use crate::data::{MONTHS, climates};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 112.0,
    bottom: 40.0,
    left: 64.0,
};

struct AreaExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| AreaExample).into()
}

impl Render for AreaExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let climates = climates();
            let mut plot = frame.inset(MARGIN);
            let x = scale::Linear::new([0.0, 11.0], plot.x_range());
            let temperatures = climates
                .iter()
                .flat_map(|c| c.lows.into_iter().chain(c.highs));
            let y = scale::Linear::new(temperatures, plot.y_range()).nice();
            let month = |index: usize| x.at(index as f64);

            plot.draw(grid::rows(&y));
            for (climate, color) in climates.iter().zip(plot.theme().palette.clone()) {
                let lows = climate.lows.iter().enumerate();
                let highs = climate.highs.iter().enumerate();
                let middles = lows.clone().zip(&climate.highs);
                plot.fill(
                    shape::area_between(
                        lows.map(|(index, low)| (month(index), y.at(*low))),
                        highs.map(|(index, high)| (month(index), y.at(*high))),
                        Curve::MonotoneX,
                    ),
                    color.opacity(0.25),
                );
                let mut middle =
                    middles.map(|((index, low), high)| (month(index), (low + high) / 2.0));
                plot.stroke(
                    shape::line(
                        middle.clone().map(|(x, mean)| (x, y.at(mean))),
                        Curve::MonotoneX,
                    ),
                    Stroke::new(color).width(2.0),
                );
                if let Some((x, mean)) = middle.next_back() {
                    plot.draw(
                        Label::new(climate.city)
                            .at((x + 8.0, y.at(mean)))
                            .color(color),
                    );
                }
            }
            plot.draw(
                axis::bottom(&x)
                    .ticks(12)
                    .format(|index| MONTHS[*index as usize].into()),
            );
            plot.draw(axis::left(&y).title("Daily low to daily high (°C)"));
        })
    }
}
