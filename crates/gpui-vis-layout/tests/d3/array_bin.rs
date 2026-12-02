//! Ported from d3-array v3.2.5 `test/bin-test.js`.
//!
//! Skipped: the getters, iterables, coercion of strings, and the domain and
//! threshold functions. A rule of `Thresholds` stands in for a threshold
//! function. `null` and `undefined` are NaN here.

use gpui_vis_layout::bin::{Bin, Bins, Thresholds};
use gpui_vis_layout::scale::ticks;

use crate::support::table;

fn boxed<T, const N: usize>(items: [T; N], x0: f64, x1: f64) -> Bin<T> {
    Bin {
        x0,
        x1,
        items: items.into(),
    }
}

fn of<const N: usize>(bins: Bins, data: [f64; N]) -> Vec<Bin<f64>> {
    bins.of(data, |&value| value)
}

#[test]
fn computes_bins_of_the_specified_array_of_data() {
    assert_eq!(
        of(Bins::new(), [0.0, 0.0, 0.0, 10.0, 20.0, 20.0]),
        [
            boxed([0.0, 0.0, 0.0], 0.0, 5.0),
            boxed([], 5.0, 10.0),
            boxed([10.0], 10.0, 15.0),
            boxed([], 15.0, 20.0),
            boxed([20.0, 20.0], 20.0, 25.0),
        ]
    );
}

#[test]
fn a_constant_value_gives_one_bin() {
    let bins = Bins::new().of([0.0, 0.0, 0.0, 1.0, 2.0, 2.0], |_| 12.0);
    assert_eq!(bins, [boxed([0.0, 0.0, 0.0, 1.0, 2.0, 2.0], 12.0, 12.0)]);
}

#[test]
fn does_not_bin_nan() {
    assert_eq!(
        of(
            Bins::new(),
            [0.0, f64::NAN, f64::NAN, f64::NAN, 10.0, 20.0, 20.0]
        ),
        [
            boxed([0.0], 0.0, 5.0),
            boxed([], 5.0, 10.0),
            boxed([10.0], 10.0, 15.0),
            boxed([], 15.0, 20.0),
            boxed([20.0, 20.0], 20.0, 25.0),
        ]
    );
}

#[test]
fn the_value_accessor_reads_the_number() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Datum {
        value: f64,
    }
    let (a, b, c) = (
        Datum { value: 0.0 },
        Datum { value: 10.0 },
        Datum { value: 20.0 },
    );
    assert_eq!(
        Bins::new().of([a, a, a, b, c, c], |datum| datum.value),
        [
            boxed([a, a, a], 0.0, 5.0),
            boxed([], 5.0, 10.0),
            boxed([b], 10.0, 15.0),
            boxed([], 15.0, 20.0),
            boxed([c, c], 20.0, 25.0),
        ]
    );
}

#[test]
fn domain_sets_the_domain() {
    assert_eq!(
        of(
            Bins::new().domain((0.0, 20.0)),
            [1.0, 2.0, 2.0, 10.0, 18.0, 18.0]
        ),
        [
            boxed([1.0, 2.0, 2.0], 0.0, 5.0),
            boxed([], 5.0, 10.0),
            boxed([10.0], 10.0, 15.0),
            boxed([18.0, 18.0], 15.0, 20.0),
        ]
    );
}

#[test]
fn a_count_sets_the_approximate_number_of_bin_thresholds() {
    assert_eq!(
        of(
            Bins::new().thresholds(Thresholds::Count(3)),
            [0.0, 0.0, 0.0, 10.0, 30.0, 30.0]
        ),
        [
            boxed([0.0, 0.0, 0.0], 0.0, 10.0),
            boxed([10.0], 10.0, 20.0),
            boxed([], 20.0, 30.0),
            boxed([30.0, 30.0], 30.0, 40.0),
        ]
    );
    assert_eq!(
        of(
            Bins::new().thresholds(Thresholds::Count(5)),
            [0.0, 0.0, 0.0, 10.0, 30.0, 30.0]
        ),
        [
            boxed([0.0, 0.0, 0.0], 0.0, 5.0),
            boxed([], 5.0, 10.0),
            boxed([10.0], 10.0, 15.0),
            boxed([], 15.0, 20.0),
            boxed([], 20.0, 25.0),
            boxed([], 25.0, 30.0),
            boxed([30.0, 30.0], 30.0, 35.0),
        ]
    );
}

#[test]
fn cuts_set_the_bin_thresholds() {
    assert_eq!(
        of(
            Bins::new().thresholds(Thresholds::Cuts(vec![10.0, 20.0])),
            [0.0, 0.0, 0.0, 10.0, 30.0, 30.0]
        ),
        [
            boxed([0.0, 0.0, 0.0], 0.0, 10.0),
            boxed([10.0], 10.0, 20.0),
            boxed([30.0, 30.0], 20.0, 30.0),
        ]
    );
}

#[test]
fn cuts_outside_the_domain_are_ignored() {
    assert_eq!(
        of(
            Bins::new().thresholds(Thresholds::Cuts(vec![0.0, 1.0, 2.0, 3.0, 4.0])),
            [0.0, 1.0, 2.0, 3.0]
        ),
        [
            boxed([0.0], 0.0, 1.0),
            boxed([1.0], 1.0, 2.0),
            boxed([2.0], 2.0, 3.0),
            boxed([3.0], 3.0, 3.0),
        ]
    );
    let bins = Bins::new()
        .domain((4.0, 5.0))
        .thresholds(Thresholds::Cuts(vec![3.0, 4.0, 5.0, 6.0]));
    assert_eq!(
        of(bins, [5.0]),
        [boxed([], 4.0, 5.0), boxed([5.0], 5.0, 5.0)]
    );
}

#[test]
fn uses_nice_thresholds() {
    let bins = Bins::new()
        .domain((0.0, 1.0))
        .thresholds(Thresholds::Count(5));
    let edges: Vec<(f64, f64)> = of(bins, []).iter().map(|bin| (bin.x0, bin.x1)).collect();
    assert_eq!(
        edges,
        [(0.0, 0.2), (0.2, 0.4), (0.4, 0.6), (0.6, 0.8), (0.8, 1.0)]
    );
}

const FRACTIONS: [f64; 6] = [9.8, 10.0, 11.0, 12.0, 13.0, 13.2];

#[test]
fn the_rightmost_bin_is_not_too_wide() {
    assert_eq!(
        of(Bins::new(), FRACTIONS),
        [
            boxed([9.8], 9.0, 10.0),
            boxed([10.0], 10.0, 11.0),
            boxed([11.0], 11.0, 12.0),
            boxed([12.0], 12.0, 13.0),
            boxed([13.0, 13.2], 13.0, 14.0),
        ]
    );
}

#[track_caller]
fn assert_half_steps(bins: Bins, low: f64, high: f64) {
    assert_eq!(
        of(bins.thresholds(Thresholds::Count(10)), FRACTIONS),
        [
            boxed([9.8], low, 10.0),
            boxed([10.0], 10.0, 10.5),
            boxed([], 10.5, 11.0),
            boxed([11.0], 11.0, 11.5),
            boxed([], 11.5, 12.0),
            boxed([12.0], 12.0, 12.5),
            boxed([], 12.5, 13.0),
            boxed([13.0, 13.2], 13.0, high),
        ]
    );
}

#[test]
fn handles_a_fractional_step() {
    assert_half_steps(Bins::new(), 9.5, 13.5);
}

#[test]
fn handles_a_fractional_step_with_a_custom_domain_that_is_not_aligned() {
    assert_half_steps(Bins::new().domain((9.7, 13.3)), 9.7, 13.3);
}

#[test]
fn handles_a_fractional_step_with_a_custom_aligned_domain() {
    assert_half_steps(Bins::new().domain((9.5, 13.5)), 9.5, 13.5);
}

#[test]
fn bins_whole_numbers_at_half_steps() {
    assert_eq!(
        of(
            Bins::new().thresholds(Thresholds::Count(10)),
            [1.0, 2.0, 3.0, 4.0, 5.0]
        ),
        [
            boxed([1.0], 1.0, 1.5),
            boxed([], 1.5, 2.0),
            boxed([2.0], 2.0, 2.5),
            boxed([], 2.5, 3.0),
            boxed([3.0], 3.0, 3.5),
            boxed([], 3.5, 4.0),
            boxed([4.0], 4.0, 4.5),
            boxed([], 4.5, 5.0),
            boxed([5.0], 5.0, 5.5),
        ]
    );
}

#[test]
fn athletes_produce_the_expected_result() {
    let heights = table("athletes.csv");
    let heights = heights
        .iter()
        .map(|row| row[0].parse::<f64>().expect("a height"));
    let bins = Bins::new()
        .thresholds(Thresholds::Count(57))
        .of(heights, |&height| height);
    let counts: Vec<usize> = bins.iter().map(|bin| bin.items.len()).collect();
    assert_eq!(
        counts,
        [
            1, 0, 0, 0, 0, 0, 2, 1, 2, 1, 1, 4, 11, 7, 13, 39, 78, 93, 119, 193, 354, 393, 573,
            483, 651, 834, 808, 763, 627, 648, 833, 672, 578, 498, 395, 425, 278, 235, 182, 128,
            91, 69, 43, 29, 21, 23, 3, 3, 1, 1, 1
        ]
    );
}

#[test]
fn assigns_floating_point_values_to_the_correct_bins() {
    for count in [
        1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000,
    ] {
        let bins = Bins::new()
            .thresholds(Thresholds::Count(count))
            .of(ticks(1.0, 2.0, count as f64), |&value| value);
        assert!(bins.iter().all(|bin| bin.items.len() == 1), "{count}");
    }
}

#[test]
fn assigns_integer_values_to_the_correct_bins() {
    assert_eq!(
        of(Bins::new().domain((4.0, 5.0)), [5.0]),
        [boxed([5.0], 4.0, 5.0)]
    );
    let eights = [8.0; 17];
    assert_eq!(
        of(Bins::new().domain((3.0, 8.0)), eights),
        [
            boxed([], 3.0, 4.0),
            boxed([], 4.0, 5.0),
            boxed([], 5.0, 6.0),
            boxed([], 6.0, 7.0),
            boxed(eights, 7.0, 8.0),
        ]
    );
}
