//! Ported from d3-array v3.2.5 `test/ticks-test.js`.

use gpui_vis_layout::scale::ticks;

fn reversed(mut ticks: Vec<f64>) -> Vec<f64> {
    ticks.reverse();
    ticks
}

#[test]
fn returns_the_empty_array_if_any_argument_is_nan() {
    assert_eq!(ticks(f64::NAN, 1.0, 1.0), []);
    assert_eq!(ticks(0.0, f64::NAN, 1.0), []);
    assert_eq!(ticks(0.0, 1.0, f64::NAN), []);
    assert_eq!(ticks(f64::NAN, f64::NAN, 1.0), []);
    assert_eq!(ticks(0.0, f64::NAN, f64::NAN), []);
    assert_eq!(ticks(f64::NAN, 1.0, f64::NAN), []);
    assert_eq!(ticks(f64::NAN, f64::NAN, f64::NAN), []);
}

#[test]
fn returns_the_empty_array_if_start_equals_stop_and_count_is_non_positive() {
    assert_eq!(ticks(1.0, 1.0, -1.0), []);
    assert_eq!(ticks(1.0, 1.0, 0.0), []);
    assert_eq!(ticks(1.0, 1.0, f64::NAN), []);
}

#[test]
fn returns_the_empty_array_if_start_equals_stop_and_count_is_positive() {
    assert_eq!(ticks(1.0, 1.0, 1.0), [1.0]);
    assert_eq!(ticks(1.0, 1.0, 10.0), [1.0]);
}

#[test]
fn returns_the_empty_array_if_count_is_not_positive() {
    assert_eq!(ticks(0.0, 1.0, 0.0), []);
    assert_eq!(ticks(0.0, 1.0, -1.0), []);
    assert_eq!(ticks(0.0, 1.0, f64::NAN), []);
}

#[test]
fn returns_the_empty_array_if_count_is_infinity() {
    assert_eq!(ticks(0.0, 1.0, f64::INFINITY), []);
}

#[test]
fn does_not_include_negative_zero() {
    assert_eq!(1.0 / ticks(-1.0, 0.0, 5.0).pop().unwrap(), f64::INFINITY);
}

#[test]
fn remains_within_the_domain() {
    assert_eq!(ticks(0.0, 2.2, 3.0), [0.0, 1.0, 2.0]);
}

#[test]
fn returns_approximately_count_plus_1_ticks_when_start_below_stop() {
    assert_eq!(
        ticks(0.0, 1.0, 10.0),
        [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]
    );
    assert_eq!(
        ticks(0.0, 1.0, 9.0),
        [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]
    );
    assert_eq!(
        ticks(0.0, 1.0, 8.0),
        [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]
    );
    assert_eq!(ticks(0.0, 1.0, 7.0), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!(ticks(0.0, 1.0, 6.0), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!(ticks(0.0, 1.0, 5.0), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!(ticks(0.0, 1.0, 4.0), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!(ticks(0.0, 1.0, 3.0), [0.0, 0.5, 1.0]);
    assert_eq!(ticks(0.0, 1.0, 2.0), [0.0, 0.5, 1.0]);
    assert_eq!(ticks(0.0, 1.0, 1.0), [0.0, 1.0]);
    assert_eq!(
        ticks(0.0, 10.0, 10.0),
        [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]
    );
    assert_eq!(
        ticks(0.0, 10.0, 9.0),
        [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]
    );
    assert_eq!(
        ticks(0.0, 10.0, 8.0),
        [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]
    );
    assert_eq!(ticks(0.0, 10.0, 7.0), [0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    assert_eq!(ticks(0.0, 10.0, 6.0), [0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    assert_eq!(ticks(0.0, 10.0, 5.0), [0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    assert_eq!(ticks(0.0, 10.0, 4.0), [0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    assert_eq!(ticks(0.0, 10.0, 3.0), [0.0, 5.0, 10.0]);
    assert_eq!(ticks(0.0, 10.0, 2.0), [0.0, 5.0, 10.0]);
    assert_eq!(ticks(0.0, 10.0, 1.0), [0.0, 10.0]);
    assert_eq!(
        ticks(-10.0, 10.0, 10.0),
        [-10.0, -8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
    );
    assert_eq!(
        ticks(-10.0, 10.0, 9.0),
        [-10.0, -8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
    );
    assert_eq!(
        ticks(-10.0, 10.0, 8.0),
        [-10.0, -8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
    );
    assert_eq!(
        ticks(-10.0, 10.0, 7.0),
        [-10.0, -8.0, -6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
    );
    assert_eq!(ticks(-10.0, 10.0, 6.0), [-10.0, -5.0, 0.0, 5.0, 10.0]);
    assert_eq!(ticks(-10.0, 10.0, 5.0), [-10.0, -5.0, 0.0, 5.0, 10.0]);
    assert_eq!(ticks(-10.0, 10.0, 4.0), [-10.0, -5.0, 0.0, 5.0, 10.0]);
    assert_eq!(ticks(-10.0, 10.0, 3.0), [-10.0, -5.0, 0.0, 5.0, 10.0]);
    assert_eq!(ticks(-10.0, 10.0, 2.0), [-10.0, 0.0, 10.0]);
    assert_eq!(ticks(-10.0, 10.0, 1.0), [0.0]);
}

#[test]
fn returns_the_reverse_of_ticks_stop_start_count() {
    assert_eq!(ticks(1.0, 0.0, 10.0), reversed(ticks(0.0, 1.0, 10.0)));
    assert_eq!(ticks(1.0, 0.0, 9.0), reversed(ticks(0.0, 1.0, 9.0)));
    assert_eq!(ticks(1.0, 0.0, 8.0), reversed(ticks(0.0, 1.0, 8.0)));
    assert_eq!(ticks(1.0, 0.0, 7.0), reversed(ticks(0.0, 1.0, 7.0)));
    assert_eq!(ticks(1.0, 0.0, 6.0), reversed(ticks(0.0, 1.0, 6.0)));
    assert_eq!(ticks(1.0, 0.0, 5.0), reversed(ticks(0.0, 1.0, 5.0)));
    assert_eq!(ticks(1.0, 0.0, 4.0), reversed(ticks(0.0, 1.0, 4.0)));
    assert_eq!(ticks(1.0, 0.0, 3.0), reversed(ticks(0.0, 1.0, 3.0)));
    assert_eq!(ticks(1.0, 0.0, 2.0), reversed(ticks(0.0, 1.0, 2.0)));
    assert_eq!(ticks(1.0, 0.0, 1.0), reversed(ticks(0.0, 1.0, 1.0)));
    assert_eq!(ticks(10.0, 0.0, 10.0), reversed(ticks(0.0, 10.0, 10.0)));
    assert_eq!(ticks(10.0, 0.0, 9.0), reversed(ticks(0.0, 10.0, 9.0)));
    assert_eq!(ticks(10.0, 0.0, 8.0), reversed(ticks(0.0, 10.0, 8.0)));
    assert_eq!(ticks(10.0, 0.0, 7.0), reversed(ticks(0.0, 10.0, 7.0)));
    assert_eq!(ticks(10.0, 0.0, 6.0), reversed(ticks(0.0, 10.0, 6.0)));
    assert_eq!(ticks(10.0, 0.0, 5.0), reversed(ticks(0.0, 10.0, 5.0)));
    assert_eq!(ticks(10.0, 0.0, 4.0), reversed(ticks(0.0, 10.0, 4.0)));
    assert_eq!(ticks(10.0, 0.0, 3.0), reversed(ticks(0.0, 10.0, 3.0)));
    assert_eq!(ticks(10.0, 0.0, 2.0), reversed(ticks(0.0, 10.0, 2.0)));
    assert_eq!(ticks(10.0, 0.0, 1.0), reversed(ticks(0.0, 10.0, 1.0)));
    assert_eq!(ticks(10.0, -10.0, 10.0), reversed(ticks(-10.0, 10.0, 10.0)));
    assert_eq!(ticks(10.0, -10.0, 9.0), reversed(ticks(-10.0, 10.0, 9.0)));
    assert_eq!(ticks(10.0, -10.0, 8.0), reversed(ticks(-10.0, 10.0, 8.0)));
    assert_eq!(ticks(10.0, -10.0, 7.0), reversed(ticks(-10.0, 10.0, 7.0)));
    assert_eq!(ticks(10.0, -10.0, 6.0), reversed(ticks(-10.0, 10.0, 6.0)));
    assert_eq!(ticks(10.0, -10.0, 5.0), reversed(ticks(-10.0, 10.0, 5.0)));
    assert_eq!(ticks(10.0, -10.0, 4.0), reversed(ticks(-10.0, 10.0, 4.0)));
    assert_eq!(ticks(10.0, -10.0, 3.0), reversed(ticks(-10.0, 10.0, 3.0)));
    assert_eq!(ticks(10.0, -10.0, 2.0), reversed(ticks(-10.0, 10.0, 2.0)));
    assert_eq!(ticks(10.0, -10.0, 1.0), reversed(ticks(-10.0, 10.0, 1.0)));
}

#[test]
fn handles_precision_problems() {
    assert_eq!(
        ticks(0.98, 1.14, 10.0),
        [0.98, 1.0, 1.02, 1.04, 1.06, 1.08, 1.1, 1.12, 1.14]
    );
}

#[test]
fn tries_to_return_at_least_one_tick_if_count_at_least_0_5() {
    assert_eq!(ticks(1.0, 364.0, 0.1), []);
    assert_eq!(ticks(1.0, 364.0, 0.499), []);
    assert_eq!(ticks(1.0, 364.0, 0.5), [200.0]);
    assert_eq!(ticks(1.0, 364.0, 1.0), [200.0]);
    assert_eq!(ticks(1.0, 364.0, 1.5), [200.0]);
    assert_eq!(ticks(1.0, 499.0, 1.0), [200.0, 400.0]);
    assert_eq!(ticks(364.0, 1.0, 0.5), [200.0]);
    assert_eq!(ticks(0.001, 0.364, 0.5), [0.2]);
    assert_eq!(ticks(0.364, 0.001, 0.5), [0.2]);
    assert_eq!(ticks(-1.0, -364.0, 0.5), [-200.0]);
    assert_eq!(ticks(-364.0, -1.0, 0.5), [-200.0]);
    assert_eq!(ticks(-0.001, -0.364, 0.5), [-0.2]);
    assert_eq!(ticks(-0.364, -0.001, 0.5), [-0.2]);
}
