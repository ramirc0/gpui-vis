//! Stacked areas over time. The tooltip lists every layer's value on the day under the pointer.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use gpui_vis::{Curve, Legend, Line, Margin, Theme, axis, chart, grid, nearest, scale, shape};

use crate::data::{BROWSERS, BrowserDay, browser_usage};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 40.0,
    left: 64.0,
};

struct StackedAreasExample {
    days: Rc<[BrowserDay]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| StackedAreasExample {
        days: browser_usage(),
    })
    .into()
}

impl Render for StackedAreasExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let days = self.days.clone();
        let color = scale::Ordinal::new(BROWSERS, Theme::default().palette);
        let legend = Legend::new(color.entries());
        let areas = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Time::utc(days.iter().map(|day| day.date), plot.x_range());
            let y = scale::Linear::new([0.0, 100.0], plot.y_range());
            let layers = shape::Stack::new().layers(days.iter().map(|day| day.shares));

            for (browser, layer) in BROWSERS.iter().zip(&layers) {
                let edge = |pick: fn(&(f64, f64)) -> f64| {
                    let heights = layer.iter().map(pick);
                    days.iter()
                        .zip(heights)
                        .map(|(day, height)| (x.at(day.date), y.at(height)))
                };
                let area =
                    shape::area_between(edge(|pair| pair.0), edge(|pair| pair.1), Curve::Linear);
                plot.fill(area, color[browser]);
            }
            plot.draw(grid::rows(&y).stroke(gpui::white().opacity(0.3)));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y).title("Share of page views (%)"));

            let hovered = plot
                .pointer()
                .and_then(|pointer| nearest(&days, |day| x.at(day.date), pointer.x));
            if let Some(index) = hovered {
                let day = &days[index];
                let at = x.at(day.date);
                plot.stroke(Line::new((at, 0.0), (at, plot.height())), gpui::white());
                let rows = BROWSERS
                    .iter()
                    .zip(day.shares)
                    .rev()
                    .map(|(browser, share)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().size(px(8.)).rounded(px(2.)).bg(color[browser]))
                            .child(div().flex_1().child(*browser))
                            .child(format!("{share:.1}%"))
                    });
                let date = day.date.strftime("%b %-d, %Y").to_string();
                let tip = div()
                    .flex()
                    .flex_col()
                    .w(px(170.))
                    .child(date)
                    .children(rows);
                plot.tooltip((at, plot.height() / 2.0), tip);
            }
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(legend.pt_4().pl_16())
            .child(areas.flex_1())
    }
}
