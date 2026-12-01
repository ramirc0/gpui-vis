//! Ported from d3-format v3.1.3 `test/precisionFixed-test.js`,
//! `test/precisionPrefix-test.js` and `test/precisionRound-test.js`.
//!
//! Where d3 returns NaN, these return `None`.

use gpui_vis_layout::format::{precision_fixed, precision_prefix, precision_round};

fn power_of_ten(exponent: i32) -> f64 {
    format!("1e{exponent}").parse().unwrap()
}

#[test]
fn precision_fixed_returns_the_expected_value() {
    assert_eq!(precision_fixed(8.9), Some(0));
    assert_eq!(precision_fixed(1.1), Some(0));
    assert_eq!(precision_fixed(0.89), Some(1));
    assert_eq!(precision_fixed(0.11), Some(1));
    assert_eq!(precision_fixed(0.089), Some(2));
    assert_eq!(precision_fixed(0.011), Some(2));
}

#[test]
fn precision_fixed_of_zero_or_a_non_finite_step_is_none() {
    for step in [0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(precision_fixed(step), None);
    }
}

#[test]
fn precision_prefix_returns_zero_if_step_has_the_same_units_as_value() {
    for i in (-24..=24).step_by(3) {
        for j in i..i + 3 {
            assert_eq!(
                precision_prefix(power_of_ten(i), power_of_ten(j)),
                Some(0),
                "1e{i} and 1e{j}"
            );
        }
    }
}

#[test]
fn precision_prefix_returns_greater_than_zero_if_fractional_digits_are_needed() {
    for i in (-24..=24).step_by(3) {
        for j in i - 4..i {
            assert_eq!(
                precision_prefix(power_of_ten(j), power_of_ten(i)),
                Some((i - j) as usize),
                "1e{j} and 1e{i}"
            );
        }
    }
}

#[test]
fn precision_prefix_returns_the_expected_precision_when_value_is_less_than_one_yocto() {
    assert_eq!(precision_prefix(1e-24, 1e-24), Some(0));
    assert_eq!(precision_prefix(1e-25, 1e-25), Some(1));
    assert_eq!(precision_prefix(1e-26, 1e-26), Some(2));
    assert_eq!(precision_prefix(1e-27, 1e-27), Some(3));
    assert_eq!(precision_prefix(1e-28, 1e-28), Some(4));
}

#[test]
fn precision_prefix_returns_the_expected_precision_when_value_is_greater_than_one_yotta() {
    assert_eq!(precision_prefix(1e24, 1e24), Some(0));
    assert_eq!(precision_prefix(1e24, 1e25), Some(0));
    assert_eq!(precision_prefix(1e24, 1e26), Some(0));
    assert_eq!(precision_prefix(1e24, 1e27), Some(0));
    assert_eq!(precision_prefix(1e23, 1e27), Some(1));
}

#[test]
fn precision_prefix_of_zero_or_a_non_finite_step_is_none() {
    for step in [0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(precision_prefix(step, 1.0), None);
    }
}

#[test]
fn precision_round_returns_the_expected_value() {
    assert_eq!(precision_round(0.1, 1.1), Some(2));
    assert_eq!(precision_round(0.01, 0.99), Some(2));
    assert_eq!(precision_round(0.01, 1.00), Some(2));
    assert_eq!(precision_round(0.01, 1.01), Some(3));
}

#[test]
fn precision_round_of_zero_or_a_non_finite_step_is_none() {
    for step in [0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(precision_round(step, 1.0), None);
    }
}
