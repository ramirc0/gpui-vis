//! The legend element: one swatch per entry, in a row or a column.

use gpui::{
    Background, Bounds, Context, IntoElement, ParentElement, Pixels, Render, Styled,
    TestAppContext, VisualTestContext, Window, div, px,
};
use gpui_vis::{Legend, Swatch, scale};

struct Host {
    vertical: bool,
    swatch: Swatch,
}

fn colors() -> [gpui::Hsla; 3] {
    [gpui::red(), gpui::green(), gpui::blue()]
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let color = scale::Ordinal::new(["New York", "San Francisco", "Austin"], colors());
        let legend = Legend::new(color.entries()).swatch(self.swatch);
        div().p(px(20.)).child(if self.vertical {
            legend.vertical()
        } else {
            legend
        })
    }
}

/// Returns the bounds of the quad painted in each legend color, in logical pixels.
fn swatches(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        colors()
            .into_iter()
            .map(|color| {
                let quad = quads
                    .iter()
                    .find(|quad| quad.background == Background::from(color))
                    .expect("each entry has a swatch");
                quad.bounds.map(|edge| px(edge.0 / scale))
            })
            .collect()
    })
}

#[gpui::test]
fn entries_sit_in_a_row_in_order(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Host {
        vertical: false,
        swatch: Swatch::Square,
    });
    let swatches = swatches(cx);
    assert!(swatches[0].right() < swatches[1].left());
    assert!(swatches[1].right() < swatches[2].left());
    assert_eq!(swatches[0].top(), swatches[2].top());
    assert_eq!(swatches[0].size.width, swatches[0].size.height);
}

#[gpui::test]
fn vertical_stacks_the_entries(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Host {
        vertical: true,
        swatch: Swatch::Square,
    });
    let swatches = swatches(cx);
    assert!(swatches[0].bottom() < swatches[1].top());
    assert!(swatches[1].bottom() < swatches[2].top());
    assert_eq!(swatches[0].left(), swatches[2].left());
}

#[gpui::test]
fn a_line_swatch_is_wider_than_high(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Host {
        vertical: false,
        swatch: Swatch::Line,
    });
    let swatches = swatches(cx);
    assert!(swatches[0].size.width > swatches[0].size.height * 3.0);
}
