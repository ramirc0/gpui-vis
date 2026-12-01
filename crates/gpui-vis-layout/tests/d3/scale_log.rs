//! Ported from d3-scale v4.0.3 `test/log-test.js`.
//!
//! Skipped: descending and piecewise domains, non-numeric ranges, custom
//! interpolators, `copy`, and a format function passed to `tickFormat`.
//! `Log::new([], ..)` has the domain `(0, 1)`, so the tests of d3's default
//! domain name `[1, 10]`.

use gpui_vis_layout::scale::Log;

use crate::support::assert_close;

const UNIT: (f64, f64) = (0.0, 1.0);

fn log(domain: [f64; 2]) -> Log {
    Log::new(domain, UNIT)
}

fn values(scale: &Log, count: usize) -> Vec<f64> {
    scale.ticks(count).iter().map(|tick| tick.value).collect()
}

/// Labels the ticks for `tick_count` with the format for `format_count`, as `x.ticks(a).map(x.tickFormat(b))`.
fn labels(scale: &Log, tick_count: usize, format_count: f64, specifier: &str) -> Vec<String> {
    let format = scale.tick_format(format_count, specifier.parse().unwrap());
    values(scale, tick_count).into_iter().map(format).collect()
}

fn default_labels(scale: &Log, count: usize) -> Vec<String> {
    scale
        .ticks(count)
        .into_iter()
        .map(|tick| tick.label)
        .collect()
}

fn round(value: f64) -> f64 {
    (value * 1e12).round() / 1e12
}

#[test]
fn the_decade_from_one_to_ten_maps_as_expected() {
    let x = log([1.0, 10.0]);
    assert_eq!(x.domain(), (1.0, 10.0));
    assert_close(x.at(5.0), 0.69897);
    assert_close(x.invert(0.69897), 5.0);
    assert_close(x.at(3.162278), 0.5);
    assert_close(x.invert(0.5), 3.162278);
}

#[test]
fn domain_can_take_negative_values() {
    let x = log([-100.0, -1.0]);
    assert_eq!(
        labels(&x, 10, f64::INFINITY, "s"),
        [
            "−100", "−90", "−80", "−70", "−60", "−50", "−40", "−30", "−20", "−10", "−9", "−8",
            "−7", "−6", "−5", "−4", "−3", "−2", "−1"
        ]
    );
    assert_close(x.at(-50.0), 0.150515);
}

#[test]
fn domain_preserves_specified_domain_exactly() {
    assert_eq!(log([0.1, 1000.0]).domain(), (0.1, 1000.0));
}

#[test]
fn ticks_returns_exact_ticks_with_no_floating_point_error() {
    assert_eq!(values(&log([0.15, 0.68]), 10), [0.2, 0.3, 0.4, 0.5, 0.6]);
    assert_eq!(
        values(&log([-0.68, -0.15]), 10),
        [-0.6, -0.5, -0.4, -0.3, -0.2]
    );
}

#[test]
fn does_not_clamp_by_default() {
    let x = log([1.0, 10.0]);
    assert_close(x.at(0.5), -0.3010299);
    assert_close(x.at(15.0), 1.1760913);
}

#[test]
fn clamped_clamps_to_the_domain() {
    let x = log([1.0, 10.0]).clamped();
    assert_close(x.at(-1.0), 0.0);
    assert_close(x.at(5.0), 0.69897);
    assert_close(x.at(15.0), 1.0);
}

#[test]
fn clamped_invert_clamps_to_the_range() {
    let x = log([1.0, 10.0]).clamped();
    assert_close(x.invert(-0.1), 1.0);
    assert_close(x.invert(0.69897), 5.0);
    assert_close(x.invert(1.5), 10.0);
}

#[test]
fn maps_a_number_x_to_a_number_y() {
    let x = log([1.0, 2.0]);
    assert_close(x.at(0.5), -1.0);
    assert_close(x.at(1.0), 0.0);
    assert_close(x.at(1.5), 0.5849625);
    assert_close(x.at(2.0), 1.0);
    assert_close(x.at(2.5), 1.3219281);
}

#[test]
fn invert_maps_a_number_y_to_a_number_x() {
    let x = log([1.0, 2.0]);
    assert_close(x.invert(-1.0), 0.5);
    assert_close(x.invert(0.0), 1.0);
    assert_close(x.invert(0.5849625), 1.5);
    assert_close(x.invert(1.0), 2.0);
    assert_close(x.invert(1.3219281), 2.5);
}

#[test]
fn base_sets_the_log_base_changing_the_ticks() {
    let x = log([1.0, 32.0]);
    assert_eq!(
        default_labels(&x.base(2.0), 10),
        ["1", "2", "4", "8", "16", "32"]
    );
    assert_eq!(
        default_labels(&x.base(std::f64::consts::E), 10),
        ["1", "2.71828182846", "7.38905609893", "20.0855369232"]
    );
}

#[test]
fn nice_nices_the_domain_extending_it_to_powers_of_ten() {
    assert_eq!(log([1.1, 10.9]).nice().domain(), (1.0, 100.0));
    assert_eq!(log([0.7, 11.001]).nice().domain(), (0.1, 100.0));
    assert_eq!(log([0.01, 0.49]).nice().domain(), (0.01, 1.0));
    let x = log([1.5, 50.0]).nice();
    assert_eq!(x.domain(), (1.0, 100.0));
    assert_close(x.at(1.0), 0.0);
    assert_close(x.at(100.0), 1.0);
}

#[test]
fn nice_works_on_degenerate_domains() {
    assert_eq!(log([0.0, 0.0]).nice().domain(), (0.0, 0.0));
    assert_eq!(log([0.5, 0.5]).nice().domain(), (0.1, 1.0));
}

#[test]
fn ticks_generates_the_expected_power_of_ten_for_ascending_ticks() {
    let rounded = |domain| {
        values(&log(domain), 10)
            .into_iter()
            .map(round)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        rounded([1e-1, 1e1]),
        [
            0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
            9.0, 10.0
        ]
    );
    assert_eq!(
        rounded([1e-1, 1e0]),
        [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]
    );
    assert_eq!(
        rounded([-1e0, -1e-1]),
        [-1.0, -0.9, -0.8, -0.7, -0.6, -0.5, -0.4, -0.3, -0.2, -0.1]
    );
}

#[test]
fn ticks_generates_the_expected_power_of_ten_ticks_for_small_domains() {
    assert_eq!(values(&log([1.0, 5.0]), 10), [1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(
        values(&log([-5.0, -1.0]), 10),
        [-5.0, -4.0, -3.0, -2.0, -1.0]
    );
    let s = log([286.9252014, 329.4978332]);
    assert_eq!(values(&s, 1), [300.0]);
    assert_eq!(values(&s, 2), [300.0]);
    assert_eq!(values(&s, 3), [300.0, 320.0]);
    assert_eq!(values(&s, 4), [290.0, 300.0, 310.0, 320.0]);
    assert_eq!(
        values(&s, 10),
        [290.0, 295.0, 300.0, 305.0, 310.0, 315.0, 320.0, 325.0]
    );
}

#[test]
fn ticks_generates_linear_ticks_when_the_domain_extent_is_small() {
    assert_eq!(
        values(&log([41.0, 42.0]), 10),
        [
            41.0, 41.1, 41.2, 41.3, 41.4, 41.5, 41.6, 41.7, 41.8, 41.9, 42.0
        ]
    );
}

#[test]
fn base_ticks_generates_the_expected_power_of_base_ticks() {
    let s = log([0.1, 100.0]).base(std::f64::consts::E);
    let rounded: Vec<f64> = values(&s, 10).into_iter().map(round).collect();
    assert_eq!(
        rounded,
        [
            0.135335283237,
            0.367879441171,
            1.0,
            2.718281828459,
            7.389056098931,
            20.085536923188,
            54.598150033144
        ]
    );
}

#[test]
fn tick_format_returns_a_filtered_s_format() {
    let s = log([1e-1, 1e1]);
    let ten = [
        "100m", "200m", "300m", "400m", "500m", "", "", "", "", "1", "2", "3", "4", "5", "", "",
        "", "", "10",
    ];
    assert_eq!(default_labels(&s, 10), ten);
    assert_eq!(labels(&s, 10, 10.0, "s"), ten);
    assert_eq!(
        labels(&s, 10, 5.0, "s"),
        [
            "100m", "200m", "", "", "", "", "", "", "", "1", "2", "", "", "", "", "", "", "", "10"
        ]
    );
    let powers = [
        "100m", "", "", "", "", "", "", "", "", "1", "", "", "", "", "", "", "", "", "10",
    ];
    assert_eq!(labels(&s, 10, 1.0, "s"), powers);
    assert_eq!(labels(&s, 10, 0.0, "s"), powers);
}

#[test]
fn tick_format_returns_the_specified_format_filtered() {
    assert_eq!(
        labels(&log([1e-1, 1e1]), 10, 10.0, "+"),
        [
            "+0.1", "+0.2", "+0.3", "+0.4", "+0.5", "", "", "", "", "+1", "+2", "+3", "+4", "+5",
            "", "", "", "", "+10"
        ]
    );
}

#[test]
fn base_tick_format_returns_the_comma_format() {
    let s = log([1e-1, 1e1]).base(std::f64::consts::E);
    assert_eq!(
        default_labels(&s, 10),
        [
            "0.135335283237",
            "0.367879441171",
            "1",
            "2.71828182846",
            "7.38905609893"
        ]
    );
}

#[test]
fn base_tick_format_returns_a_filtered_comma_format() {
    let s = log([1e-1, 1e1]).base(16.0);
    assert_eq!(
        labels(&s, 10, 10.0, ","),
        [
            "0.125", "0.1875", "0.25", "0.3125", "0.375", "", "", "", "", "", "", "", "", "", "1",
            "2", "3", "4", "5", "6", "", "", "", ""
        ]
    );
    assert_eq!(
        labels(&s, 10, 5.0, ","),
        [
            "0.125", "0.1875", "", "", "", "", "", "", "", "", "", "", "", "", "1", "2", "3", "",
            "", "", "", "", "", ""
        ]
    );
    assert_eq!(
        labels(&s, 10, 1.0, ","),
        [
            "", "", "", "", "", "", "", "", "", "", "", "", "", "", "1", "", "", "", "", "", "",
            "", "", ""
        ]
    );
}

#[test]
fn ticks_generates_log_ticks() {
    assert_eq!(
        labels(&log([1.0, 10.0]), 10, f64::INFINITY, "s"),
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]
    );
    let wide: Vec<String> = labels(&log([0.95, 1.05e8]), 10, 8.0, "s")
        .into_iter()
        .filter(|label| !label.is_empty())
        .collect();
    assert_eq!(
        wide,
        ["1", "10", "100", "1k", "10k", "100k", "1M", "10M", "100M"]
    );
}

#[test]
fn tick_format_filters_ticks_to_about_count() {
    assert_eq!(
        labels(&log([1.0, 10.0]), 10, 5.0, "s"),
        ["1", "2", "3", "4", "5", "", "", "", "", "10"]
    );
}

#[test]
fn ticks_filters_powers_of_ten_ticks_for_huge_domains() {
    assert_eq!(
        default_labels(&log([1.0, 1e10]), 10),
        [
            "1", "10", "100", "1k", "10k", "100k", "1M", "10M", "100M", "1G", "10G"
        ]
    );
    assert_eq!(
        default_labels(&log([1e-29, 1e-1]), 10),
        [
            "0.0001y", "0.01y", "1y", "100y", "10z", "1a", "100a", "10f", "1p", "100p", "10n",
            "1µ", "100µ", "10m"
        ]
    );
}

const FOUR_DECADES_AND_TWO: [&str; 55] = [
    "10m", "20m", "30m", "", "", "", "", "", "", "100m", "200m", "300m", "", "", "", "", "", "",
    "1", "2", "3", "", "", "", "", "", "", "10", "20", "30", "", "", "", "", "", "", "100", "200",
    "300", "", "", "", "", "", "", "1k", "2k", "3k", "", "", "", "", "", "", "10k",
];

#[test]
fn ticks_generates_ticks_that_cover_the_domain() {
    assert_eq!(
        default_labels(&log([0.01, 10000.0]), 20),
        FOUR_DECADES_AND_TWO
    );
}

#[test]
fn ticks_generates_ticks_that_cover_the_niced_domain() {
    assert_eq!(
        default_labels(&log([0.0124123, 1230.4]).nice(), 20),
        FOUR_DECADES_AND_TWO
    );
}

/// Returns the labels d3 expects over `[0.02, 100.1]`: the first tick, then the first two of each decade.
fn two_per_decade(
    first: &'static str,
    decades: [[&'static str; 2]; 3],
    last: &'static str,
) -> Vec<&'static str> {
    let mut expected = vec![first];
    for pair in decades {
        expected.extend([""; 7]);
        expected.extend(pair);
    }
    expected.extend([""; 7]);
    expected.push(last);
    expected
}

#[test]
fn tick_format_with_a_specifier_trims_trailing_zeroes_by_default() {
    assert_eq!(
        labels(&log([0.02, 100.1]), 10, 10.0, "f"),
        two_per_decade("0.02", [["0.1", "0.2"], ["1", "2"], ["10", "20"]], "100")
    );
}

#[test]
fn tick_format_with_base_two_trims_trailing_zeroes_by_default() {
    assert_eq!(
        labels(&log([0.02, 100.1]).base(2.0), 10, 10.0, "f"),
        [
            "0.03125", "0.0625", "0.125", "0.25", "0.5", "1", "2", "4", "8", "16", "32", "64"
        ]
    );
}

#[test]
fn tick_format_preserves_trailing_zeroes_if_needed() {
    assert_eq!(
        labels(&log([0.02, 100.1]), 10, 10.0, ".1f"),
        two_per_decade(
            "0.0",
            [["0.1", "0.2"], ["1.0", "2.0"], ["10.0", "20.0"]],
            "100.0"
        )
    );
}

/// Returns the labels d3 expects over `[1, 1000.1]`: the first three of each decade, then `last`.
fn three_per_decade(decades: [[&'static str; 3]; 3], last: &'static str) -> Vec<&'static str> {
    let mut expected = Vec::new();
    for triple in decades {
        expected.extend(triple);
        expected.extend([""; 6]);
    }
    expected.push(last);
    expected
}

#[test]
fn tick_format_with_a_specifier_returns_a_filtered_format() {
    let x = log([1.0, 1000.1]);
    assert_eq!(
        labels(&x, 10, 10.0, "+,d"),
        three_per_decade(
            [
                ["+1", "+2", "+3"],
                ["+10", "+20", "+30"],
                ["+100", "+200", "+300"]
            ],
            "+1,000"
        )
    );
    assert_eq!(
        labels(&x, 10, 10.0, "s"),
        three_per_decade(
            [["1", "2", "3"], ["10", "20", "30"], ["100", "200", "300"]],
            "1k"
        )
    );
}

#[test]
fn ticks_returns_the_empty_array_when_the_domain_is_degenerate() {
    for domain in [[0.0, 1.0], [-1.0, 0.0], [-1.0, 1.0], [0.0, 0.0]] {
        assert!(values(&log(domain), 10).is_empty(), "{domain:?}");
    }
}
