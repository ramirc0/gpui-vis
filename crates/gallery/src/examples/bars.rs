//! Bars over a band scale. The bar under the pointer is highlighted and named in a tooltip.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Margin, Rect, axis, chart, format::Format, grid, scale};

use crate::data::LETTER_FREQUENCIES;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 64.0,
};

struct BarsExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| BarsExample).into()
}

impl Render for BarsExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let mut plot = frame.inset(MARGIN);
            let letters = LETTER_FREQUENCIES.iter().map(|(letter, _)| *letter);
            let x = scale::Band::new(letters, plot.x_range()).padding(0.2);
            let frequencies = LETTER_FREQUENCIES.iter().map(|(_, frequency)| *frequency);
            let y = scale::Linear::new(frequencies, plot.y_range())
                .including(0.0)
                .nice();
            let blue = plot.theme().palette[0];
            let hovered = plot.pointer().and_then(|pointer| x.invert(pointer.x));

            plot.draw(grid::rows(&y));
            for (letter, frequency) in LETTER_FREQUENCIES {
                let left = x.at(letter);
                let bar = Rect::new(left, y.at(frequency), left + x.bandwidth(), y.at(0.0));
                let is_hovered = hovered == Some(&letter);
                plot.fill(bar, blue.opacity(if is_hovered { 1.0 } else { 0.7 }));
                if is_hovered {
                    let share: Format = ".2%".parse().expect("a valid specifier");
                    let tip = format!("{letter}  {}", share.text(frequency));
                    plot.tooltip((x.center(letter), y.at(frequency)), tip);
                }
            }
            let percent: Format = ".0%".parse().expect("a valid specifier");
            plot.draw(axis::bottom(&x));
            plot.draw(
                axis::left(&y)
                    .format(|frequency| percent.text(*frequency))
                    .title("Share of letters in English text"),
            );
        })
    }
}
