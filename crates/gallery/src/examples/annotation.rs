//! A stock chart with notes: a circled peak, a circled low, a mean level and an event date.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Annotation, Curve, Margin, Stroke, axis, chart, grid, scale, shape};

use crate::data::{Stock, apple_stock};

const MARGIN: Margin = Margin {
    top: 40.0,
    right: 32.0,
    bottom: 48.0,
    left: 56.0,
};
/// The trading day of the event the page marks, as an index into the stock data.
const EVENT_DAY: usize = 800;

struct AnnotationExample {
    stock: Rc<[Stock]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| AnnotationExample {
        stock: apple_stock(),
    })
    .into()
}

impl Render for AnnotationExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let stock = self.stock.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Time::utc(stock.iter().map(|day| day.date), plot.x_range());
            let y = scale::Linear::new(stock.iter().map(|day| day.close), plot.y_range())
                .including(0.0)
                .nice();
            let (blue, red) = (plot.theme().palette[0], plot.theme().palette[1]);
            let place = |day: &Stock| (x.at(day.date), y.at(day.close));
            let dated = |day: &Stock| {
                let date = day.date.strftime("%b %-d, %Y");
                format!("{date}  ${:.2}", day.close)
            };

            plot.draw(grid::rows(&y));
            plot.stroke(
                shape::line(stock.iter().map(place), Curve::MonotoneX),
                Stroke::new(blue).width(1.5),
            );
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y).title("Close (USD)"));

            let by_close = |a: &&Stock, b: &&Stock| a.close.total_cmp(&b.close);
            if let Some(high) = stock.iter().max_by(by_close) {
                let note = Annotation::new("Highest close").subtitle(dated(high));
                plot.draw(
                    note.at(place(high))
                        .offset(-90.0, 30.0)
                        .circled(7.0)
                        .elbow(),
                );
            }
            if let Some(low) = stock[400..].iter().min_by(by_close) {
                let note = Annotation::new("Low after the 2008 crash").subtitle(dated(low));
                plot.draw(note.at(place(low)).offset(-60.0, 20.0).circled(7.0));
            }
            let mean = stock.iter().map(|day| day.close).sum::<f64>() / stock.len() as f64;
            let level = Annotation::new(format!("Mean close ${mean:.2}")).color(red);
            plot.draw(
                level
                    .at((16.0, y.at(mean)))
                    .offset(0.0, -12.0)
                    .horizontal_rule(),
            );
            let event = &stock[EVENT_DAY];
            let marked = Annotation::new("Trading day 800").subtitle(dated(event));
            plot.draw(marked.at(place(event)).offset(-40.0, -70.0).vertical_rule());
        })
    }
}
