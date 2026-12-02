//! Zooming a chart inside a view with the wheel, a pinch and a drag.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, InputEvent, IntoElement, Modifiers, MouseButton, ParentElement, PinchEvent, Render,
    ScrollDelta, ScrollEvent, Styled, TestAppContext, VisualTestContext, Window, div, point, px,
};
use gpui_vis::{
    Margin, chart, scale,
    zoom::{Axes, AxisZoom, PlaneZoom, Transform},
};

/// What the chart's listeners were told.
#[derive(Default)]
struct Seen {
    x_domains: Vec<(f64, f64)>,
    y_domains: Vec<(f64, f64)>,
    transforms: Vec<Transform>,
}

struct Host {
    seen: Rc<RefCell<Seen>>,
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
        let seen = self.seen.clone();
        let chart = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Linear::new([0.0, 100.0], plot.x_range());
            let y = scale::Linear::new([0.0, 90.0], plot.y_range());
            let (across, up, both) = (seen.clone(), seen.clone(), seen);
            plot.on_zoom_x(&x, move |domain, _, _| {
                across.borrow_mut().x_domains.push(*domain);
            });
            plot.on_zoom_y(&y, move |domain, _, _| {
                up.borrow_mut().y_domains.push(*domain)
            });
            let shifted = Transform {
                scale: 1.0,
                x: 10.0,
                y: 20.0,
            };
            plot.on_zoom(shifted, move |next, _, _| {
                both.borrow_mut().transforms.push(*next);
            });
        });
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

fn host(cx: &mut TestAppContext) -> (Rc<RefCell<Seen>>, &mut VisualTestContext) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (_, cx) = cx.add_window_view({
        let seen = seen.clone();
        move |_, _| Host { seen }
    });
    (seen, cx)
}

fn scroll(cx: &mut VisualTestContext, at: (f32, f32), delta: ScrollDelta) {
    cx.simulate_event(ScrollEvent {
        position: point(px(at.0), px(at.1)),
        delta,
        ..Default::default()
    });
}

/// The middle of the plot area, in the window.
const MIDDLE: (f32, f32) = (310.0, 195.0);

#[gpui::test]
fn scrolling_up_zooms_in_about_the_pointer(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    scroll(cx, MIDDLE, ScrollDelta::Pixels(point(px(0.), px(500.))));
    assert_eq!(seen.borrow().x_domains, [(25.0, 75.0)]);
    assert_eq!(seen.borrow().y_domains, [(22.5, 67.5)]);

    scroll(
        cx,
        (130.0, 60.0),
        ScrollDelta::Pixels(point(px(0.), px(500.))),
    );
    assert_eq!(seen.borrow().x_domains.last(), Some(&(0.0, 50.0)));
    assert_eq!(seen.borrow().y_domains.last(), Some(&(45.0, 90.0)));
}

/// Sends scroll steps at the middle of the plot with no frame drawn between them, as a fast wheel does.
fn scroll_within_one_frame(cx: &mut VisualTestContext, steps: &[ScrollDelta]) {
    cx.update(|window, cx| {
        for delta in steps {
            let step = ScrollEvent {
                position: point(px(MIDDLE.0), px(MIDDLE.1)),
                delta: *delta,
                ..Default::default()
            };
            window.dispatch_event(step.to_platform_input(), cx);
        }
    });
}

#[gpui::test]
fn steps_that_arrive_within_one_frame_add_up(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let twice = ScrollDelta::Pixels(point(px(0.), px(500.)));
    scroll_within_one_frame(cx, &[twice, twice, twice]);
    assert_eq!(
        seen.borrow().x_domains,
        [(25.0, 75.0), (37.5, 62.5), (43.75, 56.25)]
    );
    assert_eq!(seen.borrow().y_domains.last(), Some(&(39.375, 50.625)));
    let last = *seen.borrow().transforms.last().expect("three steps");
    // The plot's middle is (180, 135). It stays put under eight times the scale.
    assert_eq!(last.scale, 8.0);
    assert_eq!(
        last.apply(
            Transform {
                scale: 1.0,
                x: 10.0,
                y: 20.0
            }
            .invert((180.0, 135.0))
        )
        .x,
        180.0
    );
}

#[gpui::test]
fn a_fast_wheel_zooms_as_far_as_its_notches_say(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    // Forty notches of three lines each, all before the next frame.
    let notch = ScrollDelta::Lines(point(0., 3.));
    scroll_within_one_frame(cx, &[notch; 40]);
    let (low, high) = *seen.borrow().x_domains.last().expect("forty steps");
    let expected = 100.0 / (0.002 * 20.0 * 3.0 * 40.0f64).exp2();
    assert!(
        ((high - low) - expected).abs() < 1e-9 * expected,
        "{low} to {high}"
    );
    assert!(((low + high) / 2.0 - 50.0).abs() < 1e-9);
}

#[gpui::test]
fn sideways_steps_within_one_frame_add_up(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let aside = ScrollDelta::Pixels(point(px(36.), px(0.)));
    scroll_within_one_frame(cx, &[aside, aside]);
    assert_eq!(seen.borrow().x_domains, [(-10.0, 90.0), (-20.0, 80.0)]);
}

#[gpui::test]
fn scrolling_down_zooms_out(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    scroll(cx, MIDDLE, ScrollDelta::Pixels(point(px(0.), px(-500.))));
    assert_eq!(seen.borrow().x_domains, [(-50.0, 150.0)]);
}

#[gpui::test]
fn a_wheel_line_counts_as_twenty_pixels(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    scroll(cx, MIDDLE, ScrollDelta::Lines(point(0., 25.)));
    assert_eq!(seen.borrow().x_domains, [(25.0, 75.0)]);
}

#[gpui::test]
fn scrolling_sideways_pans_the_x_domain_only(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    scroll(cx, MIDDLE, ScrollDelta::Pixels(point(px(36.), px(0.))));
    assert_eq!(seen.borrow().x_domains, [(-10.0, 90.0)]);
    assert_eq!(seen.borrow().y_domains, [(0.0, 90.0)]);
}

#[gpui::test]
fn a_pinch_zooms_by_its_delta(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    cx.simulate_event(PinchEvent {
        position: point(px(MIDDLE.0), px(MIDDLE.1)),
        delta: 1.0,
        ..Default::default()
    });
    assert_eq!(seen.borrow().x_domains, [(25.0, 75.0)]);
}

#[gpui::test]
fn scrolling_over_the_margin_is_ignored(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    scroll(
        cx,
        (110.0, 195.0),
        ScrollDelta::Pixels(point(px(0.), px(500.))),
    );
    scroll(
        cx,
        (50.0, 20.0),
        ScrollDelta::Pixels(point(px(0.), px(500.))),
    );
    assert!(seen.borrow().x_domains.is_empty());
    assert!(seen.borrow().transforms.is_empty());
}

#[gpui::test]
fn a_transform_zooms_about_the_pointer_and_pans_with_a_drag(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    scroll(
        cx,
        (230.0, 100.0),
        ScrollDelta::Pixels(point(px(0.), px(500.))),
    );
    let zoomed = Transform {
        scale: 2.0,
        x: -80.0,
        y: 0.0,
    };
    assert_eq!(seen.borrow().transforms, [zoomed]);

    let left = MouseButton::Left;
    cx.simulate_mouse_down(point(px(200.), px(100.)), left, Modifiers::default());
    cx.simulate_mouse_move(point(px(215.), px(95.)), left, Modifiers::default());
    cx.simulate_mouse_up(point(px(220.), px(90.)), left, Modifiers::default());
    let panned = |x, y| Transform { scale: 1.0, x, y };
    assert_eq!(
        seen.borrow().transforms[1..],
        [panned(25.0, 15.0), panned(30.0, 10.0)]
    );
}

/// A plot that zooms both ways, and a strip under it, as wide, that zooms along x only.
struct Planes {
    seen: Rc<RefCell<Vec<PlaneZoom>>>,
}

impl Render for Planes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (in_plot, in_strip) = (self.seen.clone(), self.seen.clone());
        let chart = chart(move |frame| {
            let start = PlaneZoom::IDENTITY;
            let under = Margin {
                top: 280.0,
                right: 10.0,
                bottom: 0.0,
                left: 30.0,
            };
            frame
                .inset(under)
                .on_zoom_along(start, Axes::X, move |next, _, _| {
                    in_strip.borrow_mut().push(*next);
                });
            frame
                .inset(MARGIN)
                .on_zoom_along(start, Axes::Both, move |next, _, _| {
                    in_plot.borrow_mut().push(*next);
                });
        });
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

#[gpui::test]
fn a_scroll_over_the_strip_under_the_plot_zooms_x_alone(cx: &mut TestAppContext) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = cx.add_window_view({
        let seen = seen.clone();
        move |_, _| Planes { seen }
    });
    let twice = ScrollDelta::Pixels(point(px(0.), px(500.)));
    // The strip spans 280 to 300 down the chart, which starts at (100, 50).
    scroll(cx, (310.0, 340.0), twice);
    let along_x = *seen.borrow().last().expect("a step over the strip");
    assert_eq!((along_x.x.scale, along_x.y), (2.0, AxisZoom::IDENTITY));
    assert_eq!(along_x.x.invert(180.0), 180.0);

    scroll(cx, MIDDLE, twice);
    let both = *seen.borrow().last().expect("a step over the plot");
    assert_eq!((both.x.scale, both.y.scale), (2.0, 2.0));
    assert_eq!(
        both.invert((180.0, 135.0)),
        gpui_vis::Point::new(180.0, 135.0)
    );
}

#[gpui::test]
fn a_drag_over_the_strip_pans_x_alone(cx: &mut TestAppContext) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = cx.add_window_view({
        let seen = seen.clone();
        move |_, _| Planes { seen }
    });
    let none = Modifiers::default();
    cx.simulate_mouse_down(point(px(310.), px(340.)), MouseButton::Left, none);
    cx.simulate_mouse_move(point(px(350.), px(330.)), MouseButton::Left, none);
    let panned = *seen.borrow().last().expect("a drag over the strip");
    assert_eq!((panned.x.shift, panned.y.shift), (40.0, 0.0));
    assert_eq!(panned.x.scale, 1.0);
}

#[gpui::test]
fn a_drag_pressed_with_shift_does_not_pan(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(point(px(200.), px(100.)), left, Modifiers::shift());
    cx.simulate_mouse_move(point(px(215.), px(95.)), left, Modifiers::shift());
    cx.simulate_mouse_up(point(px(220.), px(90.)), left, Modifiers::shift());
    assert_eq!(seen.borrow().transforms, []);
}
