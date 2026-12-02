//! A stock chart to explore: scroll to zoom along the dates, drag to pick a range.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{
    Curve, Margin, axis, chart, grid,
    jiff::{SignedDuration, Timestamp},
    scale, shape,
};

use crate::data::{Stock, apple_stock};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 48.0,
    left: 56.0,
};
/// The shortest span of dates the chart zooms in to.
const NARROWEST: SignedDuration = SignedDuration::from_hours(24 * 14);

type DateRange = (Timestamp, Timestamp);

struct BrushExample {
    stock: Rc<[Stock]>,
    visible: DateRange,
    picked: Option<DateRange>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let stock = apple_stock();
    let visible = (stock[0].date, stock[stock.len() - 1].date);
    let picked = Some((stock[700].date, stock[900].date));
    cx.new(|_| BrushExample {
        stock,
        visible,
        picked,
    })
    .into()
}

impl BrushExample {
    /// Describes the picked days, or says how to pick some.
    fn summary(&self) -> String {
        let Some((from, to)) = self.picked else {
            return "Drag to pick a range of dates. Scroll to zoom.".into();
        };
        let picked = |day: &&Stock| from <= day.date && day.date <= to;
        let closes: Vec<f64> = self
            .stock
            .iter()
            .filter(picked)
            .map(|day| day.close)
            .collect();
        let mean = closes.iter().sum::<f64>() / closes.len().max(1) as f64;
        format!(
            "{} to {}: {} trading days, mean close ${mean:.2}",
            from.strftime("%b %-d, %Y"),
            to.strftime("%b %-d, %Y"),
            closes.len(),
        )
    }
}

impl Render for BrushExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (stock, visible, picked) = (self.stock.clone(), self.visible, self.picked);
        let on_zoom = cx.listener(|this, visible: &DateRange, _, cx| {
            let (first, last) = (this.stock[0].date, this.stock[this.stock.len() - 1].date);
            let (from, to) = (visible.0.max(first), visible.1.min(last));
            if to.duration_since(from) >= NARROWEST {
                this.visible = (from, to);
                cx.notify();
            }
        });
        let on_pick = cx.listener(|this, picked: &Option<DateRange>, _, cx| {
            this.picked = *picked;
            cx.notify();
        });
        let explorer = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Time::utc([visible.0, visible.1], plot.x_range());
            let y = scale::Linear::new(stock.iter().map(|day| day.close), plot.y_range())
                .including(0.0)
                .nice();
            let blue = plot.theme().palette[0];
            let closes = stock.iter().map(|day| (x.at(day.date), y.at(day.close)));

            plot.draw(grid::rows(&y));
            plot.clipped()
                .stroke(shape::line(closes, Curve::Linear), blue);
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y).title("Close (USD)"));
            plot.on_zoom_x(&x, on_zoom);
            plot.on_brush_x(&x, picked, on_pick);
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(div().px_4().pt_3().text_sm().child(self.summary()))
            .child(explorer.flex_1())
    }
}
