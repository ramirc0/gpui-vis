//! A line chart with two axes and a crosshair that follows the pointer.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Curve, Line, Margin, Stroke, axis, chart, scale, shape};

use crate::data::{Stock, apple_stock};

const MARGIN: Margin = Margin {
    top: 32.0,
    right: 24.0,
    bottom: 48.0,
    left: 56.0,
};

struct LineExample {
    stock: Rc<[Stock]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| LineExample {
        stock: apple_stock(),
    })
    .into()
}

impl Render for LineExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let stock = self.stock.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let last_day = (stock.len() - 1) as f64;
            let x = scale::Linear::new([0.0, last_day], plot.x_range());
            let y = scale::Linear::new(stock.iter().map(|day| day.close), plot.y_range())
                .including(0.0)
                .nice();
            let blue = plot.theme().palette[0];
            let closes = stock
                .iter()
                .enumerate()
                .map(|(day, stock)| (x.at(day as f64), y.at(stock.close)));

            plot.stroke(
                shape::line(closes, Curve::Linear),
                Stroke::new(blue).width(1.5),
            );
            plot.draw(axis::bottom(&x).title("Trading day"));
            plot.draw(axis::left(&y).title("Close (USD)"));

            if let Some(pointer) = plot.pointer() {
                let day = x.invert(pointer.x).round().clamp(0.0, last_day);
                let (px, py) = (x.at(day), y.at(stock[day as usize].close));
                plot.stroke(Line::new((px, 0.0), (px, plot.height())), plot.theme().axis);
                plot.fill(Circle::new((px, py), 4.0), blue);
            }
        })
    }
}
