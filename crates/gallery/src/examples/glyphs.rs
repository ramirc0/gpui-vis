//! Every symbol: those made to be filled, those made to be stroked, and one symbol at growing sizes.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Label, Stroke, chart, scale, shape::Symbol};

struct GlyphsExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| GlyphsExample).into()
}

impl Render for GlyphsExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let column = scale::Band::points(0..7, (80.0, frame.width() - 80.0)).padding(0.5);
            let row = scale::Band::points(0..3, frame.y_range()).padding(0.7);
            let palette = frame.theme().palette.clone();
            let title = |text: &'static str, row: f64| {
                Label::new(text)
                    .size(13.0)
                    .at((24.0, row - 52.0))
                    .right_of()
            };

            frame.draw(title("Filled", row.at(&2)));
            frame.draw(title("Stroked at 1.5 px", row.at(&1)));
            frame.draw(title("A star from 25 to 1,600 square pixels", row.at(&0)));
            for index in 0..7 {
                let (x, color) = (column.at(&index), palette[index]);
                let filled = Symbol::FILLED[index];
                frame.fill(filled.path((x, row.at(&2)), 400.0), color);
                let name = Label::new(format!("{filled:?}")).below();
                frame.draw(name.at((x, row.at(&2) + 24.0)));

                let stroked = Symbol::STROKED[index];
                let outline = stroked.path((x, row.at(&1)), 400.0);
                frame.stroke(outline, Stroke::new(color).width(1.5));
                let name = Label::new(format!("{stroked:?}")).below();
                frame.draw(name.at((x, row.at(&1) + 24.0)));

                let area = 25.0 * f64::from(1 << index);
                frame.fill(Symbol::Star.path((x, row.at(&0)), area), palette[1]);
            }
        })
    }
}
