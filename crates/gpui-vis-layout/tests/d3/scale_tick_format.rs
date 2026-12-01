//! Ported from d3-scale v4.0.3 `test/tickFormat-test.js`.

use gpui_vis_layout::scale::tick_format;

#[track_caller]
fn check(domain: (f64, f64), count: f64, specifier: &str, value: f64, expected: &str) {
    let specifier = specifier.parse().expect("a valid specifier");
    let format = tick_format(domain.0, domain.1, count, specifier);
    assert_eq!(format.text(value), expected);
}

#[test]
fn returns_a_format_suitable_for_the_ticks() {
    check((0.0, 1.0), 10.0, ",f", 0.2, "0.2");
    check((0.0, 1.0), 20.0, ",f", 0.2, "0.20");
    check((-100.0, 100.0), 10.0, ",f", -20.0, "−20");
}

#[test]
fn sets_the_appropriate_fixed_precision_if_not_specified() {
    check((0.0, 1.0), 10.0, "+f", 0.2, "+0.2");
    check((0.0, 1.0), 20.0, "+f", 0.2, "+0.20");
    check((0.0, 1.0), 10.0, "+%", 0.2, "+20%");
    check((0.19, 0.21), 10.0, "+%", 0.2, "+20.0%");
}

#[test]
fn sets_the_appropriate_round_precision_if_not_specified() {
    check((0.0, 9.0), 10.0, "", 2.10, "2");
    check((0.0, 9.0), 100.0, "", 2.01, "2");
    check((0.0, 9.0), 100.0, "", 2.11, "2.1");
    check((0.0, 9.0), 10.0, "e", 2.10, "2e+0");
    check((0.0, 9.0), 100.0, "e", 2.01, "2.0e+0");
    check((0.0, 9.0), 100.0, "e", 2.11, "2.1e+0");
    check((0.0, 9.0), 10.0, "g", 2.10, "2");
    check((0.0, 9.0), 100.0, "g", 2.01, "2.0");
    check((0.0, 9.0), 100.0, "g", 2.11, "2.1");
    check((0.0, 9.0), 10.0, "r", 2.10e6, "2000000");
    check((0.0, 9.0), 100.0, "r", 2.01e6, "2000000");
    check((0.0, 9.0), 100.0, "r", 2.11e6, "2100000");
    check((0.0, 0.9), 10.0, "p", 0.210, "20%");
    check((0.19, 0.21), 10.0, "p", 0.201, "20.1%");
}

#[test]
fn sets_the_appropriate_prefix_precision_if_not_specified() {
    check((0.0, 1e6), 10.0, "$s", 0.51e6, "$0.5M");
    check((0.0, 1e6), 100.0, "$s", 0.501e6, "$0.50M");
}

#[test]
fn uses_the_default_precision_when_the_domain_is_invalid() {
    let format = tick_format(0.0, f64::NAN, 10.0, ",f".parse().unwrap());
    assert_eq!(format.to_string(), " >-,f");
    assert_eq!(format.text(0.12), "0.120000");
}
