//! Ported from d3-format v3.1.3 `test/format-type-{%,b,d,e,f,g,n,none,o,p,r,s,x}-test.js`.
//!
//! Skipped: `format-type-c-test.js`, because the `c` type formats a string.

use gpui_vis_layout::format::Format;

#[track_caller]
fn check(specifier: &str, cases: &[(f64, &str)]) {
    let format: Format = specifier.parse().expect("a valid specifier");
    for &(value, expected) in cases {
        assert_eq!(format.text(value), expected, "{specifier:?} of {value:e}");
    }
}

#[test]
fn percent_can_output_a_whole_percentage() {
    check(
        ".0%",
        &[
            (0.0, "0%"),
            (0.042, "4%"),
            (0.42, "42%"),
            (4.2, "420%"),
            (-0.042, "−4%"),
            (-0.42, "−42%"),
            (-4.2, "−420%"),
        ],
    );
}

#[test]
fn percent_can_output_a_percentage_with_precision() {
    check(".1%", &[(0.234, "23.4%")]);
    check(".2%", &[(0.234, "23.40%")]);
}

#[test]
fn percent_fill_respects_suffix() {
    check("020.0%", &[(42.0, "0000000000000004200%")]);
    check("20.0%", &[(42.0, "               4200%")]);
}

#[test]
fn percent_align_center_puts_suffix_adjacent_to_number() {
    check("^21.0%", &[(0.42, "         42%         ")]);
    check(
        "^21,.0%",
        &[
            (422.0, "       42,200%       "),
            (-422.0, "      −42,200%       "),
        ],
    );
}

#[test]
fn binary() {
    check("b", &[(10.0, "1010")]);
    check("#b", &[(10.0, "0b1010")]);
}

#[test]
fn octal() {
    check("o", &[(10.0, "12")]);
    check("#o", &[(10.0, "0o12")]);
}

#[test]
fn decimal_can_zero_fill() {
    check(
        "08d",
        &[
            (0.0, "00000000"),
            (42.0, "00000042"),
            (42000000.0, "42000000"),
            (420000000.0, "420000000"),
            (-4.0, "−0000004"),
            (-42.0, "−0000042"),
            (-4200000.0, "−4200000"),
            (-42000000.0, "−42000000"),
        ],
    );
}

#[test]
fn decimal_can_space_fill() {
    check(
        "8d",
        &[
            (0.0, "       0"),
            (42.0, "      42"),
            (42000000.0, "42000000"),
            (420000000.0, "420000000"),
            (-4.0, "      −4"),
            (-42.0, "     −42"),
            (-4200000.0, "−4200000"),
            (-42000000.0, "−42000000"),
        ],
    );
}

#[test]
fn decimal_can_underscore_fill() {
    check(
        "_>8d",
        &[
            (0.0, "_______0"),
            (42.0, "______42"),
            (42000000.0, "42000000"),
            (420000000.0, "420000000"),
            (-4.0, "______−4"),
            (-42.0, "_____−42"),
            (-4200000.0, "−4200000"),
            (-42000000.0, "−42000000"),
        ],
    );
}

#[test]
fn decimal_can_zero_fill_with_sign_and_group() {
    check(
        "+08,d",
        &[
            (0.0, "+0,000,000"),
            (42.0, "+0,000,042"),
            (42000000.0, "+42,000,000"),
            (420000000.0, "+420,000,000"),
            (-4.0, "−0,000,004"),
            (-42.0, "−0,000,042"),
            (-4200000.0, "−4,200,000"),
            (-42000000.0, "−42,000,000"),
        ],
    );
}

#[test]
fn decimal_always_uses_zero_precision() {
    check(".2d", &[(0.0, "0"), (42.0, "42"), (-4.2, "−4")]);
}

#[test]
fn decimal_rounds_non_integers() {
    check("d", &[(4.2, "4")]);
}

#[test]
fn decimal_can_group_thousands() {
    check(
        ",d",
        &[
            (0.0, "0"),
            (42.0, "42"),
            (42000000.0, "42,000,000"),
            (420000000.0, "420,000,000"),
            (-4.0, "−4"),
            (-42.0, "−42"),
            (-4200000.0, "−4,200,000"),
            (-42000000.0, "−42,000,000"),
            (1e21, "1,000,000,000,000,000,000,000"),
            (1.3e27, "1,300,000,000,000,000,000,000,000,000"),
            (
                1.3e107,
                "130,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000,000",
            ),
        ],
    );
}

#[test]
fn decimal_can_group_thousands_and_zero_fill() {
    check("01,d", &[(0.0, "0")]);
    check("02,d", &[(0.0, "00")]);
    check("03,d", &[(0.0, "000")]);
    check("04,d", &[(0.0, "0,000")]);
    check("05,d", &[(0.0, "0,000")]);
    check("06,d", &[(0.0, "00,000")]);
    check("08,d", &[(0.0, "0,000,000")]);
    check("013,d", &[(0.0, "0,000,000,000")]);
    check("021,d", &[(0.0, "0,000,000,000,000,000")]);
    check("013,d", &[(-42000000.0, "−0,042,000,000")]);
    check("012,d", &[(1e21, "1,000,000,000,000,000,000,000")]);
    check("013,d", &[(1e21, "1,000,000,000,000,000,000,000")]);
    check("014,d", &[(1e21, "1,000,000,000,000,000,000,000")]);
    check("015,d", &[(1e21, "1,000,000,000,000,000,000,000")]);
}

#[test]
fn decimal_can_group_thousands_and_zero_fill_with_overflow() {
    check("01,d", &[(1.0, "1")]);
    check("02,d", &[(12.0, "12")]);
    check("03,d", &[(123.0, "123")]);
    check("05,d", &[(12345.0, "12,345")]);
    check("08,d", &[(12345678.0, "12,345,678")]);
    check("013,d", &[(1234567890123.0, "1,234,567,890,123")]);
}

#[test]
fn decimal_can_group_thousands_and_space_fill() {
    check("1,d", &[(0.0, "0")]);
    check("2,d", &[(0.0, " 0")]);
    check("3,d", &[(0.0, "  0")]);
    check("5,d", &[(0.0, "    0")]);
    check("8,d", &[(0.0, "       0")]);
    check("13,d", &[(0.0, "            0")]);
    check("21,d", &[(0.0, "                    0")]);
}

#[test]
fn decimal_can_group_thousands_and_space_fill_with_overflow() {
    check("1,d", &[(1.0, "1")]);
    check("2,d", &[(12.0, "12")]);
    check("3,d", &[(123.0, "123")]);
    check("5,d", &[(12345.0, "12,345")]);
    check("8,d", &[(12345678.0, "12,345,678")]);
    check("13,d", &[(1234567890123.0, "1,234,567,890,123")]);
}

#[test]
fn decimal_align_left() {
    check("<1,d", &[(0.0, "0")]);
    check("<2,d", &[(0.0, "0 ")]);
    check("<3,d", &[(0.0, "0  ")]);
    check("<5,d", &[(0.0, "0    ")]);
    check("<8,d", &[(0.0, "0       ")]);
    check("<13,d", &[(0.0, "0            ")]);
    check("<21,d", &[(0.0, "0                    ")]);
}

#[test]
fn decimal_align_right() {
    check(">1,d", &[(0.0, "0")]);
    check(">2,d", &[(0.0, " 0")]);
    check(">3,d", &[(0.0, "  0")]);
    check(">5,d", &[(0.0, "    0")]);
    check(">8,d", &[(0.0, "       0")]);
    check(">13,d", &[(0.0, "            0")]);
    check(
        ">21,d",
        &[
            (0.0, "                    0"),
            (1000.0, "                1,000"),
            (1e21, "1,000,000,000,000,000,000,000"),
        ],
    );
}

#[test]
fn decimal_align_center() {
    check("^1,d", &[(0.0, "0")]);
    check("^2,d", &[(0.0, "0 ")]);
    check("^3,d", &[(0.0, " 0 ")]);
    check("^5,d", &[(0.0, "  0  ")]);
    check("^8,d", &[(0.0, "   0    ")]);
    check("^13,d", &[(0.0, "      0      ")]);
    check(
        "^21,d",
        &[
            (0.0, "          0          "),
            (1000.0, "        1,000        "),
            (1e21, "1,000,000,000,000,000,000,000"),
        ],
    );
}

#[test]
fn decimal_pad_after_sign() {
    check("=+1,d", &[(0.0, "+0")]);
    check("=+2,d", &[(0.0, "+0")]);
    check("=+3,d", &[(0.0, "+ 0")]);
    check("=+5,d", &[(0.0, "+   0")]);
    check("=+8,d", &[(0.0, "+      0")]);
    check("=+13,d", &[(0.0, "+           0")]);
    check(
        "=+21,d",
        &[
            (0.0, "+                   0"),
            (1e21, "+1,000,000,000,000,000,000,000"),
        ],
    );
}

#[test]
fn decimal_pad_after_sign_with_currency() {
    check("=+$1,d", &[(0.0, "+$0")]);
    check("=+$2,d", &[(0.0, "+$0")]);
    check("=+$3,d", &[(0.0, "+$0")]);
    check("=+$5,d", &[(0.0, "+$  0")]);
    check("=+$8,d", &[(0.0, "+$     0")]);
    check("=+$13,d", &[(0.0, "+$          0")]);
    check(
        "=+$21,d",
        &[
            (0.0, "+$                  0"),
            (1e21, "+$1,000,000,000,000,000,000,000"),
        ],
    );
}

#[test]
fn decimal_a_space_can_denote_positive_numbers() {
    check(" 1,d", &[(-1.0, "−1"), (0.0, " 0")]);
    check(" 2,d", &[(0.0, " 0")]);
    check(" 3,d", &[(0.0, "  0")]);
    check(" 5,d", &[(0.0, "    0")]);
    check(" 8,d", &[(0.0, "       0")]);
    check(" 13,d", &[(0.0, "            0")]);
    check(
        " 21,d",
        &[
            (0.0, "                    0"),
            (1e21, " 1,000,000,000,000,000,000,000"),
        ],
    );
}

#[test]
fn decimal_explicitly_only_use_a_sign_for_negative_numbers() {
    check("-1,d", &[(-1.0, "−1"), (0.0, "0")]);
    check("-2,d", &[(0.0, " 0")]);
    check("-3,d", &[(0.0, "  0")]);
    check("-5,d", &[(0.0, "    0")]);
    check("-8,d", &[(0.0, "       0")]);
    check("-13,d", &[(0.0, "            0")]);
    check("-21,d", &[(0.0, "                    0")]);
}

#[test]
fn decimal_can_format_negative_zero_as_zero() {
    check("1d", &[(-0.0, "0"), (-1e-12, "0")]);
}

#[test]
fn exponent_can_output_exponent_notation() {
    check(
        "e",
        &[
            (0.0, "0.000000e+0"),
            (42.0, "4.200000e+1"),
            (42000000.0, "4.200000e+7"),
            (420000000.0, "4.200000e+8"),
            (-4.0, "−4.000000e+0"),
            (-42.0, "−4.200000e+1"),
            (-4200000.0, "−4.200000e+6"),
            (-42000000.0, "−4.200000e+7"),
        ],
    );
    check(".0e", &[(42.0, "4e+1")]);
    check(".3e", &[(42.0, "4.200e+1")]);
}

#[test]
fn exponent_can_format_negative_zero_as_zero() {
    check("1e", &[(-0.0, "0.000000e+0"), (-1e-12, "−1.000000e-12")]);
}

#[test]
fn exponent_does_not_group_infinity() {
    check(",e", &[(f64::INFINITY, "Infinity")]);
}

#[test]
fn exponent_can_format_negative_infinity() {
    check(".3e", &[(f64::NEG_INFINITY, "−Infinity")]);
}

#[test]
fn fixed_can_output_fixed_point_notation() {
    check(".1f", &[(0.49, "0.5"), (100.0, "100.0")]);
    check(".2f", &[(0.449, "0.45"), (100.0, "100.00")]);
    check(".3f", &[(0.4449, "0.445"), (100.0, "100.000")]);
    check(".5f", &[(0.444449, "0.44445"), (100.0, "100.00000")]);
}

#[test]
fn fixed_can_output_a_currency_with_comma_grouping_and_sign() {
    check(
        "+$,.2f",
        &[
            (0.0, "+$0.00"),
            (0.429, "+$0.43"),
            (-0.429, "−$0.43"),
            (-1.0, "−$1.00"),
            (1e4, "+$10,000.00"),
        ],
    );
}

#[test]
fn fixed_can_group_thousands_space_fill_and_round_to_significant_digits() {
    check(
        "10,.1f",
        &[(123456.49, " 123,456.5"), (123456.0, " 123,456.0")],
    );
    check(
        "10,.2f",
        &[(1234567.449, "1,234,567.45"), (1234567.0, "1,234,567.00")],
    );
    check(
        "10,.3f",
        &[
            (12345678.4449, "12,345,678.445"),
            (12345678.0, "12,345,678.000"),
        ],
    );
    check(
        "10,.5f",
        &[
            (123456789.444449, "123,456,789.44445"),
            (123456789.0, "123,456,789.00000"),
        ],
    );
}

#[test]
fn fixed_can_display_integers_in_fixed_point_notation() {
    check("f", &[(42.0, "42.000000")]);
}

#[test]
fn fixed_can_format_negative_zero_as_zero() {
    check("f", &[(-0.0, "0.000000"), (-1e-12, "0.000000")]);
}

#[test]
fn fixed_signs_negative_zero_correctly() {
    check(
        "+f",
        &[
            (-0.0, "−0.000000"),
            (0.0, "+0.000000"),
            (-1e-12, "−0.000000"),
            (1e-12, "+0.000000"),
        ],
    );
}

#[test]
fn fixed_can_format_negative_infinity() {
    check("f", &[(f64::NEG_INFINITY, "−Infinity")]);
}

#[test]
fn fixed_does_not_group_infinity() {
    check(",f", &[(f64::INFINITY, "Infinity")]);
}

#[test]
fn general_can_output_general_notation() {
    check(".1g", &[(0.049, "0.05"), (0.49, "0.5"), (100.0, "1e+2")]);
    check(
        ".2g",
        &[(0.449, "0.45"), (100.0, "1.0e+2"), (0.002, "0.0020")],
    );
    check(".3g", &[(0.4449, "0.445"), (100.0, "100")]);
    check(
        ".5g",
        &[(0.444449, "0.44445"), (100.0, "100.00"), (100.2, "100.20")],
    );
}

const GROUPED_GENERAL: [(f64, &str); 8] = [
    (0.0, "0.00000000000"),
    (42.0, "42.0000000000"),
    (42000000.0, "42,000,000.0000"),
    (420000000.0, "420,000,000.000"),
    (-4.0, "−4.00000000000"),
    (-42.0, "−42.0000000000"),
    (-4200000.0, "−4,200,000.00000"),
    (-42000000.0, "−42,000,000.0000"),
];

#[test]
fn general_can_group_thousands_with_general_notation() {
    check(",.12g", &GROUPED_GENERAL);
}

#[test]
fn n_is_an_alias_for_grouped_general() {
    check(".12n", &GROUPED_GENERAL);
    check(
        ".12n",
        &[
            (0.0042, "0.00420000000000"),
            (0.42, "0.420000000000"),
            (1e21, "1.00000000000e+21"),
        ],
    );
}

#[test]
fn n_uses_zero_padding() {
    check("01.0n", &[(0.0, "0")]);
    check("02.0n", &[(0.0, "00")]);
    check("03.0n", &[(0.0, "000")]);
    check("05.0n", &[(0.0, "0,000")]);
    check("08.0n", &[(0.0, "0,000,000")]);
    check("013.0n", &[(0.0, "0,000,000,000")]);
    check("021.0n", &[(0.0, "0,000,000,000,000,000")]);
    check("013.8n", &[(-42000000.0, "−0,042,000,000")]);
}

#[test]
fn none_uses_significant_precision_and_trims_insignificant_zeros() {
    check(".1", &[(4.9, "5"), (0.49, "0.5")]);
    check(".2", &[(4.9, "4.9"), (0.49, "0.49"), (0.449, "0.45")]);
    check(
        ".3",
        &[
            (4.9, "4.9"),
            (0.49, "0.49"),
            (0.449, "0.449"),
            (0.4449, "0.445"),
        ],
    );
    check(".5", &[(0.444449, "0.44445")]);
}

#[test]
fn none_does_not_trim_significant_zeros() {
    check(
        ".5",
        &[
            (10.0, "10"),
            (100.0, "100"),
            (1000.0, "1000"),
            (21010.0, "21010"),
            (1.10001, "1.1"),
            (1.10001e6, "1.1e+6"),
        ],
    );
    check(".6", &[(1.10001, "1.10001"), (1.10001e6, "1.10001e+6")]);
}

#[test]
fn none_also_trims_the_decimal_point_if_there_are_only_insignificant_zeros() {
    check(".5", &[(1.00001, "1"), (1.00001e6, "1e+6")]);
    check(".6", &[(1.00001, "1.00001"), (1.00001e6, "1.00001e+6")]);
}

#[test]
fn none_can_output_a_currency() {
    check(
        "$",
        &[
            (0.0, "$0"),
            (0.042, "$0.042"),
            (0.42, "$0.42"),
            (4.2, "$4.2"),
            (-0.042, "−$0.042"),
            (-0.42, "−$0.42"),
            (-4.2, "−$4.2"),
        ],
    );
}

#[test]
fn none_can_output_a_currency_with_parentheses_for_negative_values() {
    check(
        "($",
        &[
            (0.0, "$0"),
            (0.042, "$0.042"),
            (0.42, "$0.42"),
            (4.2, "$4.2"),
            (-0.042, "($0.042)"),
            (-0.42, "($0.42)"),
            (-4.2, "($4.2)"),
        ],
    );
}

#[test]
fn none_can_format_negative_zero_as_zero() {
    check("", &[(-0.0, "0")]);
}

#[test]
fn none_can_format_negative_infinity() {
    check("", &[(f64::NEG_INFINITY, "−Infinity")]);
}

#[test]
fn rounded_percent_can_output_a_percentage() {
    check(
        "p",
        &[
            (0.00123, "0.123000%"),
            (0.0123, "1.23000%"),
            (0.123, "12.3000%"),
            (0.234, "23.4000%"),
            (1.23, "123.000%"),
            (-0.00123, "−0.123000%"),
            (-0.0123, "−1.23000%"),
            (-0.123, "−12.3000%"),
            (-1.23, "−123.000%"),
        ],
    );
}

#[test]
fn rounded_percent_can_output_a_percentage_with_rounding_and_sign() {
    check(
        "+.2p",
        &[
            (0.00123, "+0.12%"),
            (0.0123, "+1.2%"),
            (0.123, "+12%"),
            (1.23, "+120%"),
            (-0.00123, "−0.12%"),
            (-0.0123, "−1.2%"),
            (-0.123, "−12%"),
            (-1.23, "−120%"),
        ],
    );
}

#[test]
fn rounded_can_round_to_significant_digits() {
    check(
        ".1r",
        &[
            (0.049, "0.05"),
            (-0.049, "−0.05"),
            (0.49, "0.5"),
            (-0.49, "−0.5"),
            (123.45, "100"),
            (0.9, "0.9"),
            (0.09, "0.09"),
            (0.949, "0.9"),
            (0.0949, "0.09"),
            (0.0000000129, "0.00000001"),
        ],
    );
    check(
        ".2r",
        &[
            (0.449, "0.45"),
            (123.45, "120"),
            (0.0000000129, "0.000000013"),
            (0.00000000129, "0.0000000013"),
        ],
    );
    check(
        ".3r",
        &[
            (0.4449, "0.445"),
            (1.00, "1.00"),
            (0.9995, "1.00"),
            (123.45, "123"),
            (0.00000000129, "0.00000000129"),
        ],
    );
    check(
        ".4r",
        &[(123.45, "123.5"), (0.00000000129, "0.000000001290")],
    );
    check(".5r", &[(0.444449, "0.44445"), (123.45, "123.45")]);
    check(".6r", &[(123.45, "123.450")]);
    check("r", &[(123.45, "123.450")]);
    check(".10r", &[(0.9999999999, "0.9999999999")]);
    check(".15r", &[(0.999999999999999, "0.999999999999999")]);
}

#[test]
fn rounded_can_round_zero() {
    check(".2r", &[(0.0, "0")]);
    check(".1r", &[(0.0, "0")]);
    check("r", &[(0.0, "0")]);
}

#[test]
fn rounded_can_round_very_small_numbers() {
    check(".2r", &[(1e-22, "0.00000000000000000000010")]);
}

#[test]
fn prefix_outputs_si_prefix_notation_with_default_precision_6() {
    check(
        "s",
        &[
            (0.0, "0.00000"),
            (1.0, "1.00000"),
            (10.0, "10.0000"),
            (100.0, "100.000"),
            (999.5, "999.500"),
            (999500.0, "999.500k"),
            (1000.0, "1.00000k"),
            (1400.0, "1.40000k"),
            (1500.5, "1.50050k"),
            (0.00001, "10.0000µ"),
            (0.000001, "1.00000µ"),
        ],
    );
}

#[test]
fn prefix_does_not_get_confused_by_nan_and_infinity() {
    check(
        "s",
        &[
            (999500.0, "999.500k"),
            (f64::INFINITY, "Infinity"),
            (f64::NAN, "NaN"),
        ],
    );
}

const THREE_DIGIT_PREFIX: [(f64, &str); 13] = [
    (0.0, "0.00"),
    (1.0, "1.00"),
    (10.0, "10.0"),
    (100.0, "100"),
    (999.5, "1.00k"),
    (999500.0, "1.00M"),
    (1000.0, "1.00k"),
    (1500.5, "1.50k"),
    (145500000.0, "146M"),
    (145999999.99999347, "146M"),
    (1e26, "100Y"),
    (0.000001, "1.00µ"),
    (0.009995, "10.0m"),
];

#[test]
fn prefix_outputs_si_prefix_notation_with_precision_significant_digits() {
    check(".3s", &THREE_DIGIT_PREFIX);
    check(
        ".4s",
        &[(999.5, "999.5"), (999500.0, "999.5k"), (0.009995, "9.995m")],
    );
}

#[test]
fn prefix_formats_numbers_smaller_than_1e_24_with_yocto() {
    let cases = [
        (1.29e-30, "0.0000013y"),
        (1.29e-29, "0.0000129y"),
        (1.29e-28, "0.0001290y"),
        (1.29e-27, "0.0012900y"),
        (1.29e-26, "0.0129000y"),
        (1.29e-25, "0.1290000y"),
        (1.29e-24, "1.2900000y"),
        (1.29e-23, "12.900000y"),
        (1.29e-22, "129.00000y"),
        (1.29e-21, "1.2900000z"),
    ];
    check(".8s", &cases);
    check(".8s", &cases.map(negated));
}

#[test]
fn prefix_formats_numbers_larger_than_1e24_with_yotta() {
    let cases = [
        (1.23e+21, "1.2300000Z"),
        (1.23e+22, "12.300000Z"),
        (1.23e+23, "123.00000Z"),
        (1.23e+24, "1.2300000Y"),
        (1.23e+25, "12.300000Y"),
        (1.23e+26, "123.00000Y"),
        (1.23e+27, "1230.0000Y"),
        (1.23e+28, "12300.000Y"),
        (1.23e+29, "123000.00Y"),
        (1.23e+30, "1230000.0Y"),
    ];
    check(".8s", &cases);
    check(".8s", &cases.map(negated));
}

/// Leaks the expected string, which is fine in a test.
fn negated((value, expected): (f64, &str)) -> (f64, &'static str) {
    (-value, format!("−{expected}").leak())
}

#[test]
fn prefix_outputs_si_prefix_notation_with_a_currency_symbol() {
    check(
        "$.2s",
        &[
            (0.0, "$0.0"),
            (2.5e5, "$250k"),
            (-2.5e8, "−$250M"),
            (2.5e11, "$250G"),
        ],
    );
    check(
        "$.3s",
        &[
            (0.0, "$0.00"),
            (1.0, "$1.00"),
            (10.0, "$10.0"),
            (100.0, "$100"),
            (999.5, "$1.00k"),
            (999500.0, "$1.00M"),
            (1000.0, "$1.00k"),
            (1500.5, "$1.50k"),
            (145500000.0, "$146M"),
            (145999999.9999347, "$146M"),
            (1e26, "$100Y"),
            (0.000001, "$1.00µ"),
            (0.009995, "$10.0m"),
        ],
    );
    check(
        "$.4s",
        &[
            (999.5, "$999.5"),
            (999500.0, "$999.5k"),
            (0.009995, "$9.995m"),
        ],
    );
}

#[test]
fn prefix_precision_is_consistent_for_small_and_large_numbers() {
    check(
        ".0s",
        &[
            (1e-5, "10µ"),
            (1e-4, "100µ"),
            (1e-3, "1m"),
            (1e-2, "10m"),
            (1e-1, "100m"),
            (1e+0, "1"),
            (1e+1, "10"),
            (1e+2, "100"),
            (1e+3, "1k"),
            (1e+4, "10k"),
            (1e+5, "100k"),
        ],
    );
    check(
        ".4s",
        &[
            (1e-5, "10.00µ"),
            (1e-4, "100.0µ"),
            (1e-3, "1.000m"),
            (1e-2, "10.00m"),
            (1e-1, "100.0m"),
            (1e+0, "1.000"),
            (1e+1, "10.00"),
            (1e+2, "100.0"),
            (1e+3, "1.000k"),
            (1e+4, "10.00k"),
            (1e+5, "100.0k"),
        ],
    );
}

#[test]
fn prefix_will_group_thousands_due_to_zero_fill() {
    check(
        "020,s",
        &[
            (42.0, "000,000,000,042.0000"),
            (42e12, "00,000,000,042.0000T"),
        ],
    );
}

#[test]
fn prefix_will_group_thousands_for_very_large_numbers() {
    check(",s", &[(42e30, "42,000,000Y")]);
}

const DEADBEEF: f64 = 0xdeadbeef_u32 as f64;

#[test]
fn hex_returns_the_expected_lowercase_string() {
    check("x", &[(DEADBEEF, "deadbeef")]);
    check("#x", &[(DEADBEEF, "0xdeadbeef")]);
}

#[test]
fn hex_groups_thousands() {
    check(",x", &[(DEADBEEF, "de,adb,eef")]);
    check("#,x", &[(0xadeadbeef_u64 as f64, "0xade,adb,eef")]);
    check("$,x", &[(DEADBEEF, "$de,adb,eef")]);
}

#[test]
fn hex_puts_the_sign_before_the_prefix() {
    check(
        "+#x",
        &[(DEADBEEF, "+0xdeadbeef"), (-DEADBEEF, "−0xdeadbeef")],
    );
    check(
        " #x",
        &[(DEADBEEF, " 0xdeadbeef"), (-DEADBEEF, "−0xdeadbeef")],
    );
}

#[test]
fn hex_always_has_precision_zero() {
    check(".2x", &[(DEADBEEF, "deadbeef"), (-4.2, "−4")]);
}

#[test]
fn hex_rounds_non_integers() {
    check("x", &[(2.4, "2")]);
}

#[test]
fn hex_can_format_negative_zero_as_zero() {
    check("x", &[(-0.0, "0"), (-1e-12, "0")]);
    check("X", &[(-0.0, "0"), (-1e-12, "0")]);
}

#[test]
fn hex_does_not_consider_a_negative_value_to_be_positive() {
    check("x", &[(-3822.0, "−eee")]);
    check("X", &[(-3822.0, "−EEE")]);
}

#[test]
fn hex_returns_the_expected_uppercase_string() {
    check("X", &[(DEADBEEF, "DEADBEEF")]);
    check("#X", &[(DEADBEEF, "0xDEADBEEF")]);
}

#[test]
fn hex_width_considers_the_prefix() {
    check("20x", &[(DEADBEEF, "            deadbeef")]);
    check("#20x", &[(DEADBEEF, "          0xdeadbeef")]);
    check("020x", &[(DEADBEEF, "000000000000deadbeef")]);
    check("#020x", &[(DEADBEEF, "0x0000000000deadbeef")]);
}
