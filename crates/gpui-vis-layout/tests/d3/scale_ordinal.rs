//! Ported from d3-scale v4.0.3 `test/ordinal-test.js`.
//!
//! Skipped: implicit domain extension, the copy, iterable and coercion tests.
//! The domain here is fixed when the scale is built. A key outside it maps to
//! the `unknown` value, or to nothing.

use gpui_vis_layout::{jiff::civil::date, scale::Ordinal};

#[test]
fn an_empty_scale_maps_nothing() {
    let s = Ordinal::<i32, &str>::new([], []);
    assert!(s.domain().is_empty());
    assert!(s.values().is_empty());
    assert_eq!(s.get(&0), None);
}

#[test]
fn maps_a_key_in_the_domain_to_the_corresponding_value() {
    let s = Ordinal::new([0, 1], ["foo", "bar"]);
    assert_eq!(s.get(&0), Some(&"foo"));
    assert_eq!(s.get(&1), Some(&"bar"));
    let s = Ordinal::new([0, 1], ["a", "b", "c"]);
    assert_eq!(s.get(&0), Some(&"a"));
    assert_eq!(s.get(&1), Some(&"b"));
    assert_eq!(s.get(&2), None);
    assert_eq!(s[&1], "b");
}

#[test]
fn the_domain_is_ordered_by_appearance_and_keeps_the_first_of_each_key() {
    let s = Ordinal::new(["foo", "bar", "baz", "bar", "foo"], [1, 2, 3]);
    assert_eq!(s.domain(), ["foo", "bar", "baz"]);
    assert_eq!(s["baz"], 3);
}

#[test]
fn keys_are_not_coerced_to_strings() {
    let s = Ordinal::new([0, 1], ["a", "b"]);
    assert_eq!(s.domain(), [0, 1]);
}

#[test]
fn accepts_dates() {
    let s = Ordinal::new(
        [
            date(1970, 3, 1),
            date(2001, 5, 13),
            date(1970, 3, 1),
            date(2001, 5, 13),
        ],
        [42, 43],
    );
    assert_eq!(s.domain(), [date(1970, 3, 1), date(2001, 5, 13)]);
    assert_eq!(s[&date(2001, 5, 13)], 43);
    assert_eq!(s.get(&date(1999, 12, 31)), None);
}

#[test]
fn recycles_values_when_exhausted() {
    let s = Ordinal::new(0..6, ["a", "b", "c"]);
    let values: Vec<&str> = (0..6).map(|key| s[&key]).collect();
    assert_eq!(values, ["a", "b", "c", "a", "b", "c"]);
    assert_eq!((s[&2], s[&1], s[&0]), ("c", "b", "a"));
}

#[test]
fn unknown_sets_the_value_for_keys_outside_the_domain() {
    let s = Ordinal::new(["foo", "bar"], ["red", "blue"]).unknown("gray");
    assert_eq!(s["foo"], "red");
    assert_eq!(s["bar"], "blue");
    assert_eq!(s["baz"], "gray");
    assert_eq!(s.get("quux"), Some(&"gray"));
    assert_eq!(s.domain(), ["foo", "bar"]);
}
