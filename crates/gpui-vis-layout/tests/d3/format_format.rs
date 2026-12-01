//! Ported from d3-format v3.1.3 `test/format-test.js`, `test/format-trim-test.js`,
//! `test/formatSpecifier-test.js` and `test/formatPrefix-test.js`.
//!
//! Skipped: locales, the `FormatSpecifier` constructor's type coercion, and
//! negative widths and precisions, which `usize` rules out. An unknown type
//! is an error here. d3 keeps it and formats as if no type was given.

use gpui_vis_layout::format::{Align, Format, Notation, Sign, Specifier, Symbol};

#[track_caller]
fn check(specifier: &str, cases: &[(f64, &str)]) {
    let format: Format = specifier.parse().expect("a valid specifier");
    for &(value, expected) in cases {
        assert_eq!(format.text(value), expected, "{specifier:?} of {value:e}");
    }
}

#[track_caller]
fn check_prefixed(specifier: &str, reference: f64, cases: &[(f64, &str)]) {
    let format = Format::prefixed(specifier.parse().expect("a valid specifier"), reference);
    for &(value, expected) in cases {
        assert_eq!(format.text(value), expected, "{specifier:?} of {value:e}");
    }
}

#[test]
fn display_returns_the_normalized_specifier() {
    let format: Format = "d".parse().unwrap();
    assert_eq!(format.to_string(), " >-d");
}

#[test]
fn parsing_fails_for_invalid_formats() {
    for invalid in ["foo", ".-2s", ".f", "q"] {
        let error = invalid.parse::<Format>().unwrap_err();
        assert_eq!(error.to_string(), format!("invalid format: {invalid}"));
        assert!(invalid.parse::<Specifier>().is_err());
    }
}

#[test]
fn unreasonable_precision_values_are_clamped_to_reasonable_values() {
    check(".30f", &[(0.0, "0.00000000000000000000")]);
    check(".0g", &[(1.0, "1")]);
}

#[test]
fn prefix_notation_handles_very_small_and_very_large_values() {
    let small = format!("0.{}5y", "0".repeat(299));
    let large = format!("179769{}Y", "0".repeat(279));
    check("s", &[(5e-324, &small), (f64::MAX, &large)]);
}

#[test]
fn n_is_equivalent_to_grouped_general() {
    check("n", &[(123456.78, "123,457")]);
    check(",g", &[(123456.78, "123,457")]);
}

#[test]
fn a_zero_before_the_width_pads_after_the_sign() {
    check("012", &[(123.456, "00000123.456")]);
    check("0=12", &[(123.456, "00000123.456")]);
}

#[test]
fn trimmed_rounded_drops_insignificant_zeros() {
    check(
        "~r",
        &[
            (1.0, "1"),
            (0.1, "0.1"),
            (0.01, "0.01"),
            (10.0001, "10.0001"),
            (123.45, "123.45"),
            (123.456, "123.456"),
            (123.4567, "123.457"),
            (0.000009, "0.000009"),
            (0.0000009, "0.0000009"),
            (0.00000009, "0.00000009"),
            (0.111119, "0.111119"),
            (0.1111119, "0.111112"),
            (0.11111119, "0.111111"),
        ],
    );
}

#[test]
fn trimmed_exponent_drops_insignificant_zeros() {
    check(
        "~e",
        &[
            (0.0, "0e+0"),
            (42.0, "4.2e+1"),
            (42000000.0, "4.2e+7"),
            (0.042, "4.2e-2"),
            (-4.0, "−4e+0"),
            (-42.0, "−4.2e+1"),
            (42000000000.0, "4.2e+10"),
            (0.00000000042, "4.2e-10"),
        ],
    );
    check(
        ".4~e",
        &[
            (0.00000000012345, "1.2345e-10"),
            (0.00000000012340, "1.234e-10"),
            (0.00000000012300, "1.23e-10"),
            (-0.00000000012345, "−1.2345e-10"),
            (-0.00000000012340, "−1.234e-10"),
            (-0.00000000012300, "−1.23e-10"),
            (12345000000.0, "1.2345e+10"),
            (12340000000.0, "1.234e+10"),
            (12300000000.0, "1.23e+10"),
            (-12345000000.0, "−1.2345e+10"),
            (-12340000000.0, "−1.234e+10"),
            (-12300000000.0, "−1.23e+10"),
        ],
    );
}

#[test]
fn trimmed_prefix_drops_insignificant_zeros() {
    check(
        "~s",
        &[
            (0.0, "0"),
            (1.0, "1"),
            (10.0, "10"),
            (100.0, "100"),
            (999.5, "999.5"),
            (999500.0, "999.5k"),
            (1000.0, "1k"),
            (1400.0, "1.4k"),
            (1500.0, "1.5k"),
            (1500.5, "1.5005k"),
            (1e-15, "1f"),
            (1e-12, "1p"),
            (1e-9, "1n"),
            (1e-6, "1µ"),
            (1e-3, "1m"),
            (1e0, "1"),
            (1e3, "1k"),
            (1e6, "1M"),
            (1e9, "1G"),
            (1e12, "1T"),
            (1e15, "1P"),
        ],
    );
}

#[test]
fn trimmed_percent_drops_insignificant_zeros() {
    check(
        "~%",
        &[
            (0.0, "0%"),
            (0.1, "10%"),
            (0.01, "1%"),
            (0.001, "0.1%"),
            (0.0001, "0.01%"),
        ],
    );
}

#[test]
fn trimming_respects_commas() {
    check(",~g", &[(10000.0, "10,000"), (10000.1, "10,000.1")]);
}

#[test]
fn the_empty_specifier_has_the_expected_defaults() {
    let specifier: Specifier = "".parse().unwrap();
    assert_eq!(specifier.fill, ' ');
    assert_eq!(specifier.align, Align::Right);
    assert_eq!(specifier.sign, Sign::Minus);
    assert_eq!(specifier.symbol, None);
    assert!(!specifier.zero);
    assert_eq!(specifier.width, None);
    assert!(!specifier.comma);
    assert_eq!(specifier.precision, None);
    assert!(!specifier.trim);
    assert_eq!(specifier.notation, Notation::Shortest);
    assert_eq!(specifier, Specifier::default());
}

#[test]
fn display_reflects_current_field_values() {
    let mut s: Specifier = "".parse().unwrap();
    s.fill = '_';
    assert_eq!(s.to_string(), "_>-");
    s.align = Align::Center;
    assert_eq!(s.to_string(), "_^-");
    s.sign = Sign::Plus;
    assert_eq!(s.to_string(), "_^+");
    s.symbol = Some(Symbol::Currency);
    assert_eq!(s.to_string(), "_^+$");
    s.zero = true;
    assert_eq!(s.to_string(), "_^+$0");
    s.width = Some(12);
    assert_eq!(s.to_string(), "_^+$012");
    s.comma = true;
    assert_eq!(s.to_string(), "_^+$012,");
    s.precision = Some(2);
    assert_eq!(s.to_string(), "_^+$012,.2");
    s.notation = Notation::Fixed;
    assert_eq!(s.to_string(), "_^+$012,.2f");
    s.trim = true;
    assert_eq!(s.to_string(), "_^+$012,.2~f");
    assert_eq!(Format::new(s).text(42.0), "+$0,000,000,042");
}

#[test]
fn display_clamps_width_to_one() {
    let specifier = Specifier {
        width: Some(0),
        ..Specifier::default()
    };
    assert_eq!(specifier.to_string(), " >-1");
}

#[test]
fn a_specifier_survives_display_and_parsing() {
    for text in ["_^+$012,.2~f", " >-,f", "0=(#20x", " >-.3~s", "x<+8%"] {
        let specifier: Specifier = text.parse().unwrap();
        assert_eq!(specifier.to_string(), text);
    }
}

#[test]
fn prefixed_formats_with_the_si_prefix_appropriate_to_the_specified_value() {
    check_prefixed(",.0s", 1e-6, &[(0.00042, "420µ"), (0.0042, "4,200µ")]);
    check_prefixed(",.3s", 1e-3, &[(0.00042, "0.420m")]);
}

#[test]
fn prefixed_uses_yocto_for_very_small_reference_values() {
    check_prefixed(",.0s", 1e-27, &[(1e-24, "1y")]);
}

#[test]
fn prefixed_uses_yotta_for_very_large_reference_values() {
    check_prefixed(",.0s", 1e27, &[(1e24, "1Y")]);
}

#[test]
fn prefixed_formats_with_the_specified_si_prefix() {
    let cases = [(-42e6, "     −$42.0M"), (4.2e6, "       $4.2M")];
    check_prefixed(" $12,.1s", 1e6, &cases);
}

#[test]
fn prefixed_matches_prefix_notation_when_the_units_are_the_same() {
    check_prefixed(" $12,.1s", 1e6, &[(4.2e6, "       $4.2M")]);
    check(" $12,.2s", &[(4.2e6, "       $4.2M")]);
}

#[test]
fn prefixed_formats_with_the_si_prefix_inside_parentheses() {
    check_prefixed("($~s", 1e3, &[(1e3, "$1k"), (-1e3, "($1k)")]);
}
