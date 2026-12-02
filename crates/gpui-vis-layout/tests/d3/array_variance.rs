//! Ported from d3-array v3.2.5 `test/variance-test.js` and `test/deviation-test.js`.
//!
//! Skipped: the accessor forms. `null` and `undefined` are NaN here.

use gpui_vis_layout::stats::{deviation, variance};

const NAN: f64 = f64::NAN;

#[test]
fn variance_returns_the_variance_of_the_specified_numbers() {
    assert_eq!(variance([5.0, 1.0, 2.0, 3.0, 4.0]), Some(2.5));
    assert_eq!(variance([20.0, 3.0]), Some(144.5));
    assert_eq!(variance([3.0, 20.0]), Some(144.5));
}

#[test]
fn variance_ignores_nan() {
    assert_eq!(variance([NAN, 1.0, 2.0, 3.0, 4.0, 5.0]), Some(2.5));
    assert_eq!(variance([1.0, 2.0, 3.0, 4.0, 5.0, NAN]), Some(2.5));
    assert_eq!(variance([10.0, NAN, 3.0, NAN, 5.0, NAN]), Some(13.0));
}

#[test]
fn variance_can_handle_large_numbers_without_overflowing() {
    assert_eq!(variance([f64::MAX, f64::MAX]), Some(0.0));
    assert_eq!(variance([-f64::MAX, -f64::MAX]), Some(0.0));
}

#[test]
fn variance_returns_nothing_for_fewer_than_two_numbers() {
    assert_eq!(variance([1.0]), None);
    assert_eq!(variance([]), None);
    assert_eq!(variance([NAN]), None);
    assert_eq!(variance([NAN, NAN]), None);
}

#[test]
fn deviation_returns_the_standard_deviation_of_the_specified_numbers() {
    assert_eq!(deviation([1.0, 1.0, 1.0, 1.0, 1.0]), Some(0.0));
    assert_eq!(deviation([5.0, 1.0, 2.0, 3.0, 4.0]), Some(2.5_f64.sqrt()));
    assert_eq!(deviation([20.0, 3.0]), Some(144.5_f64.sqrt()));
    assert_eq!(deviation([3.0, 20.0]), Some(144.5_f64.sqrt()));
}

#[test]
fn deviation_ignores_nan() {
    assert_eq!(
        deviation([NAN, 1.0, 2.0, 3.0, 4.0, 5.0]),
        Some(2.5_f64.sqrt())
    );
    assert_eq!(
        deviation([1.0, 2.0, 3.0, 4.0, 5.0, NAN]),
        Some(2.5_f64.sqrt())
    );
    assert_eq!(
        deviation([10.0, NAN, 3.0, NAN, 5.0, NAN]),
        Some(13.0_f64.sqrt())
    );
}

#[test]
fn deviation_can_handle_large_numbers_without_overflowing() {
    assert_eq!(deviation([f64::MAX, f64::MAX]), Some(0.0));
    assert_eq!(deviation([-f64::MAX, -f64::MAX]), Some(0.0));
}

#[test]
fn deviation_returns_nothing_for_fewer_than_two_numbers() {
    assert_eq!(deviation([1.0]), None);
    assert_eq!(deviation([]), None);
    assert_eq!(deviation([NAN]), None);
    assert_eq!(deviation([NAN, NAN]), None);
}
