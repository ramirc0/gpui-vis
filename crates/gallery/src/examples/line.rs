//! A line over a filled area, with a grid and a crosshair that follows the pointer.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Curve, Label, Line, Margin, Stroke, axis, chart, grid, scale, shape};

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
            let x = scale::Time::utc(stock.iter().map(|day| day.date), plot.x_range());
            let y = scale::Linear::new(stock.iter().map(|day| day.close), plot.y_range())
                .including(0.0)
                .nice();
            let blue = plot.theme().palette[0];
            let closes = stock.iter().map(|day| (x.at(day.date), y.at(day.close)));

            let dashes = Stroke::new(plot.theme().grid).dashed(3.0, 3.0);
            plot.draw(grid::rows(&y).stroke(dashes));
            plot.fill(
                shape::area(closes.clone(), y.at(0.0), Curve::MonotoneX),
                blue.opacity(0.2),
            );
            plot.stroke(
                shape::line(closes, Curve::MonotoneX),
                Stroke::new(blue).width(1.5),
            );
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y).title("Close (USD)"));

            if let Some(pointer) = plot.pointer() {
                let after = stock.partition_point(|day| day.date < x.invert(pointer.x));
                let day = &stock[after.min(stock.len() - 1)];
                let (px, py) = (x.at(day.date), y.at(day.close));
                plot.stroke(Line::new((px, 0.0), (px, plot.height())), plot.theme().axis);
                plot.fill(Circle::new((px, py), 4.0), blue);
                let date = day.date.strftime("%b %-d, %Y").to_string();
                plot.draw(
                    Label::new(format!("{date}  ${:.2}", day.close))
                        .at((px, -10.0))
                        .above(),
                );
            }
        })
    }
}
