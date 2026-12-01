//! Ported from d3-scale v4.0.3 `test/threshold-test.js`.
//!
//! Skipped: string thresholds, iterables, and extents looked up by range value.
//! `extent` takes the index of the value. The open ends of the outer extents
//! are infinite where d3 returns `undefined`. NaN maps to `None`.

use gpui_vis_layout::scale::Threshold;

#[test]
fn one_cut_at_a_half_splits_the_unit_interval() {
    let x = Threshold::new([0.5], [0, 1]);
    assert_eq!(x.cuts(), [0.5]);
    assert_eq!(x.get(0.50), Some(&1));
    assert_eq!(x.get(0.49), Some(&0));
}

#[test]
fn maps_a_number_to_a_discrete_value() {
    let x = Threshold::new([1.0 / 3.0, 2.0 / 3.0], ["a", "b", "c"]);
    assert_eq!(x.get(0.0), Some(&"a"));
    assert_eq!(x.get(0.2), Some(&"a"));
    assert_eq!(x.get(0.4), Some(&"b"));
    assert_eq!(x.get(0.6), Some(&"b"));
    assert_eq!(x.get(0.8), Some(&"c"));
    assert_eq!(x.get(1.0), Some(&"c"));
}

#[test]
fn nan_maps_to_nothing() {
    let x = Threshold::new([1.0 / 3.0, 2.0 / 3.0], ["a", "b", "c"]);
    assert_eq!(x.get(f64::NAN), None);
}

#[test]
fn extent_returns_the_domain_extent_of_a_value() {
    let x = Threshold::new([1.0 / 3.0, 2.0 / 3.0], ["a", "b", "c"]);
    assert_eq!(x.extent(0), Some((f64::NEG_INFINITY, 1.0 / 3.0)));
    assert_eq!(x.extent(1), Some((1.0 / 3.0, 2.0 / 3.0)));
    assert_eq!(x.extent(2), Some((2.0 / 3.0, f64::INFINITY)));
    assert_eq!(x.extent(3), None);
}
