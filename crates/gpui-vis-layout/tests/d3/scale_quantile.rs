//! Ported from d3-scale v4.0.3 `test/quantile-test.js`.
//!
//! Skipped: `unknown`, coercion, iterables, the sorted domain accessor, and
//! extents looked up by range value. `extent` takes the index of the value.
//! NaN maps to `None`.

use gpui_vis_layout::scale::Threshold;

const SAMPLE: [f64; 10] = [3.0, 6.0, 7.0, 8.0, 8.0, 10.0, 13.0, 15.0, 16.0, 20.0];
const ODD_SAMPLE: [f64; 11] = [3.0, 6.0, 7.0, 8.0, 8.0, 9.0, 10.0, 13.0, 15.0, 16.0, 20.0];

fn values_of<const N: usize>(scale: &Threshold<i32>, inputs: [f64; N]) -> [i32; N] {
    inputs.map(|input| *scale.get(input).expect("a number has a value"))
}

#[test]
fn uses_the_r7_algorithm_to_compute_quantiles() {
    for sample in [&SAMPLE[..], &ODD_SAMPLE[..]] {
        let s = Threshold::quantile(sample.iter().copied(), [0, 1, 2, 3]);
        assert_eq!(values_of(&s, [3.0, 6.0, 6.9, 7.0, 7.1]), [0; 5]);
        assert_eq!(values_of(&s, [8.0, 8.9]), [1; 2]);
        assert_eq!(values_of(&s, [9.0, 9.1, 10.0, 13.0]), [2; 4]);
        assert_eq!(values_of(&s, [14.9, 15.0, 15.1, 16.0, 20.0]), [3; 5]);
    }
}

#[test]
fn nan_maps_to_nothing() {
    let s = Threshold::quantile(SAMPLE, [0, 1, 2, 3]);
    assert_eq!(s.get(f64::NAN), None);
}

#[test]
fn the_sample_needs_no_order_and_nan_is_ignored() {
    let shuffled = [
        6.0,
        3.0,
        f64::NAN,
        7.0,
        8.0,
        8.0,
        13.0,
        20.0,
        15.0,
        16.0,
        10.0,
        f64::NAN,
    ];
    let s = Threshold::quantile(shuffled, [0, 1, 2, 3]);
    assert_eq!(s, Threshold::quantile(SAMPLE, [0, 1, 2, 3]));
}

#[test]
fn the_sample_may_hold_zeros() {
    let s = Threshold::quantile([1.0, 2.0, 0.0, 0.0], [0, 1]);
    assert_eq!(s.cuts(), [0.5]);
    assert_eq!(s.extent(0), Some((0.0, 0.5)));
}

#[test]
fn cuts_returns_the_inner_thresholds() {
    let s = Threshold::quantile(SAMPLE, [0, 1, 2, 3]);
    assert_eq!(s.cuts(), [7.25, 9.0, 14.5]);
    let s = Threshold::quantile(ODD_SAMPLE, [0, 1, 2, 3]);
    assert_eq!(s.cuts(), [7.5, 9.0, 14.0]);
}

#[test]
fn the_number_of_values_determines_the_number_of_quantiles() {
    assert_eq!(
        Threshold::quantile(SAMPLE, [0; 4]).cuts(),
        [7.25, 9.0, 14.5]
    );
    assert_eq!(Threshold::quantile(SAMPLE, [0; 2]).cuts(), [9.0]);
    assert_eq!(
        Threshold::quantile(SAMPLE, [0; 5]).cuts(),
        [6.8, 8.0, 11.2, 15.2]
    );
    assert_eq!(
        Threshold::quantile(SAMPLE, [0; 6]).cuts(),
        [6.5, 8.0, 9.0, 13.0, 15.5]
    );
}

#[test]
fn values_are_arbitrary() {
    let s = Threshold::quantile(SAMPLE, ["a", "b", "c", "a"]);
    assert_eq!(s.get(7.1), Some(&"a"));
    assert_eq!(s.get(8.9), Some(&"b"));
    assert_eq!(s.get(13.0), Some(&"c"));
    assert_eq!(s.get(14.9), Some(&"a"));
}

#[test]
fn extent_maps_a_value_to_a_domain_extent() {
    let s = Threshold::quantile(SAMPLE, [0, 1, 2, 3]);
    assert_eq!(s.extent(0), Some((3.0, 7.25)));
    assert_eq!(s.extent(1), Some((7.25, 9.0)));
    assert_eq!(s.extent(2), Some((9.0, 14.5)));
    assert_eq!(s.extent(3), Some((14.5, 20.0)));
    let s = Threshold::quantile(SAMPLE, ["a", "b"]);
    assert_eq!(s.extent(0), Some((3.0, 9.0)));
    assert_eq!(s.extent(1), Some((9.0, 20.0)));
}

#[test]
fn extent_has_no_answer_past_the_values() {
    assert_eq!(Threshold::<i32>::quantile(SAMPLE, []).extent(0), None);
    assert_eq!(Threshold::quantile(SAMPLE, [0, 1]).extent(2), None);
}

#[test]
fn numbers_past_the_sample_take_the_outer_values() {
    let s = Threshold::quantile(SAMPLE, [0, 1, 2, 3]);
    assert_eq!(values_of(&s, [2.0, 3.0, 21.0]), [0, 0, 3]);
}
