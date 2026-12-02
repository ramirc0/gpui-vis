//! Brushing a chart inside a view.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Bounds, Context, IntoElement, Modifiers, MouseButton, ParentElement, Pixels, Render, Styled,
    TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use gpui_vis::{Margin, Theme, chart, scale};

type Selection = Option<(f64, f64)>;

/// What the chart's listeners were told.
#[derive(Default)]
struct Seen {
    across: Vec<Selection>,
    up: Vec<Selection>,
}

struct Host {
    seen: Rc<RefCell<Seen>>,
    across: Selection,
    up: Selection,
}

/// The plot area is 360 by 270, with its top left at (130, 60) in the window.
const MARGIN: Margin = Margin {
    top: 10.0,
    right: 10.0,
    bottom: 20.0,
    left: 30.0,
};

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (seen, across, up) = (self.seen.clone(), self.across, self.up);
        let chart = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Linear::new([0.0, 100.0], plot.x_range());
            let y = scale::Linear::new([0.0, 90.0], plot.y_range());
            let told = seen.clone();
            plot.on_brush_x(&x, across, move |selection, _, _| {
                told.borrow_mut().across.push(*selection);
            });
            plot.on_brush_y(&y, up, move |selection, _, _| {
                seen.borrow_mut().up.push(*selection);
            });
        })
        .theme(Theme::light());
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

fn host(
    cx: &mut TestAppContext,
    across: Selection,
    up: Selection,
) -> (Rc<RefCell<Seen>>, &mut VisualTestContext) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (_, cx) = cx.add_window_view({
        let seen = seen.clone();
        move |_, _| Host { seen, across, up }
    });
    (seen, cx)
}

/// Presses at `from`, moves to `to` and releases there. Both are in the plot area's coordinates.
fn drag(cx: &mut VisualTestContext, from: (f32, f32), to: (f32, f32)) {
    let in_window = |(x, y): (f32, f32)| point(px(130. + x), px(60. + y));
    let left = MouseButton::Left;
    cx.simulate_mouse_down(in_window(from), left, Modifiers::default());
    cx.simulate_mouse_move(in_window(to), left, Modifiers::default());
    cx.simulate_mouse_up(in_window(to), left, Modifiers::default());
}

/// Returns the bands drawn for selections, in window coordinates.
fn bands(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    let band = Theme::light().text.opacity(0.12);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        let bands = quads.iter().filter(|quad| quad.background == band.into());
        bands
            .map(|quad| quad.bounds.map(|edge| Pixels::from(edge.as_f32() / scale)))
            .collect()
    })
}

#[gpui::test]
fn a_drag_selects_values_along_x(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx, None, None);
    drag(cx, (180.0, 100.0), (270.0, 30.0));
    assert_eq!(
        seen.borrow().across,
        [Some((50.0, 75.0)), Some((50.0, 75.0))]
    );
}

#[gpui::test]
fn a_drag_selects_values_along_y_in_the_order_of_the_range(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx, None, None);
    drag(cx, (180.0, 135.0), (270.0, 270.0));
    assert_eq!(seen.borrow().up.last(), Some(&Some((0.0, 45.0))));
}

#[gpui::test]
fn a_drag_on_the_band_moves_the_selection(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx, Some((20.0, 40.0)), None);
    drag(cx, (100.0, 100.0), (136.0, 100.0));
    assert_eq!(seen.borrow().across.last(), Some(&Some((30.0, 50.0))));
}

#[gpui::test]
fn a_drag_on_an_end_resizes_the_selection(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx, Some((20.0, 40.0)), None);
    drag(cx, (144.0, 100.0), (216.0, 100.0));
    assert_eq!(seen.borrow().across.last(), Some(&Some((20.0, 60.0))));
}

#[gpui::test]
fn a_click_outside_the_band_clears_the_selection(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx, Some((20.0, 40.0)), None);
    drag(cx, (300.0, 100.0), (300.0, 100.0));
    assert_eq!(seen.borrow().across, [None, None]);
}

#[gpui::test]
fn the_selection_is_drawn_as_a_band_across_the_frame(cx: &mut TestAppContext) {
    let (_, cx) = host(cx, Some((20.0, 40.0)), Some((30.0, 60.0)));
    assert_eq!(
        bands(cx),
        [
            Bounds::new(point(px(202.), px(60.)), size(px(72.), px(270.))),
            Bounds::new(point(px(130.), px(150.)), size(px(360.), px(90.))),
        ]
    );
}

#[gpui::test]
fn a_selection_past_the_frame_is_drawn_up_to_its_edge(cx: &mut TestAppContext) {
    let (_, cx) = host(cx, Some((-50.0, 10.0)), None);
    assert_eq!(
        bands(cx),
        [Bounds::new(
            point(px(130.), px(60.)),
            size(px(36.), px(270.))
        )]
    );
}
