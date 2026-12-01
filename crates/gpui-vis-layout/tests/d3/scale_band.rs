//! Ported from d3-scale v4.0.3 `test/band-test.js` and `test/point-test.js`.
//!
//! Skipped: the copy, iterable and coercion tests, and NaN paddings. A scale
//! here is built once, so each upstream mutation is a new scale. An unknown
//! key has the position NaN where d3 returns `undefined`.

use gpui_vis_layout::scale::Band;

fn starts<const N: usize>(scale: &Band<&'static str>, keys: [&'static str; N]) -> [f64; N] {
    keys.map(|key| scale.at(key))
}

#[test]
fn has_the_expected_defaults() {
    let s = Band::<&str>::new([], (0.0, 1.0));
    assert!(s.domain().is_empty());
    assert_eq!(s.range(), (0.0, 1.0));
    assert_eq!(s.bandwidth(), 1.0);
    assert_eq!(s.step(), 1.0);
}

#[test]
fn computes_discrete_bands_in_a_continuous_range() {
    assert!(Band::<&str>::new([], (0.0, 960.0)).at("foo").is_nan());
    let s = Band::new(["foo", "bar"], (0.0, 960.0));
    assert_eq!(s.at("foo"), 0.0);
    assert_eq!(s.at("bar"), 480.0);
    let s = Band::new(["a", "b", "c"], (0.0, 120.0));
    assert_eq!(starts(&s, ["a", "b", "c"]), [0.0, 40.0, 80.0]);
    assert_eq!(s.bandwidth(), 40.0);
    let s = s.padding(0.2);
    assert_eq!(starts(&s, ["a", "b", "c"]), [7.5, 45.0, 82.5]);
    assert_eq!(s.bandwidth(), 30.0);
}

#[test]
fn a_key_outside_the_domain_has_no_position() {
    let s = Band::new(["a", "b", "c"], (0.0, 1.0));
    assert!(s.at("d").is_nan());
    assert!(s.at("e").is_nan());
    assert_eq!(s.domain(), ["a", "b", "c"]);
}

#[test]
fn step_is_the_distance_between_the_starts_of_adjacent_bands() {
    let range = (0.0, 960.0);
    assert_eq!(Band::new(["foo"], range).step(), 960.0);
    assert_eq!(Band::new(["foo", "bar"], range).step(), 480.0);
    assert_eq!(Band::new(["foo", "bar", "baz"], range).step(), 320.0);
    assert_eq!(Band::new(["foo"], range).padding(0.5).step(), 640.0);
    assert_eq!(Band::new(["foo", "bar"], range).padding(0.5).step(), 384.0);
}

#[test]
fn bandwidth_is_the_width_of_the_band() {
    let range = (0.0, 960.0);
    assert_eq!(Band::<&str>::new([], range).bandwidth(), 960.0);
    assert_eq!(Band::new(["foo"], range).bandwidth(), 960.0);
    assert_eq!(Band::new(["foo", "bar"], range).bandwidth(), 480.0);
    assert_eq!(Band::new(["foo", "bar", "baz"], range).bandwidth(), 320.0);
    assert_eq!(Band::<&str>::new([], range).padding(0.5).bandwidth(), 480.0);
    assert_eq!(Band::new(["foo"], range).padding(0.5).bandwidth(), 320.0);
    assert_eq!(
        Band::new(["foo", "bar"], range).padding(0.5).bandwidth(),
        192.0
    );
}

#[test]
fn an_empty_domain_has_reasonable_band_and_step_values() {
    let s = Band::<&str>::new([], (0.0, 960.0));
    assert_eq!((s.step(), s.bandwidth()), (960.0, 960.0));
    let s = s.padding(0.5);
    assert_eq!((s.step(), s.bandwidth()), (960.0, 480.0));
    let s = s.padding(1.0);
    assert_eq!((s.step(), s.bandwidth()), (960.0, 0.0));
}

#[test]
fn a_single_key_has_a_reasonable_band_even_with_padding() {
    let s = Band::new(["foo"], (0.0, 960.0));
    assert_eq!((s.at("foo"), s.step(), s.bandwidth()), (0.0, 960.0, 960.0));
    let s = s.padding(0.5);
    assert_eq!(
        (s.at("foo"), s.step(), s.bandwidth()),
        (320.0, 640.0, 320.0)
    );
    let s = s.padding(1.0);
    assert_eq!((s.at("foo"), s.step(), s.bandwidth()), (480.0, 480.0, 0.0));
}

#[test]
fn rounded_bands_follow_the_domain() {
    let s = Band::new(["a", "b", "c"], (0.0, 100.0)).rounded();
    assert_eq!(starts(&s, ["a", "b", "c"]), [1.0, 34.0, 67.0]);
    assert_eq!(s.bandwidth(), 33.0);
    let s = Band::new(["a", "b", "c", "d"], (0.0, 100.0)).rounded();
    assert_eq!(starts(&s, ["a", "b", "c", "d"]), [0.0, 25.0, 50.0, 75.0]);
    assert_eq!(s.bandwidth(), 25.0);
}

#[test]
fn the_domain_keeps_the_first_of_each_key() {
    let s = Band::new(["a", "b", "a", "c", "b"], (0.0, 120.0));
    assert_eq!(s.domain(), ["a", "b", "c"]);
    assert_eq!(s.at("c"), 80.0);
}

#[test]
fn the_range_can_be_descending() {
    let s = Band::new(["a", "b", "c"], (120.0, 0.0));
    assert_eq!(starts(&s, ["a", "b", "c"]), [80.0, 40.0, 0.0]);
    assert_eq!(s.bandwidth(), 40.0);
    let s = s.padding(0.2);
    assert_eq!(starts(&s, ["a", "b", "c"]), [82.5, 45.0, 7.5]);
    assert_eq!(s.bandwidth(), 30.0);
}

#[test]
fn padding_inner_sets_the_inner_padding() {
    let s = Band::new(["a", "b", "c"], (120.0, 0.0))
        .padding_inner(0.1)
        .rounded();
    assert_eq!(starts(&s, ["a", "b", "c"]), [83.0, 42.0, 1.0]);
    assert_eq!(s.bandwidth(), 37.0);
    let s = s.padding_inner(0.2);
    assert_eq!(starts(&s, ["a", "b", "c"]), [85.0, 43.0, 1.0]);
    assert_eq!(s.bandwidth(), 34.0);
}

#[test]
fn padding_inner_is_at_most_one() {
    let wide = Band::new(["a", "b"], (0.0, 100.0)).padding_inner(2.0);
    let full = Band::new(["a", "b"], (0.0, 100.0)).padding_inner(1.0);
    assert_eq!(wide, full);
}

#[test]
fn padding_outer_sets_the_outer_padding() {
    let s = Band::new(["a", "b", "c"], (120.0, 0.0))
        .padding_inner(0.2)
        .padding_outer(0.1);
    assert_eq!(starts(&s, ["a", "b", "c"]), [84.0, 44.0, 4.0]);
    assert_eq!(s.bandwidth(), 32.0);
    let s = s.padding_outer(1.0);
    assert_eq!(starts(&s, ["a", "b", "c"]), [75.0, 50.0, 25.0]);
    assert_eq!(s.bandwidth(), 20.0);
}

#[test]
fn rounded_computes_whole_bands() {
    let s = Band::new(["a", "b", "c"], (0.0, 100.0)).rounded();
    assert_eq!(starts(&s, ["a", "b", "c"]), [1.0, 34.0, 67.0]);
    assert_eq!(s.bandwidth(), 33.0);
    let s = s.padding(0.2);
    assert_eq!(starts(&s, ["a", "b", "c"]), [7.0, 38.0, 69.0]);
    assert_eq!(s.bandwidth(), 25.0);
}

#[test]
fn points_has_the_expected_defaults() {
    let s = Band::<&str>::points([], (0.0, 1.0));
    assert!(s.domain().is_empty());
    assert_eq!(s.range(), (0.0, 1.0));
    assert_eq!(s.bandwidth(), 0.0);
    assert_eq!(s.step(), 1.0);
}

#[test]
fn points_is_a_band_scale_with_an_inner_padding_of_one() {
    let p = Band::points(["foo", "bar"], (0.0, 960.0));
    let b = Band::new(["foo", "bar"], (0.0, 960.0)).padding_inner(1.0);
    assert_eq!(starts(&p, ["foo", "bar"]), starts(&b, ["foo", "bar"]));
    assert_eq!(starts(&p, ["foo", "bar"]), [0.0, 960.0]);
    assert_eq!(p.bandwidth(), b.bandwidth());
    assert_eq!(p.step(), b.step());
}

#[test]
fn padding_on_points_sets_the_outer_padding() {
    let p = Band::points(["foo", "bar"], (0.0, 960.0)).padding(0.5);
    let b = Band::new(["foo", "bar"], (0.0, 960.0))
        .padding_inner(1.0)
        .padding_outer(0.5);
    assert_eq!(starts(&p, ["foo", "bar"]), starts(&b, ["foo", "bar"]));
    assert_eq!(p.bandwidth(), b.bandwidth());
    assert_eq!(p.step(), b.step());
}
