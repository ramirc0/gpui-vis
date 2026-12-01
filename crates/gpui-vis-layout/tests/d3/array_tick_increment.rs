//! Ported from d3-array v3.2.5 `test/tickIncrement-test.js`.

use gpui_vis_layout::scale::tick_increment;

#[test]
fn returns_nan_if_any_argument_is_nan() {
    assert!(tick_increment(f64::NAN, 1.0, 1.0).is_nan());
    assert!(tick_increment(0.0, f64::NAN, 1.0).is_nan());
    assert!(tick_increment(0.0, 1.0, f64::NAN).is_nan());
    assert!(tick_increment(f64::NAN, f64::NAN, 1.0).is_nan());
    assert!(tick_increment(0.0, f64::NAN, f64::NAN).is_nan());
    assert!(tick_increment(f64::NAN, 1.0, f64::NAN).is_nan());
    assert!(tick_increment(f64::NAN, f64::NAN, f64::NAN).is_nan());
}

#[test]
fn returns_nan_or_infinity_if_start_equals_stop() {
    assert!(tick_increment(1.0, 1.0, -1.0).is_nan());
    assert!(tick_increment(1.0, 1.0, 0.0).is_nan());
    assert!(tick_increment(1.0, 1.0, f64::NAN).is_nan());
    assert_eq!(tick_increment(1.0, 1.0, 1.0), f64::NEG_INFINITY);
    assert_eq!(tick_increment(1.0, 1.0, 10.0), f64::NEG_INFINITY);
}

#[test]
fn returns_0_or_infinity_if_count_is_not_positive() {
    assert_eq!(tick_increment(0.0, 1.0, -1.0), f64::INFINITY);
    assert_eq!(tick_increment(0.0, 1.0, 0.0), f64::INFINITY);
}

#[test]
fn returns_infinity_if_count_is_infinity() {
    assert_eq!(tick_increment(0.0, 1.0, f64::INFINITY), f64::NEG_INFINITY);
}

#[test]
fn returns_approximately_count_plus_1_tickincrement_when_start_below_stop() {
    assert_eq!(tick_increment(0.0, 1.0, 10.0), -10.0);
    assert_eq!(tick_increment(0.0, 1.0, 9.0), -10.0);
    assert_eq!(tick_increment(0.0, 1.0, 8.0), -10.0);
    assert_eq!(tick_increment(0.0, 1.0, 7.0), -5.0);
    assert_eq!(tick_increment(0.0, 1.0, 6.0), -5.0);
    assert_eq!(tick_increment(0.0, 1.0, 5.0), -5.0);
    assert_eq!(tick_increment(0.0, 1.0, 4.0), -5.0);
    assert_eq!(tick_increment(0.0, 1.0, 3.0), -2.0);
    assert_eq!(tick_increment(0.0, 1.0, 2.0), -2.0);
    assert_eq!(tick_increment(0.0, 1.0, 1.0), 1.0);
    assert_eq!(tick_increment(0.0, 10.0, 10.0), 1.0);
    assert_eq!(tick_increment(0.0, 10.0, 9.0), 1.0);
    assert_eq!(tick_increment(0.0, 10.0, 8.0), 1.0);
    assert_eq!(tick_increment(0.0, 10.0, 7.0), 2.0);
    assert_eq!(tick_increment(0.0, 10.0, 6.0), 2.0);
    assert_eq!(tick_increment(0.0, 10.0, 5.0), 2.0);
    assert_eq!(tick_increment(0.0, 10.0, 4.0), 2.0);
    assert_eq!(tick_increment(0.0, 10.0, 3.0), 5.0);
    assert_eq!(tick_increment(0.0, 10.0, 2.0), 5.0);
    assert_eq!(tick_increment(0.0, 10.0, 1.0), 10.0);
    assert_eq!(tick_increment(-10.0, 10.0, 10.0), 2.0);
    assert_eq!(tick_increment(-10.0, 10.0, 9.0), 2.0);
    assert_eq!(tick_increment(-10.0, 10.0, 8.0), 2.0);
    assert_eq!(tick_increment(-10.0, 10.0, 7.0), 2.0);
    assert_eq!(tick_increment(-10.0, 10.0, 6.0), 5.0);
    assert_eq!(tick_increment(-10.0, 10.0, 5.0), 5.0);
    assert_eq!(tick_increment(-10.0, 10.0, 4.0), 5.0);
    assert_eq!(tick_increment(-10.0, 10.0, 3.0), 5.0);
    assert_eq!(tick_increment(-10.0, 10.0, 2.0), 10.0);
    assert_eq!(tick_increment(-10.0, 10.0, 1.0), 20.0);
}
