//! Stacked bars: each month's browser shares, one layer per browser.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{Legend, Margin, Rect, Theme, axis, chart, grid, scale, shape};

use crate::data::{BROWSERS, BrowserMonth, monthly_browser_usage};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 40.0,
    left: 64.0,
};

struct StackedExample {
    months: Rc<[BrowserMonth]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| StackedExample {
        months: monthly_browser_usage(),
    })
    .into()
}

impl Render for StackedExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let months = self.months.clone();
        let color = scale::Ordinal::new(BROWSERS, Theme::default().palette);
        let legend = Legend::new(color.entries());
        let bars = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let first_days = months.iter().map(|month| month.first_day);
            let x = scale::Band::new(first_days, plot.x_range()).padding(0.25);
            let y = scale::Linear::new([0.0, 100.0], plot.y_range());
            let layers = shape::Stack::new().layers(months.iter().map(|month| month.shares));

            plot.draw(grid::rows(&y));
            for (browser, layer) in BROWSERS.iter().zip(&layers) {
                for (month, (lower, upper)) in months.iter().zip(layer) {
                    let left = x.at(&month.first_day);
                    let bar = Rect::new(left, y.at(*upper), left + x.bandwidth(), y.at(*lower));
                    plot.fill(bar, color[browser]);
                }
            }
            plot.draw(axis::bottom(&x).format(|month| month.strftime("%b %y").to_string()));
            plot.draw(axis::left(&y).title("Share of page views (%)"));
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(legend.pt_4().pl_16())
            .child(bars.flex_1())
    }
}
