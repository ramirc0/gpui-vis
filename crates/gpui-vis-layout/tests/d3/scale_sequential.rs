//! Ported from d3-scale v4.0.3 `test/sequential-test.js` and `test/diverging-test.js`.
//!
//! Skipped: coercion, iterables, `copy`, `range`, the interpolator getter,
//! domains that are descending or hold NaN, and `scaleDivergingLog`. A domain
//! is the extent of the values given. `unknown` is `None`.

use gpui_vis_layout::scale::{Diverging, Sequential};

fn identity(t: f64) -> f64 {
    t
}

fn values_of<const N: usize>(get: impl Fn(f64) -> Option<f64>, inputs: [f64; N]) -> [f64; N] {
    inputs.map(|input| get(input).expect("a number has a value"))
}

#[test]
fn sequential_has_the_expected_defaults() {
    let s = Sequential::new([], identity);
    assert_eq!(s.domain(), (0.0, 1.0));
    assert_eq!(
        values_of(|x| s.get(x), [-0.5, 0.0, 0.5, 1.0, 1.5]),
        [-0.5, 0.0, 0.5, 1.0, 1.5]
    );
}

#[test]
fn sequential_clamped_enables_clamping() {
    let s = Sequential::new([0.0, 1.0], identity).clamped();
    assert_eq!(
        values_of(|x| s.get(x), [-0.5, 0.0, 0.5, 1.0, 1.5]),
        [0.0, 0.0, 0.5, 1.0, 1.0]
    );
}

#[test]
fn sequential_maps_nan_to_nothing() {
    let s = Sequential::new([0.0, 1.0], identity);
    assert_eq!(s.get(f64::NAN), None);
    assert_eq!(s.get(0.4), Some(0.4));
}

#[test]
fn sequential_spans_its_domain() {
    let s = Sequential::new([-1.2, 2.4], identity);
    assert_eq!(s.domain(), (-1.2, 2.4));
    assert_eq!(values_of(|x| s.get(x), [-1.2, 0.6, 2.4]), [0.0, 0.5, 1.0]);
}

#[test]
fn sequential_handles_a_degenerate_domain() {
    let s = Sequential::new([2.0, 2.0], identity);
    assert_eq!(s.domain(), (2.0, 2.0));
    assert_eq!(values_of(|x| s.get(x), [-1.2, 0.6, 2.4]), [0.5, 0.5, 0.5]);
}

#[test]
fn sequential_applies_the_interpolator() {
    let s = Sequential::new([0.0, 1.0], |t| t * 2.0);
    assert_eq!(values_of(|x| s.get(x), [-0.5, 0.0, 0.5]), [-1.0, 0.0, 1.0]);
}

#[test]
fn diverging_has_the_expected_defaults() {
    let s = Diverging::new([0.0, 1.0], 0.5, identity);
    assert_eq!(s.domain(), (0.0, 0.5, 1.0));
    assert_eq!(
        values_of(|x| s.get(x), [-0.5, 0.0, 0.5, 1.0, 1.5]),
        [-0.5, 0.0, 0.5, 1.0, 1.5]
    );
}

#[test]
fn diverging_clamped_enables_clamping() {
    let s = Diverging::new([0.0, 1.0], 0.5, identity).clamped();
    assert_eq!(
        values_of(|x| s.get(x), [-0.5, 0.0, 0.5, 1.0, 1.5]),
        [0.0, 0.0, 0.5, 1.0, 1.0]
    );
}

#[test]
fn diverging_gives_each_side_its_own_slope() {
    let s = Diverging::new([-1.2, 2.4], 0.0, identity);
    assert_eq!(s.domain(), (-1.2, 0.0, 2.4));
    assert_eq!(values_of(|x| s.get(x), [-1.2, 0.6, 2.4]), [0.0, 0.625, 1.0]);
}

#[test]
fn diverging_handles_a_degenerate_domain() {
    let s = Diverging::new([2.0, 3.0], 2.0, identity);
    assert_eq!(s.domain(), (2.0, 2.0, 3.0));
    assert_eq!(values_of(|x| s.get(x), [-1.2, 0.6, 2.4]), [0.5, 0.5, 0.7]);
    let s = Diverging::new([1.0, 2.0], 2.0, identity);
    assert_eq!(s.domain(), (1.0, 2.0, 2.0));
    assert_eq!(
        values_of(|x| s.get(x), [-1.0, 0.5, 2.4]),
        [-1.0, -0.25, 0.5]
    );
    let s = Diverging::new([2.0], 2.0, identity);
    assert_eq!(s.domain(), (2.0, 2.0, 2.0));
    assert_eq!(values_of(|x| s.get(x), [-1.0, 0.5, 2.4]), [0.5, 0.5, 0.5]);
}

#[test]
fn diverging_applies_the_interpolator() {
    let s = Diverging::new([0.0, 1.0], 0.5, |t| t * 2.0);
    assert_eq!(values_of(|x| s.get(x), [-0.5, 0.0, 0.5]), [-1.0, 0.0, 1.0]);
}

#[test]
fn diverging_maps_nan_to_nothing() {
    let s = Diverging::new([0.0, 1.0], 0.5, identity);
    assert_eq!(s.get(f64::NAN), None);
    assert_eq!(s.get(0.4), Some(0.4));
}
