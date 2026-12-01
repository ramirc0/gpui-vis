//! Ported from d3-scale v4.0.3 `test/pow-test.js` and `test/sqrt-test.js`.
//!
//! Skipped: descending and piecewise domains, non-numeric ranges, custom
//! interpolators, `copy`, and the tick format specifiers that
//! `scale_tick_format.rs` covers.

use gpui_vis_layout::scale::Pow;

use crate::support::assert_close;

const UNIT: (f64, f64) = (0.0, 1.0);

fn values(scale: &Pow, count: usize) -> Vec<f64> {
    scale.ticks(count).iter().map(|tick| tick.value).collect()
}

#[test]
fn maps_a_domain_value_x_to_a_range_value_y() {
    let s = Pow::new([0.0, 1.0], UNIT).exponent(0.5);
    assert_eq!(s.at(0.5), std::f64::consts::FRAC_1_SQRT_2);
}

#[test]
fn maps_an_empty_domain_to_the_middle_of_the_range() {
    assert_eq!(Pow::new([0.0, 0.0], (1.0, 2.0)).at(0.0), 1.5);
    assert_eq!(Pow::new([0.0, 0.0], (2.0, 1.0)).at(1.0), 1.5);
}

#[test]
fn the_default_exponent_maps_linearly() {
    let s = Pow::new([1.0, 2.0], UNIT);
    assert_eq!(s.domain(), (1.0, 2.0));
    assert_eq!(s.at(0.5), -0.5);
    assert_eq!(s.at(1.0), 0.0);
    assert_eq!(s.at(1.5), 0.5);
    assert_eq!(s.at(2.0), 1.0);
    assert_eq!(s.at(2.5), 1.5);
    assert_eq!(s.invert(-0.5), 0.5);
    assert_eq!(s.invert(0.0), 1.0);
    assert_eq!(s.invert(0.5), 1.5);
    assert_eq!(s.invert(1.0), 2.0);
    assert_eq!(s.invert(1.5), 2.5);
}

#[test]
fn invert_maps_a_range_value_y_to_a_domain_value_x() {
    assert_eq!(Pow::new([0.0, 1.0], (1.0, 2.0)).invert(1.5), 0.5);
}

#[test]
fn invert_maps_an_empty_range_to_the_middle_of_the_domain() {
    assert_eq!(Pow::new([1.0, 2.0], (0.0, 0.0)).invert(0.0), 1.5);
}

#[test]
fn exponent_sets_the_exponent_to_the_specified_value() {
    let x = Pow::new([1.0, 2.0], UNIT).exponent(0.5);
    assert_close(x.at(1.0), 0.0);
    assert_close(x.at(1.5), 0.5425821);
    assert_close(x.at(2.0), 1.0);
    let x = x.exponent(2.0);
    assert_close(x.at(1.0), 0.0);
    assert_close(x.at(1.5), 0.41666667);
    assert_close(x.at(2.0), 1.0);
    let x = x.exponent(-1.0);
    assert_close(x.at(1.0), 0.0);
    assert_close(x.at(1.5), 0.6666667);
    assert_close(x.at(2.0), 1.0);
}

#[test]
fn exponent_does_not_change_the_domain_or_range() {
    let x = Pow::new([1.0, 2.0], (3.0, 4.0)).exponent(0.5);
    assert_eq!(x.domain(), (1.0, 2.0));
    assert_eq!(x.range(), (3.0, 4.0));
}

#[test]
fn clamp_is_false_by_default() {
    let s = Pow::new([0.0, 1.0], (10.0, 20.0));
    assert_eq!(s.at(2.0), 30.0);
    assert_eq!(s.at(-1.0), 0.0);
    assert_eq!(s.invert(30.0), 2.0);
    assert_eq!(s.invert(0.0), -1.0);
}

#[test]
fn clamped_restricts_output_values_to_the_range() {
    let s = Pow::new([0.0, 1.0], (10.0, 20.0)).clamped();
    assert_eq!(s.at(2.0), 20.0);
    assert_eq!(s.at(-1.0), 10.0);
}

#[test]
fn clamped_restricts_input_values_to_the_domain() {
    let s = Pow::new([0.0, 1.0], (10.0, 20.0)).clamped();
    assert_eq!(s.invert(30.0), 1.0);
    assert_eq!(s.invert(0.0), 0.0);
}

#[test]
fn nice_extends_the_domain_to_match_the_desired_ticks() {
    let nice = |domain: [f64; 2], count| Pow::new(domain, UNIT).nice_for(count).domain();
    assert_eq!(Pow::new([0.0, 0.96], UNIT).nice().domain(), (0.0, 1.0));
    assert_eq!(Pow::new([0.0, 96.0], UNIT).nice().domain(), (0.0, 100.0));
    assert_eq!(nice([0.0, 0.96], 10), (0.0, 1.0));
    assert_eq!(nice([-0.96, 0.0], 10), (-1.0, 0.0));
    assert_eq!(nice([-96.0, 0.0], 10), (-100.0, 0.0));
    assert_eq!(nice([1.1, 10.9], 10), (1.0, 11.0));
    assert_eq!(nice([0.7, 11.001], 10), (0.0, 12.0));
    assert_eq!(nice([0.0, 0.49], 10), (0.0, 0.5));
    assert_eq!(nice([0.0, 0.0], 10), (0.0, 0.0));
    assert_eq!(nice([0.5, 0.5], 10), (0.5, 0.5));
    assert_eq!(nice([12.0, 87.0], 5), (0.0, 100.0));
    assert_eq!(nice([12.0, 87.0], 10), (10.0, 90.0));
    assert_eq!(nice([12.0, 87.0], 100), (12.0, 87.0));
}

#[test]
fn ticks_returns_the_expected_ticks_for_an_ascending_domain() {
    let s = Pow::new([-100.0, 100.0], UNIT);
    let twenties = [
        -100.0, -80.0, -60.0, -40.0, -20.0, 0.0, 20.0, 40.0, 60.0, 80.0, 100.0,
    ];
    for count in 7..=10 {
        assert_eq!(values(&s, count), twenties);
    }
    for count in 3..=6 {
        assert_eq!(values(&s, count), [-100.0, -50.0, 0.0, 50.0, 100.0]);
    }
    assert_eq!(values(&s, 2), [-100.0, 0.0, 100.0]);
    assert_eq!(values(&s, 1), [0.0]);
    assert!(values(&s, 0).is_empty());
}

#[test]
fn tick_labels_suit_the_ticks() {
    let label = |scale: Pow, count, index: usize| scale.ticks(count).swap_remove(index).label;
    assert_eq!(label(Pow::new([0.0, 1.0], UNIT), 10, 2), "0.2");
    assert_eq!(label(Pow::new([0.0, 1.0], UNIT), 20, 4), "0.20");
    assert_eq!(label(Pow::new([-100.0, 100.0], UNIT), 10, 4), "−20");
}

#[test]
fn clamped_invert_cannot_return_a_value_outside_the_domain() {
    let x = Pow::new([1.0, 20.0], UNIT).exponent(0.5).clamped();
    assert_eq!(x.invert(0.0), 1.0);
    assert_eq!(x.invert(1.0), 20.0);
}

#[test]
fn sqrt_is_a_pow_scale_with_exponent_one_half() {
    let s = Pow::sqrt([0.0, 1.0], UNIT);
    assert_eq!(s, Pow::new([0.0, 1.0], UNIT).exponent(0.5));
    assert_eq!(s.at(0.5), std::f64::consts::FRAC_1_SQRT_2);
    assert_close(s.invert(std::f64::consts::FRAC_1_SQRT_2), 0.5);
}
