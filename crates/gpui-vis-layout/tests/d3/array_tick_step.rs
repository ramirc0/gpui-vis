//! Ported from d3-array v3.2.5 `test/tickStep-test.js`.

use gpui_vis_layout::scale::tick_step;

#[test]
fn returns_nan_if_any_argument_is_nan() {
    assert!(tick_step(f64::NAN, 1.0, 1.0).is_nan());
    assert!(tick_step(0.0, f64::NAN, 1.0).is_nan());
    assert!(tick_step(0.0, 1.0, f64::NAN).is_nan());
    assert!(tick_step(f64::NAN, f64::NAN, 1.0).is_nan());
    assert!(tick_step(0.0, f64::NAN, f64::NAN).is_nan());
    assert!(tick_step(f64::NAN, 1.0, f64::NAN).is_nan());
    assert!(tick_step(f64::NAN, f64::NAN, f64::NAN).is_nan());
}

#[test]
fn returns_nan_or_0_if_start_equals_stop() {
    assert!(tick_step(1.0, 1.0, -1.0).is_nan());
    assert!(tick_step(1.0, 1.0, 0.0).is_nan());
    assert!(tick_step(1.0, 1.0, f64::NAN).is_nan());
    assert_eq!(tick_step(1.0, 1.0, 1.0), 0.0);
    assert_eq!(tick_step(1.0, 1.0, 10.0), 0.0);
}

#[test]
fn returns_0_or_infinity_if_count_is_not_positive() {
    assert_eq!(tick_step(0.0, 1.0, -1.0), f64::INFINITY);
    assert_eq!(tick_step(0.0, 1.0, 0.0), f64::INFINITY);
}

#[test]
fn returns_0_if_count_is_infinity() {
    assert_eq!(tick_step(0.0, 1.0, f64::INFINITY), 0.0);
}

#[test]
fn returns_approximately_count_plus_1_tickstep_when_start_below_stop() {
    assert_eq!(tick_step(0.0, 1.0, 10.0), 0.1);
    assert_eq!(tick_step(0.0, 1.0, 9.0), 0.1);
    assert_eq!(tick_step(0.0, 1.0, 8.0), 0.1);
    assert_eq!(tick_step(0.0, 1.0, 7.0), 0.2);
    assert_eq!(tick_step(0.0, 1.0, 6.0), 0.2);
    assert_eq!(tick_step(0.0, 1.0, 5.0), 0.2);
    assert_eq!(tick_step(0.0, 1.0, 4.0), 0.2);
    assert_eq!(tick_step(0.0, 1.0, 3.0), 0.5);
    assert_eq!(tick_step(0.0, 1.0, 2.0), 0.5);
    assert_eq!(tick_step(0.0, 1.0, 1.0), 1.0);
    assert_eq!(tick_step(0.0, 10.0, 10.0), 1.0);
    assert_eq!(tick_step(0.0, 10.0, 9.0), 1.0);
    assert_eq!(tick_step(0.0, 10.0, 8.0), 1.0);
    assert_eq!(tick_step(0.0, 10.0, 7.0), 2.0);
    assert_eq!(tick_step(0.0, 10.0, 6.0), 2.0);
    assert_eq!(tick_step(0.0, 10.0, 5.0), 2.0);
    assert_eq!(tick_step(0.0, 10.0, 4.0), 2.0);
    assert_eq!(tick_step(0.0, 10.0, 3.0), 5.0);
    assert_eq!(tick_step(0.0, 10.0, 2.0), 5.0);
    assert_eq!(tick_step(0.0, 10.0, 1.0), 10.0);
    assert_eq!(tick_step(-10.0, 10.0, 10.0), 2.0);
    assert_eq!(tick_step(-10.0, 10.0, 9.0), 2.0);
    assert_eq!(tick_step(-10.0, 10.0, 8.0), 2.0);
    assert_eq!(tick_step(-10.0, 10.0, 7.0), 2.0);
    assert_eq!(tick_step(-10.0, 10.0, 6.0), 5.0);
    assert_eq!(tick_step(-10.0, 10.0, 5.0), 5.0);
    assert_eq!(tick_step(-10.0, 10.0, 4.0), 5.0);
    assert_eq!(tick_step(-10.0, 10.0, 3.0), 5.0);
    assert_eq!(tick_step(-10.0, 10.0, 2.0), 10.0);
    assert_eq!(tick_step(-10.0, 10.0, 1.0), 20.0);
}

#[test]
fn returns_tickstep_stop_start_count() {
    assert_eq!(tick_step(0.0, 1.0, 10.0), -tick_step(1.0, 0.0, 10.0));
    assert_eq!(tick_step(0.0, 1.0, 9.0), -tick_step(1.0, 0.0, 9.0));
    assert_eq!(tick_step(0.0, 1.0, 8.0), -tick_step(1.0, 0.0, 8.0));
    assert_eq!(tick_step(0.0, 1.0, 7.0), -tick_step(1.0, 0.0, 7.0));
    assert_eq!(tick_step(0.0, 1.0, 6.0), -tick_step(1.0, 0.0, 6.0));
    assert_eq!(tick_step(0.0, 1.0, 5.0), -tick_step(1.0, 0.0, 5.0));
    assert_eq!(tick_step(0.0, 1.0, 4.0), -tick_step(1.0, 0.0, 4.0));
    assert_eq!(tick_step(0.0, 1.0, 3.0), -tick_step(1.0, 0.0, 3.0));
    assert_eq!(tick_step(0.0, 1.0, 2.0), -tick_step(1.0, 0.0, 2.0));
    assert_eq!(tick_step(0.0, 1.0, 1.0), -tick_step(1.0, 0.0, 1.0));
    assert_eq!(tick_step(0.0, 10.0, 10.0), -tick_step(10.0, 0.0, 10.0));
    assert_eq!(tick_step(0.0, 10.0, 9.0), -tick_step(10.0, 0.0, 9.0));
    assert_eq!(tick_step(0.0, 10.0, 8.0), -tick_step(10.0, 0.0, 8.0));
    assert_eq!(tick_step(0.0, 10.0, 7.0), -tick_step(10.0, 0.0, 7.0));
    assert_eq!(tick_step(0.0, 10.0, 6.0), -tick_step(10.0, 0.0, 6.0));
    assert_eq!(tick_step(0.0, 10.0, 5.0), -tick_step(10.0, 0.0, 5.0));
    assert_eq!(tick_step(0.0, 10.0, 4.0), -tick_step(10.0, 0.0, 4.0));
    assert_eq!(tick_step(0.0, 10.0, 3.0), -tick_step(10.0, 0.0, 3.0));
    assert_eq!(tick_step(0.0, 10.0, 2.0), -tick_step(10.0, 0.0, 2.0));
    assert_eq!(tick_step(0.0, 10.0, 1.0), -tick_step(10.0, 0.0, 1.0));
    assert_eq!(tick_step(-10.0, 10.0, 10.0), -tick_step(10.0, -10.0, 10.0));
    assert_eq!(tick_step(-10.0, 10.0, 9.0), -tick_step(10.0, -10.0, 9.0));
    assert_eq!(tick_step(-10.0, 10.0, 8.0), -tick_step(10.0, -10.0, 8.0));
    assert_eq!(tick_step(-10.0, 10.0, 7.0), -tick_step(10.0, -10.0, 7.0));
    assert_eq!(tick_step(-10.0, 10.0, 6.0), -tick_step(10.0, -10.0, 6.0));
    assert_eq!(tick_step(-10.0, 10.0, 5.0), -tick_step(10.0, -10.0, 5.0));
    assert_eq!(tick_step(-10.0, 10.0, 4.0), -tick_step(10.0, -10.0, 4.0));
    assert_eq!(tick_step(-10.0, 10.0, 3.0), -tick_step(10.0, -10.0, 3.0));
    assert_eq!(tick_step(-10.0, 10.0, 2.0), -tick_step(10.0, -10.0, 2.0));
    assert_eq!(tick_step(-10.0, 10.0, 1.0), -tick_step(10.0, -10.0, 1.0));
}
