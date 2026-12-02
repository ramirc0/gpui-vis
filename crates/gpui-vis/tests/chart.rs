//! The chart element inside a view: sizing, hover, clicks and clipping.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Bounds, Context, Entity, IntoElement, Modifiers, MouseButton, ParentElement, Pixels, Render,
    Styled, TestAppContext, VisualTestContext, Window, div, point, px,
};
use gpui_vis::{Circle, Drag, Margin, Point, Rect, chart};

/// What the chart's closure saw on each run, and the clicks it was told about.
#[derive(Default)]
struct Seen {
    sizes: Vec<(f64, f64)>,
    pointers: Vec<Option<Point>>,
    clicks: Vec<Point>,
    /// Clicks as the plot area reports them when its origin is moved to its center.
    centered_clicks: Vec<Point>,
    drags: Vec<Drag>,
}

struct Host {
    seen: Rc<RefCell<Seen>>,
    shows_chart: bool,
}

const MARGIN: Margin = Margin {
    top: 10.0,
    right: 10.0,
    bottom: 20.0,
    left: 30.0,
};

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let seen = self.seen.clone();
        let chart = chart(move |frame| {
            seen.borrow_mut()
                .sizes
                .push((frame.width(), frame.height()));
            let mut plot = frame.inset(MARGIN);
            seen.borrow_mut().pointers.push(plot.pointer());
            let centered = seen.clone();
            plot.translated(plot.center())
                .on_click(move |at, _, _| centered.borrow_mut().centered_clicks.push(*at));
            let dragged = seen.clone();
            plot.on_drag(move |drag, _, _| dragged.borrow_mut().drags.push(*drag));
            plot.on_click(move |at, _, _| seen.borrow_mut().clicks.push(*at));
        });
        div()
            .pt(px(50.))
            .pl(px(100.))
            .children(self.shows_chart.then(|| chart.w(px(400.)).h(px(300.))))
    }
}

fn host(
    cx: &mut TestAppContext,
    shows_chart: bool,
) -> (Rc<RefCell<Seen>>, Entity<Host>, &mut VisualTestContext) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (view, cx) = cx.add_window_view({
        let seen = seen.clone();
        move |_, _| Host { seen, shows_chart }
    });
    (seen, view, cx)
}

#[gpui::test]
fn the_frame_has_the_size_of_the_element(cx: &mut TestAppContext) {
    let (seen, _, _) = host(cx, true);
    assert_eq!(seen.borrow().sizes.last(), Some(&(400.0, 300.0)));
}

#[gpui::test]
fn moving_the_pointer_redraws_with_its_position_in_the_frame(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    assert_eq!(seen.borrow().pointers.last(), Some(&None));

    cx.simulate_mouse_move(point(px(200.), px(100.)), None, Modifiers::default());
    assert_eq!(
        seen.borrow().pointers.last(),
        Some(&Some(Point::new(70.0, 40.0)))
    );

    cx.simulate_mouse_move(point(px(210.), px(100.)), None, Modifiers::default());
    assert_eq!(
        seen.borrow().pointers.last(),
        Some(&Some(Point::new(80.0, 40.0)))
    );
}

#[gpui::test]
fn the_pointer_is_gone_in_the_margin_and_outside_the_chart(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    cx.simulate_mouse_move(point(px(200.), px(100.)), None, Modifiers::default());
    assert!(seen.borrow().pointers.last().unwrap().is_some());

    cx.simulate_mouse_move(point(px(110.), px(100.)), None, Modifiers::default());
    assert_eq!(seen.borrow().pointers.last(), Some(&None));

    cx.simulate_mouse_move(point(px(200.), px(100.)), None, Modifiers::default());
    cx.simulate_mouse_move(point(px(50.), px(20.)), None, Modifiers::default());
    assert_eq!(seen.borrow().pointers.last(), Some(&None));
}

#[gpui::test]
fn a_chart_that_appears_under_a_still_pointer_finds_it_on_the_next_frame(cx: &mut TestAppContext) {
    let (seen, view, cx) = host(cx, false);
    cx.simulate_mouse_move(point(px(200.), px(100.)), None, Modifiers::default());
    assert!(seen.borrow().pointers.is_empty());

    view.update(cx, |host, cx| {
        host.shows_chart = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(seen.borrow().pointers.last(), Some(&None));

    cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(
        seen.borrow().pointers.last(),
        Some(&Some(Point::new(70.0, 40.0)))
    );
}

#[gpui::test]
fn a_click_reaches_the_listener_in_frame_coordinates(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    cx.simulate_click(point(px(200.), px(100.)), Modifiers::default());
    assert_eq!(seen.borrow().clicks, [Point::new(70.0, 40.0)]);
    assert_eq!(seen.borrow().centered_clicks, [Point::new(-110.0, -95.0)]);
}

#[gpui::test]
fn a_click_in_the_margin_or_outside_is_ignored(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    cx.simulate_click(point(px(110.), px(100.)), Modifiers::default());
    cx.simulate_click(point(px(50.), px(20.)), Modifiers::default());
    assert!(seen.borrow().clicks.is_empty());
    assert!(seen.borrow().centered_clicks.is_empty());
}

fn drag(start: (f64, f64), current: (f64, f64), ended: bool) -> Drag {
    Drag {
        start: start.into(),
        current: current.into(),
        ended,
        pressed_with: Modifiers::default(),
    }
}

#[gpui::test]
fn a_drag_reports_the_press_and_the_pointer_until_release(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(point(px(200.), px(100.)), left, Modifiers::default());
    cx.simulate_mouse_move(point(px(230.), px(110.)), left, Modifiers::default());
    cx.simulate_mouse_move(point(px(50.), px(20.)), left, Modifiers::default());
    cx.simulate_mouse_up(point(px(60.), px(20.)), left, Modifiers::default());
    cx.simulate_mouse_move(point(px(70.), px(20.)), None, Modifiers::default());
    assert_eq!(
        seen.borrow().drags,
        [
            drag((70.0, 40.0), (100.0, 50.0), false),
            drag((70.0, 40.0), (-80.0, -40.0), false),
            drag((70.0, 40.0), (-70.0, -40.0), true),
        ]
    );
    assert!(seen.borrow().clicks.is_empty());
}

#[gpui::test]
fn a_press_in_the_margin_starts_no_drag(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(point(px(110.), px(100.)), left, Modifiers::default());
    cx.simulate_mouse_move(point(px(200.), px(100.)), left, Modifiers::default());
    cx.simulate_mouse_up(point(px(200.), px(100.)), left, Modifiers::default());
    assert!(seen.borrow().drags.is_empty());
    assert!(seen.borrow().clicks.is_empty());
}

#[gpui::test]
fn a_click_is_a_drag_that_ends_where_it_started(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    cx.simulate_click(point(px(200.), px(100.)), Modifiers::default());
    assert_eq!(
        seen.borrow().drags,
        [drag((70.0, 40.0), (70.0, 40.0), true)]
    );
    assert_eq!(seen.borrow().clicks.len(), 1);
}

#[gpui::test]
fn a_drag_ends_on_the_first_move_without_the_button(cx: &mut TestAppContext) {
    let (seen, _, cx) = host(cx, true);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(point(px(200.), px(100.)), left, Modifiers::default());
    cx.simulate_mouse_move(point(px(210.), px(100.)), None, Modifiers::default());
    cx.simulate_mouse_move(point(px(220.), px(100.)), None, Modifiers::default());
    assert_eq!(
        seen.borrow().drags,
        [drag((70.0, 40.0), (80.0, 40.0), true)]
    );
}

struct Clipping;

impl Render for Clipping {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let chart = chart(|frame| {
            let mut plot = frame.inset(MARGIN);
            let square = Rect::new(-5.0, -5.0, 5.0, 5.0);
            plot.fill(square, gpui::red());
            plot.clipped().fill(square, gpui::red());
            plot.fill(square, gpui::red());
        });
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

#[gpui::test]
fn only_what_a_clipped_frame_draws_is_cut_to_it(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Clipping);
    let (quads, scale) = cx.update(|window, _| (window.painted_quads(), window.scale_factor()));
    let masks: Vec<[f32; 4]> = quads
        .iter()
        .map(|quad| {
            let mask = quad.content_mask.bounds;
            [mask.left(), mask.top(), mask.right(), mask.bottom()].map(|edge| edge.0 / scale)
        })
        .collect();
    assert_eq!(masks.len(), 3);
    assert_eq!(masks[1], [130.0, 60.0, 490.0, 330.0]);
    assert_eq!(masks[0], masks[2]);
    assert!(masks[0][0] <= 0.0 && masks[0][1] <= 0.0);
}

/// Three overlapping red boxes, then a stroked curve, then a blue box.
struct Batched;

impl Render for Batched {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            for step in 0..3 {
                let left = 10.0 * f64::from(step);
                frame.fill(Rect::new(left, 10.0, left + 30.0, 40.0), gpui::red());
            }
            frame.stroke(Circle::new((30.0, 25.0), 20.0), gpui::black());
            frame.fill(Rect::new(20.0, 20.0, 60.0, 60.0), gpui::blue());
        })
    }
}

#[gpui::test]
fn batched_neighbors_keep_their_sequence_and_stay_below_what_follows(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Batched);
    let quads = cx.update(|window, _| window.painted_quads());
    let lefts = |color: gpui::Hsla| -> Vec<(u32, f32)> {
        let painted = quads.iter().filter(|quad| quad.background == color.into());
        painted
            .map(|quad| (quad.order, quad.bounds.left().0))
            .collect()
    };
    let (red, blue) = (lefts(gpui::red()), lefts(gpui::blue()));
    assert_eq!(red.len(), 3);
    assert!(red.iter().all(|(order, _)| *order == red[0].0));
    assert!(red.is_sorted_by(|before, after| before.1 < after.1));
    assert_eq!(blue.len(), 1);
    assert!(blue[0].0 > red[0].0);
}

/// A chart at (100, 50) whose plot area starts at (130, 60), with a red box as a tooltip.
struct Tipped {
    at: Option<(f64, f64)>,
}

impl Render for Tipped {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let at = self.at;
        let chart = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            if let Some(at) = at {
                plot.tooltip(at, div().w(px(40.)).h(px(20.)).bg(gpui::red()));
            }
        });
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

/// Returns the red quads of the last frame, in logical pixels.
fn red_boxes(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .iter()
            .filter(|quad| quad.background == gpui::red().into())
            .map(|quad| quad.bounds.map(|edge| px(edge.0 / scale)))
            .collect()
    })
}

#[gpui::test]
fn a_tooltip_floats_above_and_right_of_its_point(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Tipped {
        at: Some((70.0, 140.0)),
    });
    let [content] = red_boxes(cx)[..] else {
        panic!("expected one tooltip");
    };
    assert_eq!(content.size.width, px(40.));
    let (gap_x, gap_y) = (content.left() - px(200.), px(200.) - content.bottom());
    assert!(gap_x > px(8.) && gap_x < px(24.), "{gap_x:?}");
    assert!(gap_y > px(8.) && gap_y < px(24.), "{gap_y:?}");
}

#[gpui::test]
fn a_tooltip_flips_to_stay_inside_the_window(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Tipped { at: None });
    let window_width = cx.update(|window, _| window.viewport_size().width);
    let x = f64::from(window_width) - 130.0 - 10.0;
    view.update(cx, |tipped, cx| {
        tipped.at = Some((x, -55.0));
        cx.notify();
    });
    cx.run_until_parked();
    let [content] = red_boxes(cx)[..] else {
        panic!("expected one tooltip");
    };
    assert!(content.right() < window_width - px(18.), "{content:?}");
    assert!(content.top() > px(13.), "{content:?}");
}

#[gpui::test]
fn a_tooltip_without_a_finite_point_is_not_shown(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Tipped {
        at: Some((f64::NAN, 10.0)),
    });
    assert!(red_boxes(cx).is_empty());
    view.update(cx, |tipped, cx| {
        tipped.at = None;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(red_boxes(cx).is_empty());
}
