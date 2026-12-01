//! Ported from d3-array v3.2.5 `test/nice-test.js`.

use gpui_vis_layout::scale::nice;

fn assert_pair(actual: (f64, f64), expected: (f64, f64)) {
    let same = |a: f64, b: f64| a == b || (a.is_nan() && b.is_nan());
    assert!(
        same(actual.0, expected.0) && same(actual.1, expected.1),
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn returns_start_stop_if_any_argument_is_nan() {
    assert_pair(nice(f64::NAN, 1.0, 1.0), (f64::NAN, 1.0));
    assert_pair(nice(0.0, f64::NAN, 1.0), (0.0, f64::NAN));
    assert_pair(nice(0.0, 1.0, f64::NAN), (0.0, 1.0));
    assert_pair(nice(f64::NAN, f64::NAN, 1.0), (f64::NAN, f64::NAN));
    assert_pair(nice(0.0, f64::NAN, f64::NAN), (0.0, f64::NAN));
    assert_pair(nice(f64::NAN, 1.0, f64::NAN), (f64::NAN, 1.0));
    assert_pair(nice(f64::NAN, f64::NAN, f64::NAN), (f64::NAN, f64::NAN));
}

#[test]
fn returns_start_stop_if_start_equals_stop() {
    assert_pair(nice(1.0, 1.0, -1.0), (1.0, 1.0));
    assert_pair(nice(1.0, 1.0, 0.0), (1.0, 1.0));
    assert_pair(nice(1.0, 1.0, f64::NAN), (1.0, 1.0));
    assert_pair(nice(1.0, 1.0, 1.0), (1.0, 1.0));
    assert_pair(nice(1.0, 1.0, 10.0), (1.0, 1.0));
}

#[test]
fn returns_start_stop_if_count_is_not_positive() {
    assert_pair(nice(0.0, 1.0, -1.0), (0.0, 1.0));
    assert_pair(nice(0.0, 1.0, 0.0), (0.0, 1.0));
}

#[test]
fn returns_start_stop_if_count_is_infinity() {
    assert_pair(nice(0.0, 1.0, f64::INFINITY), (0.0, 1.0));
}

#[test]
fn returns_the_expected_values() {
    assert_pair(nice(0.132, 0.876, 1000.0), (0.132, 0.876));
    assert_pair(nice(0.132, 0.876, 100.0), (0.13, 0.88));
    assert_pair(nice(0.132, 0.876, 30.0), (0.12, 0.88));
    assert_pair(nice(0.132, 0.876, 10.0), (0.1, 0.9));
    assert_pair(nice(0.132, 0.876, 6.0), (0.1, 0.9));
    assert_pair(nice(0.132, 0.876, 5.0), (0.0, 1.0));
    assert_pair(nice(0.132, 0.876, 1.0), (0.0, 1.0));
    assert_pair(nice(132.0, 876.0, 1000.0), (132.0, 876.0));
    assert_pair(nice(132.0, 876.0, 100.0), (130.0, 880.0));
    assert_pair(nice(132.0, 876.0, 30.0), (120.0, 880.0));
    assert_pair(nice(132.0, 876.0, 10.0), (100.0, 900.0));
    assert_pair(nice(132.0, 876.0, 6.0), (100.0, 900.0));
    assert_pair(nice(132.0, 876.0, 5.0), (0.0, 1000.0));
    assert_pair(nice(132.0, 876.0, 1.0), (0.0, 1000.0));
}

#[test]
fn handles_small_steps_precisely() {
    assert_pair(nice(0.9299999999999999, 1.07, 5000.0), (0.92998, 1.07));
    assert_pair(nice(-1.07, -0.9299999999999999, 5000.0), (-1.07, -0.92998));
    assert_pair(nice(0.929999999999999, 1.07, 5000.0), (0.92998, 1.07));
    assert_pair(nice(-1.07, -0.929999999999999, 5000.0), (-1.07, -0.92998));
    assert_pair(nice(0.92999999999999, 1.07, 5000.0), (0.92998, 1.07));
    assert_pair(nice(-1.07, -0.92999999999999, 5000.0), (-1.07, -0.92998));
    assert_pair(nice(0.930000000000001, 1.07, 5000.0), (0.93, 1.07));
    assert_pair(nice(-1.07, -0.930000000000001, 5000.0), (-1.07, -0.93));
}

#[test]
fn handles_large_steps_precisely() {
    assert_pair(
        nice(0.929999999999999e10, 1.07e10, 5000.0),
        (0.92998e10, 1.07e10),
    );
    assert_pair(
        nice(-1.07e10, -0.929999999999999e10, 5000.0),
        (-1.07e10, -0.92998e10),
    );
}
