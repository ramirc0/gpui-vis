//! Legends: each swatch shape, a column, and a legend for a threshold scale.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb,
};
use gpui_vis::{Legend, Swatch, Theme, scale};

use crate::data::{BROWSERS, CITIES};

struct LegendExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| LegendExample).into()
}

impl Render for LegendExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let palette = Theme::default().palette;
        let city = scale::Ordinal::new(CITIES, palette.clone());
        let browser = scale::Ordinal::new(BROWSERS, palette);
        let blues = [0xeff3ff, 0xbdd7e7, 0x6baed6, 0x3182bd, 0x08519c].map(rgb);
        let rainfall = scale::Threshold::quantize([0.0, 250.0], blues);
        let ranges = rainfall
            .entries()
            .map(|((from, to), color)| (format!("{from} to {to} mm"), color));

        let titled = |title: &'static str, legend: Legend| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_sm().child(title))
                .child(legend)
        };
        div()
            .size_full()
            .p_8()
            .flex()
            .flex_col()
            .gap_6()
            .child(titled(
                "Squares, from an ordinal scale",
                Legend::new(city.entries()),
            ))
            .child(titled(
                "Circles",
                Legend::new(city.entries()).swatch(Swatch::Circle),
            ))
            .child(titled(
                "Lines, wrapping in a narrow box",
                Legend::new(browser.entries()).swatch(Swatch::Line).w_80(),
            ))
            .child(titled("A column", Legend::new(city.entries()).vertical()))
            .child(titled(
                "Ranges, from a threshold scale",
                Legend::new(ranges),
            ))
    }
}
