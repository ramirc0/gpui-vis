//! Ported from d3-shape v3.2.1 `test/curve/bumpX-test.js` and `bumpY-test.js`.
//!
//! Skipped: nothing.

use gpui_vis_layout::shape::{Curve, area, line};

use crate::support::assert_path;

#[test]
fn line_bump_x_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::BumpX)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::BumpX), "M0,1Z");
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0)], Curve::BumpX),
        "M0,1C0.500000,1,0.500000,3,1,3",
    );
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], Curve::BumpX),
        "M0,1C0.500000,1,0.500000,3,1,3C1.500000,3,1.500000,1,2,1",
    );
}

#[test]
fn area_bump_x_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::BumpX)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::BumpX), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0)], 0.0, Curve::BumpX),
        "M0,1C0.500000,1,0.500000,3,1,3L1,0C0.500000,0,0.500000,0,0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], 0.0, Curve::BumpX),
        "M0,1C0.500000,1,0.500000,3,1,3C1.500000,3,1.500000,1,2,1L2,0C1.500000,0,1.500000,0,1,0C0.500000,0,0.500000,0,0,0Z",
    );
}

#[test]
fn line_bump_y_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::BumpY)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::BumpY), "M0,1Z");
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0)], Curve::BumpY),
        "M0,1C0,2,1,2,1,3",
    );
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], Curve::BumpY),
        "M0,1C0,2,1,2,1,3C1,2,2,2,2,1",
    );
}

#[test]
fn area_bump_y_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::BumpY)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::BumpY), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0)], 0.0, Curve::BumpY),
        "M0,1C0,2,1,2,1,3L1,0C1,0,0,0,0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], 0.0, Curve::BumpY),
        "M0,1C0,2,1,2,1,3C1,2,2,2,2,1L2,0C2,0,1,0,1,0C1,0,0,0,0,0Z",
    );
}
