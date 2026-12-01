//! Ported from d3-shape v3.2.1 `test/curve/step-test.js`, `stepBefore-test.js` and `stepAfter-test.js`.
//!
//! Skipped: nothing.

use gpui_vis_layout::shape::{Curve, area, line};

use crate::support::assert_path;

#[test]
fn line_step_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::Step)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::Step), "M0,1Z");
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0)], Curve::Step),
        "M0,1L1,1L1,3L2,3",
    );
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], Curve::Step),
        "M0,1L1,1L1,3L3,3L3,5L4,5",
    );
}

#[test]
fn area_step_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::Step)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::Step), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0)], 0.0, Curve::Step),
        "M0,1L1,1L1,3L2,3L2,0L1,0L1,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], 0.0, Curve::Step),
        "M0,1L1,1L1,3L3,3L3,5L4,5L4,0L3,0L3,0L1,0L1,0L0,0Z",
    );
}

#[test]
fn line_step_before_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::StepBefore)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::StepBefore), "M0,1Z");
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0)], Curve::StepBefore),
        "M0,1L0,3L2,3",
    );
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], Curve::StepBefore),
        "M0,1L0,3L2,3L2,5L4,5",
    );
}

#[test]
fn area_step_before_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::StepBefore)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::StepBefore), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0)], 0.0, Curve::StepBefore),
        "M0,1L0,3L2,3L2,0L0,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], 0.0, Curve::StepBefore),
        "M0,1L0,3L2,3L2,5L4,5L4,0L2,0L2,0L0,0L0,0Z",
    );
}

#[test]
fn line_step_after_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::StepAfter)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::StepAfter), "M0,1Z");
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0)], Curve::StepAfter),
        "M0,1L2,1L2,3",
    );
    assert_path(
        &line([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], Curve::StepAfter),
        "M0,1L2,1L2,3L4,3L4,5",
    );
}

#[test]
fn area_step_after_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::StepAfter)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::StepAfter), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0)], 0.0, Curve::StepAfter),
        "M0,1L2,1L2,3L2,0L2,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], 0.0, Curve::StepAfter),
        "M0,1L2,1L2,3L4,3L4,5L4,0L4,0L2,0L2,0L0,0Z",
    );
}
