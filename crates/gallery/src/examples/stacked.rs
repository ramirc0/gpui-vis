//! Stacked bars: each month's browser shares, one layer per browser.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{
    Legend, Margin, Rect, Theme, axis, chart, grid,
    jiff::{civil::Date, tz::TimeZone},
    scale, shape,
};

use crate::data::{BROWSERS, browser_usage};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 40.0,
    left: 64.0,
};

/// The mean share of each browser over one month.
#[derive(Clone)]
struct Month {
    first_day: Date,
    shares: [f64; 8],
}

struct StackedExample {
    months: Vec<Month>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| StackedExample { months: months() }).into()
}

fn months() -> Vec<Month> {
    let mut months: Vec<(Month, f64)> = Vec::new();
    for day in browser_usage().iter() {
        let first_day = TimeZone::UTC.to_datetime(day.date).date().first_of_month();
        if months.last().map(|(month, _)| month.first_day) != Some(first_day) {
            let shares = [0.0; 8];
            months.push((Month { first_day, shares }, 0.0));
        }
        if let Some((month, days)) = months.last_mut() {
            for (sum, share) in month.shares.iter_mut().zip(day.shares) {
                *sum += share;
            }
            *days += 1.0;
        }
    }
    months
        .into_iter()
        .map(|(mut month, days)| {
            month.shares = month.shares.map(|sum| sum / days);
            month
        })
        .collect()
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
