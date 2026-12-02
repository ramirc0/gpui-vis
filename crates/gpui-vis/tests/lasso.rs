//! Drawing a lasso over a chart inside a view.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, Modifiers, MouseButton, ParentElement, Render, Styled, TestAppContext,
    VisualTestContext, Window, div, point, px,
};
use gpui_vis::{
    Margin, Point, Theme, chart,
    lasso::{Lasso, LassoDrag},
};

struct Host {
    seen: Rc<RefCell<Vec<LassoDrag>>>,
    drawn: Option<Lasso>,
}

/// The plot area is 360 by 270, with its top left at (130, 60) in the window.
const MARGIN: Margin = Margin {
    top: 10.0,
    right: 10.0,
    bottom: 20.0,
    left: 30.0,
};

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (seen, drawn) = (self.seen.clone(), self.drawn.clone());
        let keep = cx.listener(|host, drag: &LassoDrag, _, cx| {
            host.drawn = (!drag.ended).then(|| drag.lasso.clone());
            cx.notify();
        });
        let chart = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            plot.on_lasso(drawn.as_ref(), move |drag, window, cx| {
                seen.borrow_mut().push(drag.clone());
                keep(drag, window, cx);
            });
        })
        .theme(Theme::light());
        div()
            .pt(px(50.))
            .pl(px(100.))
            .child(chart.w(px(400.)).h(px(300.)))
    }
}

fn host(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<LassoDrag>>>, &mut VisualTestContext) {
    let seen: Rc<RefCell<Vec<LassoDrag>>> = Rc::default();
    let (_, cx) = cx.add_window_view({
        let seen = seen.clone();
        move |_, _| Host { seen, drawn: None }
    });
    (seen, cx)
}

/// Returns a position in the window for one in the plot area's coordinates.
fn in_window((x, y): (f32, f32)) -> gpui::Point<gpui::Pixels> {
    point(px(130. + x), px(60. + y))
}

fn corners(drag: &LassoDrag) -> Vec<Point> {
    drag.lasso.corners().to_vec()
}

#[gpui::test]
fn a_drag_draws_a_lasso_through_the_places_the_pointer_passed(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(in_window((10., 10.)), left, Modifiers::default());
    for to in [(100., 10.), (100., 100.), (10., 100.)] {
        cx.simulate_mouse_move(in_window(to), left, Modifiers::default());
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(in_window((10., 100.)), left, Modifiers::default());

    let seen = seen.borrow();
    let square = [(10.0, 10.0), (100.0, 10.0), (100.0, 100.0), (10.0, 100.0)].map(Point::from);
    assert_eq!(seen.len(), 4);
    assert_eq!(corners(&seen[0]), square[..2]);
    assert_eq!(corners(&seen[2]), square);
    assert!(!seen[2].ended);
    assert_eq!(corners(&seen[3]), square);
    assert!(seen[3].ended);
    assert!(seen[3].lasso.contains((50.0, 50.0)));
    assert!(!seen[3].lasso.contains((150.0, 50.0)));
}

#[gpui::test]
fn a_move_shorter_than_two_pixels_adds_no_corner(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(in_window((10., 10.)), left, Modifiers::default());
    cx.simulate_mouse_move(in_window((50., 10.)), left, Modifiers::default());
    cx.simulate_mouse_move(in_window((51., 10.)), left, Modifiers::default());
    cx.simulate_mouse_up(in_window((51., 10.)), left, Modifiers::default());
    let last = seen.borrow().last().cloned().expect("a drag");
    assert_eq!(
        corners(&last),
        [(10.0, 10.0), (50.0, 10.0)].map(Point::from)
    );
}

#[gpui::test]
fn a_click_reports_a_lasso_that_holds_nothing(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    cx.simulate_click(in_window((40., 40.)), Modifiers::default());
    let seen = seen.borrow();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].ended);
    assert_eq!(corners(&seen[0]), [Point::new(40.0, 40.0)]);
    assert!(!seen[0].lasso.contains((40.0, 40.0)));
}

#[gpui::test]
fn the_next_drag_starts_a_new_lasso(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let left = MouseButton::Left;
    for start in [(10., 10.), (200., 200.)] {
        cx.simulate_mouse_down(in_window(start), left, Modifiers::default());
        cx.simulate_mouse_move(
            in_window((start.0 + 30., start.1)),
            left,
            Modifiers::default(),
        );
        cx.simulate_mouse_up(
            in_window((start.0 + 30., start.1)),
            left,
            Modifiers::default(),
        );
        cx.run_until_parked();
    }
    let last = seen.borrow().last().cloned().expect("a drag");
    assert_eq!(
        corners(&last),
        [(200.0, 200.0), (230.0, 200.0)].map(Point::from)
    );
}

#[gpui::test]
fn a_lasso_stays_inside_its_frame(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(in_window((10., 10.)), left, Modifiers::default());
    for to in [(500., 10.), (500., 400.), (-90., 400.), (-90., -40.)] {
        cx.simulate_mouse_move(in_window(to), left, Modifiers::default());
    }
    cx.simulate_mouse_up(in_window((-90., -40.)), left, Modifiers::default());
    let last = seen.borrow().last().cloned().expect("a drag");
    let expected = [
        (10.0, 10.0),
        (360.0, 10.0),
        (360.0, 270.0),
        (0.0, 270.0),
        (0.0, 0.0),
    ];
    assert_eq!(corners(&last), expected.map(Point::from));
}

#[gpui::test]
fn a_lasso_drag_names_the_keys_held_at_the_press(cx: &mut TestAppContext) {
    let (seen, cx) = host(cx);
    let left = MouseButton::Left;
    cx.simulate_mouse_down(in_window((10., 10.)), left, Modifiers::shift());
    cx.simulate_mouse_move(in_window((50., 10.)), left, Modifiers::default());
    cx.simulate_mouse_up(in_window((50., 10.)), left, Modifiers::default());
    assert!(seen.borrow().iter().all(|drag| drag.pressed_with.shift));
    assert_eq!(seen.borrow().len(), 2);
}
