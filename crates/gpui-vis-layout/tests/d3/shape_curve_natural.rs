//! Ported from d3-shape v3.2.1 `test/curve/natural-test.js`.
//!
//! Skipped: nothing.

use gpui_vis_layout::shape::{Curve, area, line};

use crate::support::assert_path;

#[test]
fn line_natural_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::Natural)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::Natural), "M0,1Z");
    assert_path(&line([(0.0, 1.0), (1.0, 3.0)], Curve::Natural), "M0,1L1,3");
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], Curve::Natural),
        "M0,1C0.333333,2,0.666667,3,1,3C1.333333,3,1.666667,2,2,1",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::Natural,
        ),
        "M0,1C0.333333,2.111111,0.666667,3.222222,1,3C1.333333,2.777778,1.666667,1.222222,2,1C2.333333,0.777778,2.666667,1.888889,3,3",
    );
}

#[test]
fn area_natural_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::Natural)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::Natural), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0)], 0.0, Curve::Natural),
        "M0,1L1,3L1,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], 0.0, Curve::Natural),
        "M0,1C0.333333,2,0.666667,3,1,3C1.333333,3,1.666667,2,2,1L2,0C1.666667,0,1.333333,0,1,0C0.666667,0,0.333333,0,0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::Natural,
        ),
        "M0,1C0.333333,2.111111,0.666667,3.222222,1,3C1.333333,2.777778,1.666667,1.222222,2,1C2.333333,0.777778,2.666667,1.888889,3,3L3,0C2.666667,0,2.333333,0,2,0C1.666667,0,1.333333,0,1,0C0.666667,0,0.333333,0,0,0Z",
    );
}
