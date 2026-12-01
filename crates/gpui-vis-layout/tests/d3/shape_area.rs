//! Ported from d3-shape v3.2.1 `test/area-test.js` and the area test of `test/curve/linear-test.js`.
//!
//! Skipped: accessor, context, coercion and derived-line tests. `area` takes points and a
//! baseline, and `area_between` takes both edges. The gap and two-edge tests are ours.

use gpui_vis_layout::shape::{Curve, area, area_between};

use crate::support::assert_path;

#[test]
fn returns_a_default_area_shape() {
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], 0.0, Curve::default()),
        "M0,1L2,3L4,5L4,0L2,0L0,0Z",
    );
}

#[test]
fn curve_linear_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::Linear)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::Linear), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0)], 0.0, Curve::Linear),
        "M0,1L2,3L2,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], 0.0, Curve::Linear),
        "M0,1L2,3L4,5L4,0L2,0L0,0Z",
    );
}

#[test]
fn x_observes_the_specified_constant() {
    assert_path(
        &area([(0.0, 1.0), (0.0, 3.0), (0.0, 5.0)], 0.0, Curve::Linear),
        "M0,1L0,3L0,5L0,0L0,0L0,0Z",
    );
}

#[test]
fn y_observes_the_specified_function() {
    let points = [(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)];
    assert_path(
        &area_between(points, points, Curve::Linear),
        "M0,1L2,3L4,5L4,5L2,3L0,1Z",
    );
}

#[test]
fn y_observes_the_specified_constant() {
    assert_path(
        &area([(0.0, 0.0), (2.0, 0.0), (4.0, 0.0)], 0.0, Curve::Linear),
        "M0,0L2,0L4,0L4,0L2,0L0,0Z",
    );
}

#[test]
fn the_baseline_sets_the_second_edge() {
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0)], 10.0, Curve::Linear),
        "M0,1L2,3L2,10L0,10Z",
    );
}

#[test]
fn area_between_returns_along_the_lower_points() {
    let lower = [(0.0, 1.0), (2.0, 2.0), (5.0, 3.0)];
    let upper = [(1.0, 4.0), (2.0, 6.0), (4.0, 7.0)];
    assert_path(
        &area_between(lower, upper, Curve::Linear),
        "M1,4L2,6L4,7L5,3L2,2L0,1Z",
    );
}

#[test]
fn area_between_stops_at_the_shorter_edge() {
    let lower = [(0.0, 1.0), (2.0, 2.0)];
    let upper = [(0.0, 4.0), (2.0, 6.0), (4.0, 7.0)];
    assert_path(
        &area_between(lower, upper, Curve::Linear),
        "M0,4L2,6L2,2L0,1Z",
    );
}

#[test]
fn a_non_finite_point_splits_the_area() {
    let points = [
        (0.0, 1.0),
        (2.0, 3.0),
        (3.0, f64::NAN),
        (4.0, 5.0),
        (6.0, 7.0),
    ];
    assert_path(
        &area(points, 0.0, Curve::Linear),
        "M0,1L2,3L2,0L0,0ZM4,5L6,7L6,0L4,0Z",
    );
    let lower = [(0.0, 0.0), (f64::INFINITY, 0.0), (4.0, 0.0)];
    let upper = [(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)];
    assert_path(
        &area_between(lower, upper, Curve::Linear),
        "M0,1L0,0ZM4,5L4,0Z",
    );
}

#[test]
fn gaps_alone_add_nothing() {
    let gap = (f64::NAN, f64::NAN);
    assert!(area([gap, gap], 0.0, Curve::Linear).elements().is_empty());
    assert_path(
        &area([gap, (0.0, 1.0), (2.0, 3.0), gap, gap], 0.0, Curve::Linear),
        "M0,1L2,3L2,0L0,0Z",
    );
}
#[test]
fn curve_sets_the_curve_method() {
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::Cardinal { tension: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3,3,3,3L3,0C3,0,2.333333,0,2,0C1.666667,0,1.333333,0,1,0C0.666667,0,0,0,0,0Z",
    );
}

#[test]
fn curve_cardinal_tension_sets_the_cardinal_spline_tension() {
    let curve = Curve::Cardinal { tension: 0.1 };
    assert!(
        area([] as [(f64, f64); 0], 0.0, curve)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, curve), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0)], 0.0, curve),
        "M0,1L1,3L1,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], 0.0, curve),
        "M0,1C0,1,0.700000,3,1,3C1.300000,3,2,1,2,1L2,0C2,0,1.300000,0,1,0C0.700000,0,0,0,0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)], 0.0, curve),
        "M0,1C0,1,0.700000,3,1,3C1.300000,3,1.700000,1,2,1C2.300000,1,3,3,3,3L3,0C3,0,2.300000,0,2,0C1.700000,0,1.300000,0,1,0C0.700000,0,0,0,0,0Z",
    );
}
