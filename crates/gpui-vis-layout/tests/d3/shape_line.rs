//! Ported from d3-shape v3.2.1 `test/line-test.js` and `test/curve/linear-test.js`.
//!
//! Skipped: accessor, context and digits tests. `line` takes points and returns a path.
//! The gap tests are ours: a non-finite point stands in for d3's `defined`.

use gpui_vis_layout::shape::{Curve, line};

use crate::support::assert_path;

const GAP: (f64, f64) = (f64::NAN, f64::NAN);

#[test]
fn returns_a_default_line_shape() {
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], Curve::default()),
        "M0,1L2,3L4,5",
    );
}

#[test]
fn curve_linear_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::Linear)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::Linear), "M0,1Z");
    assert_path(&line([(0.0, 1.0), (2.0, 3.0)], Curve::Linear), "M0,1L2,3");
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], Curve::Linear),
        "M0,1L2,3L4,5",
    );
}

#[test]
fn a_non_finite_point_splits_the_line() {
    let points = [(0.0, 1.0), (2.0, 3.0), GAP, (4.0, 5.0), (6.0, 7.0)];
    assert_path(&line(points, Curve::Linear), "M0,1L2,3M4,5L6,7");
    let points = [(0.0, 1.0), (2.0, f64::INFINITY), (4.0, 5.0), (6.0, 7.0)];
    assert_path(&line(points, Curve::Linear), "M0,1ZM4,5L6,7");
}

#[test]
fn leading_trailing_and_repeated_gaps_add_nothing() {
    let points = [
        GAP,
        (0.0, 1.0),
        (2.0, 3.0),
        GAP,
        GAP,
        (4.0, 5.0),
        (6.0, 7.0),
        GAP,
    ];
    assert_path(&line(points, Curve::Linear), "M0,1L2,3M4,5L6,7");
    assert!(line([GAP, GAP], Curve::Linear).elements().is_empty());
}
