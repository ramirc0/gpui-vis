//! Ported from d3-array v3.2.5 `test/bisector-test.js`: the `center` tests, which `nearest` covers.
//!
//! Skipped: `left` and `right`, which are `slice::partition_point` in Rust, and
//! the comparator and string forms. An empty slice gives `None` where d3 returns 0.

use gpui_vis_layout::search::nearest;

#[test]
fn returns_the_closest_index() {
    let data = [0.0, 1.0, 2.0, 3.0, 4.0];
    let closest = |target| nearest(&data, |value| *value, target);
    assert_eq!(closest(2.0), Some(2));
    assert_eq!(closest(2.2), Some(2));
    assert_eq!(closest(2.6), Some(3));
    assert_eq!(closest(3.0), Some(3));
    assert_eq!(closest(4.0), Some(4));
    assert_eq!(closest(4.5), Some(4));
}

#[test]
fn an_empty_slice_has_no_closest_index() {
    let unreachable = |_: &f64| -> f64 { panic!("no element to read") };
    assert_eq!(nearest(&[], unreachable, 1.0), None);
}
