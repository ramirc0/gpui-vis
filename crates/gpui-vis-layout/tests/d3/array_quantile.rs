//! Ported from d3-array v3.2.5 `test/quantile-test.js`.
//!
//! Skipped: `quantileSorted` and `quantileIndex`, which are not public here,
//! coercion of strings and dates, and the accessor. A missing `p` is NaN.

use gpui_vis_layout::stats::quantile;

#[test]
fn does_not_require_sorted_input() {
    assert_eq!(quantile([1.0, 2.0, 3.0, 4.0], 0.0), Some(1.0));
    assert_eq!(quantile([1.0, 2.0, 3.0, 4.0], 1.0), Some(4.0));
    assert_eq!(quantile([4.0, 3.0, 2.0, 1.0], 0.0), Some(1.0));
    assert_eq!(quantile([4.0, 3.0, 2.0, 1.0], 1.0), Some(4.0));
}

#[test]
fn uses_the_r7_method() {
    let even = [3.0, 6.0, 7.0, 8.0, 8.0, 10.0, 13.0, 15.0, 16.0, 20.0];
    assert_eq!(quantile(even, 0.0), Some(3.0));
    assert_eq!(quantile(even, 0.25), Some(7.25));
    assert_eq!(quantile(even, 0.5), Some(9.0));
    assert_eq!(quantile(even, 0.75), Some(14.5));
    assert_eq!(quantile(even, 1.0), Some(20.0));
    let odd = [3.0, 6.0, 7.0, 8.0, 8.0, 9.0, 10.0, 13.0, 15.0, 16.0, 20.0];
    assert_eq!(quantile(odd, 0.0), Some(3.0));
    assert_eq!(quantile(odd, 0.25), Some(7.5));
    assert_eq!(quantile(odd, 0.5), Some(9.0));
    assert_eq!(quantile(odd, 0.75), Some(14.0));
    assert_eq!(quantile(odd, 1.0), Some(20.0));
}

#[test]
fn returns_an_exact_value_for_integer_p_values() {
    let data = [1.0, 2.0, 3.0, 4.0];
    assert_eq!(quantile(data, 1.0 / 3.0), Some(2.0));
    assert_eq!(quantile(data, 2.0 / 3.0), Some(3.0));
}

#[test]
fn returns_the_expected_value_for_integer_or_fractional_p() {
    let data = [3.0, 1.0, 2.0, 4.0, 0.0];
    assert_eq!(quantile(data, 0.0 / 4.0), Some(0.0));
    assert_eq!(quantile(data, 0.1 / 4.0), Some(0.1));
    assert_eq!(quantile(data, 1.0 / 4.0), Some(1.0));
    assert_eq!(quantile(data, 1.5 / 4.0), Some(1.5));
    assert_eq!(quantile(data, 2.0 / 4.0), Some(2.0));
    assert_eq!(quantile(data, 2.5 / 4.0), Some(2.5));
    assert_eq!(quantile(data, 3.0 / 4.0), Some(3.0));
    assert_eq!(quantile(data, 3.2 / 4.0), Some(3.2));
    assert_eq!(quantile(data, 4.0 / 4.0), Some(4.0));
}

#[test]
fn returns_the_first_value_for_p_0_and_the_last_for_p_1() {
    let data = [1.0, 2.0, 3.0, 4.0];
    assert_eq!(quantile(data, 0.0), Some(1.0));
    assert_eq!(quantile(data, 1.0), Some(4.0));
}

#[test]
fn returns_nothing_if_p_is_not_a_number() {
    assert_eq!(quantile([1.0, 2.0, 3.0], f64::NAN), None);
}

#[test]
fn handles_one_value_and_none() {
    assert_eq!(quantile([2.0], 0.0), Some(2.0));
    assert_eq!(quantile([2.0], 0.5), Some(2.0));
    assert_eq!(quantile([2.0], 1.0), Some(2.0));
    assert_eq!(quantile([], 0.0), None);
    assert_eq!(quantile([], 0.5), None);
    assert_eq!(quantile([], 1.0), None);
}
