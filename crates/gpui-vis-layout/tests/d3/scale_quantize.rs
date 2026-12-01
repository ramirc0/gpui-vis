//! Ported from d3-scale v4.0.3 `test/quantize-test.js`.
//!
//! Skipped: `unknown`, coercion, iterables, and extents looked up by range
//! value. `extent` takes the index of the value. The domain is the extent of
//! the numbers given, so a third number can widen it. NaN maps to `None`.

use gpui_vis_layout::scale::Threshold;

use crate::support::assert_close;

#[test]
fn two_values_split_the_unit_interval() {
    let s = Threshold::quantize([0.0, 1.0], [0, 1]);
    assert_eq!(s.cuts(), [0.5]);
    assert_eq!(s.get(0.25), Some(&0));
    assert_eq!(s.get(0.75), Some(&1));
}

#[test]
fn maps_a_number_to_a_discrete_value() {
    let s = Threshold::quantize([0.0, 1.0], [0, 1, 2]);
    assert_eq!(s.cuts(), [1.0 / 3.0, 2.0 / 3.0]);
    assert_eq!(s.get(0.0), Some(&0));
    assert_eq!(s.get(0.2), Some(&0));
    assert_eq!(s.get(0.4), Some(&1));
    assert_eq!(s.get(0.6), Some(&1));
    assert_eq!(s.get(0.8), Some(&2));
    assert_eq!(s.get(1.0), Some(&2));
}

#[test]
fn clamps_input_to_the_domain() {
    let s = Threshold::quantize([0.0, 1.0], ["a", "b", "c"]);
    assert_eq!(s.get(-0.5), Some(&"a"));
    assert_eq!(s.get(1.5), Some(&"c"));
}

#[test]
fn nan_maps_to_nothing() {
    let s = Threshold::quantize([0.0, 1.0], [0, 1, 2]);
    assert_eq!(s.get(f64::NAN), None);
}

#[test]
fn the_domain_sets_the_cuts() {
    let s = Threshold::quantize([-1.2, 2.4], [0, 1]);
    assert_eq!(s.get(-1.2), Some(&0));
    assert_eq!(s.get(0.5), Some(&0));
    assert_eq!(s.get(0.7), Some(&1));
    assert_eq!(s.get(2.4), Some(&1));
}

#[test]
fn the_number_of_values_determines_the_degree_of_quantization() {
    let steps = |count: usize, step: f64| (0..count).map(move |index| index as f64 * step);
    let third = |count, step| {
        *Threshold::quantize([0.0, 1.0], steps(count, step))
            .get(1.0 / 3.0)
            .expect("a number has a value")
    };
    assert_close(third(1001, 0.001), 0.333);
    assert_close(third(101, 0.010), 0.330);
    assert_close(third(11, 0.100), 0.300);
    assert_close(third(6, 0.200), 0.400);
    assert_close(third(5, 0.250), 0.250);
    assert_close(third(3, 0.500), 0.500);
    assert_close(third(1, 1.0), 0.0);
}

#[test]
fn extent_maps_a_value_to_a_domain_extent() {
    let s = Threshold::quantize([0.0, 1.0], [0, 1, 2, 3]);
    assert_eq!(s.extent(0), Some((0.00, 0.25)));
    assert_eq!(s.extent(1), Some((0.25, 0.50)));
    assert_eq!(s.extent(2), Some((0.50, 0.75)));
    assert_eq!(s.extent(3), Some((0.75, 1.00)));
    let s = Threshold::quantize([0.0, 1.0], ["a", "b"]);
    assert_eq!(s.extent(0), Some((0.0, 0.5)));
    assert_eq!(s.extent(1), Some((0.5, 1.0)));
}

#[test]
fn extent_has_no_answer_past_the_values() {
    let s = Threshold::quantize([0.0, 1.0], [0, 1]);
    assert_eq!(s.extent(2), None);
}

#[test]
fn extent_is_exactly_consistent_with_get() {
    let s = Threshold::quantize([4.2, 6.2], 0..10);
    for y in 0..10 {
        let (low, high) = s.extent(y as usize).expect("each value has an extent");
        assert_eq!(s.get(low), Some(&y));
        assert_eq!(s.get(high), Some(&if y < 9 { y + 1 } else { y }));
    }
}
