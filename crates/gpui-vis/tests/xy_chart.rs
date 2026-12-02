//! `XyChart` inside a view: sizing, and the rule and tooltip under the pointer.

use gpui::{
    Background, Bounds, Context, Hsla, IntoElement, Modifiers, ParentElement, Pixels, Render,
    Styled, TestAppContext, VisualTestContext, Window, div, point, px,
};
use gpui_vis::{Series, Theme, XyChart};

struct Host;

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let level = Series::line("Level", [(0.0, 0.0), (1.0, 8.0), (2.0, 4.0)]);
        let trials = Series::dots("Trials", [(1.0, 2.0), (2.0, 6.0)]);
        let chart = XyChart::new()
            .series(level)
            .series(trials)
            .theme(Theme::light());
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

/// Returns the bounds of each quad painted in `color`, in logical pixels.
fn quads(cx: &mut VisualTestContext, color: Hsla) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let painted = window.painted_quads().into_iter();
        let in_color = painted.filter(|quad| quad.background == Background::from(color));
        in_color
            .map(|quad| quad.bounds.map(|edge| px(edge.0 / scale)))
            .collect()
    })
}

/// Returns the lines in the axis color that span the plot: the axes, and the rule under the pointer.
fn long_lines(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    let lines = quads(cx, Theme::light().axis).into_iter();
    lines
        .filter(|line| line.size.width > px(100.) || line.size.height > px(100.))
        .collect()
}

#[gpui::test]
fn the_chart_takes_its_styled_size(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Host);
    let [bottom_axis, left_axis] = long_lines(cx)[..] else {
        panic!("expected two axis lines");
    };
    assert!(left_axis.left() > px(100.) && bottom_axis.right() < px(500.));
    assert!(left_axis.top() > px(50.) && bottom_axis.bottom() < px(350.));
    assert!(bottom_axis.size.width > px(350.) && left_axis.size.height > px(250.));
    assert!(quads(cx, Theme::light().surface).is_empty());
}

#[gpui::test]
fn the_pointer_shows_a_rule_and_one_tooltip_row_per_series_at_that_x(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Host);
    let [bottom_axis, _] = long_lines(cx)[..] else {
        panic!("expected two axis lines");
    };
    let middle = bottom_axis.center().x;
    let palette = Theme::light().palette;

    cx.simulate_mouse_move(
        point(middle + px(20.), px(200.)),
        None,
        Modifiers::default(),
    );
    let [_, _, rule] = long_lines(cx)[..] else {
        panic!("expected a rule beside the axis lines");
    };
    assert_eq!(rule.center().x, middle);
    assert!(!quads(cx, Theme::light().surface).is_empty());
    assert!(!quads(cx, palette[0]).is_empty());
    assert!(!quads(cx, palette[1]).is_empty());

    cx.simulate_mouse_move(
        point(bottom_axis.left() + px(20.), px(200.)),
        None,
        Modifiers::default(),
    );
    let [_, left_axis, rule] = long_lines(cx)[..] else {
        panic!("expected a rule beside the axis lines");
    };
    assert_eq!(rule.center().x, left_axis.center().x);
    assert!(!quads(cx, palette[0]).is_empty());
    assert!(quads(cx, palette[1]).is_empty());

    cx.simulate_mouse_move(point(px(20.), px(20.)), None, Modifiers::default());
    assert_eq!(long_lines(cx).len(), 2);
    assert!(quads(cx, Theme::light().surface).is_empty());
}
