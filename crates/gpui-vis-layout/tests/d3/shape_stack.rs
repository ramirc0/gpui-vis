//! Ported from d3-shape v3.2.1 `test/stack-test.js` and `test/offset/*-test.js`.
//!
//! Skipped: key and value accessors, and the `none` offset test that starts
//! from existing positions. A stack here takes rows of numbers and starts
//! every layer at zero. The diverging tests that start from existing positions
//! pass each layer's height instead. The order tests are unit tests beside the
//! implementation, because an order is not observable on its own.

use gpui_vis_layout::shape::{Stack, StackOffset, StackOrder};

type Layers = Vec<Vec<(f64, f64)>>;

const NAN: f64 = f64::NAN;

/// Stacks `series`, written as d3's tests write them: one slice per layer.
fn stacked<const N: usize>(order: StackOrder, offset: StackOffset, series: &[[f64; N]]) -> Layers {
    let rows = (0..N).map(|row| series.iter().map(move |layer| layer[row]));
    Stack::new().order(order).offset(offset).layers(rows)
}

/// Compares within 1e-6, as d3's `roundSeries`, with NaN equal to NaN.
#[track_caller]
fn assert_layers<const N: usize>(actual: &Layers, expected: &[[(f64, f64); N]]) {
    let same = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || (a - b).abs() < 1e-6;
    let matches = actual.len() == expected.len()
        && actual.iter().zip(expected).all(|(ours, theirs)| {
            ours.len() == N
                && ours
                    .iter()
                    .zip(theirs)
                    .all(|(a, b)| same(a.0, b.0) && same(a.1, b.1))
        });
    assert!(matches, "{actual:?} does not match {expected:?}");
}

const DATA: [[f64; 4]; 3] = [
    [1.0, 3.0, 5.0, 1.0],
    [2.0, 4.0, 2.0, 3.0],
    [1.0, 2.0, 4.0, 2.0],
];

const SERIES: [[f64; 3]; 3] = [[1.0, 2.0, 1.0], [3.0, 4.0, 2.0], [5.0, 2.0, 4.0]];
const SERIES_WITH_NAN: [[f64; 3]; 3] = [[1.0, 2.0, 1.0], [3.0, NAN, 2.0], [5.0, 2.0, 4.0]];

#[test]
fn computes_the_stacked_series_for_the_given_data() {
    assert_layers(
        &Stack::new().layers(DATA),
        &[
            [(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 4.0), (2.0, 6.0), (1.0, 3.0)],
            [(4.0, 9.0), (6.0, 8.0), (3.0, 7.0)],
            [(9.0, 10.0), (8.0, 11.0), (7.0, 9.0)],
        ],
    );
}

#[test]
fn order_sets_the_order() {
    assert_layers(
        &Stack::new().order(StackOrder::Reverse).layers(DATA),
        &[
            [(9.0, 10.0), (9.0, 11.0), (8.0, 9.0)],
            [(6.0, 9.0), (5.0, 9.0), (6.0, 8.0)],
            [(1.0, 6.0), (3.0, 5.0), (2.0, 6.0)],
            [(0.0, 1.0), (0.0, 3.0), (0.0, 2.0)],
        ],
    );
}

#[test]
fn offset_sets_the_offset() {
    assert_layers(
        &Stack::new().offset(StackOffset::Expand).layers(DATA),
        &[
            [(0.0, 0.1), (0.0, 2.0 / 11.0), (0.0, 1.0 / 9.0)],
            [(0.1, 0.4), (2.0 / 11.0, 6.0 / 11.0), (1.0 / 9.0, 3.0 / 9.0)],
            [(0.4, 0.9), (6.0 / 11.0, 8.0 / 11.0), (3.0 / 9.0, 7.0 / 9.0)],
            [(0.9, 1.0), (8.0 / 11.0, 1.0), (7.0 / 9.0, 1.0)],
        ],
    );
}

#[test]
fn zero_stacks_each_layer_on_the_one_before() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Zero, &SERIES),
        &[
            [(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 4.0), (2.0, 6.0), (1.0, 3.0)],
            [(4.0, 9.0), (6.0, 8.0), (3.0, 7.0)],
        ],
    );
}

#[test]
fn zero_treats_nan_as_zero() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Zero, &SERIES_WITH_NAN),
        &[
            [(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 4.0), (2.0, NAN), (1.0, 3.0)],
            [(4.0, 9.0), (2.0, 4.0), (3.0, 7.0)],
        ],
    );
}

#[test]
fn zero_observes_the_order() {
    assert_layers(
        &stacked(StackOrder::Reverse, StackOffset::Zero, &SERIES),
        &[
            [(8.0, 9.0), (6.0, 8.0), (6.0, 7.0)],
            [(5.0, 8.0), (2.0, 6.0), (4.0, 6.0)],
            [(0.0, 5.0), (0.0, 2.0), (0.0, 4.0)],
        ],
    );
}

#[test]
fn expand_fills_the_unit_interval() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Expand, &SERIES),
        &[
            [(0.0, 1.0 / 9.0), (0.0, 2.0 / 8.0), (0.0, 1.0 / 7.0)],
            [
                (1.0 / 9.0, 4.0 / 9.0),
                (2.0 / 8.0, 6.0 / 8.0),
                (1.0 / 7.0, 3.0 / 7.0),
            ],
            [(4.0 / 9.0, 1.0), (6.0 / 8.0, 1.0), (3.0 / 7.0, 1.0)],
        ],
    );
}

#[test]
fn expand_treats_nan_as_zero() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Expand, &SERIES_WITH_NAN),
        &[
            [(0.0, 1.0 / 9.0), (0.0, 2.0 / 4.0), (0.0, 1.0 / 7.0)],
            [
                (1.0 / 9.0, 4.0 / 9.0),
                (2.0 / 4.0, NAN),
                (1.0 / 7.0, 3.0 / 7.0),
            ],
            [(4.0 / 9.0, 1.0), (2.0 / 4.0, 1.0), (3.0 / 7.0, 1.0)],
        ],
    );
}

#[test]
fn expand_observes_the_order() {
    assert_layers(
        &stacked(StackOrder::Reverse, StackOffset::Expand, &SERIES),
        &[
            [(8.0 / 9.0, 1.0), (6.0 / 8.0, 1.0), (6.0 / 7.0, 1.0)],
            [
                (5.0 / 9.0, 8.0 / 9.0),
                (2.0 / 8.0, 6.0 / 8.0),
                (4.0 / 7.0, 6.0 / 7.0),
            ],
            [(0.0, 5.0 / 9.0), (0.0, 2.0 / 8.0), (0.0, 4.0 / 7.0)],
        ],
    );
}

#[test]
fn diverging_applies_a_zero_baseline() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Diverging, &SERIES),
        &[
            [(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 4.0), (2.0, 6.0), (1.0, 3.0)],
            [(4.0, 9.0), (6.0, 8.0), (3.0, 7.0)],
        ],
    );
}

#[test]
fn diverging_handles_a_single_series() {
    assert_layers(
        &stacked(
            StackOrder::Given,
            StackOffset::Diverging,
            &[[1.0, 2.0, 1.0]],
        ),
        &[[(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)]],
    );
}

#[test]
fn diverging_treats_nan_as_zero() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Diverging, &SERIES_WITH_NAN),
        &[
            [(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 4.0), (0.0, NAN), (1.0, 3.0)],
            [(4.0, 9.0), (2.0, 4.0), (3.0, 7.0)],
        ],
    );
}

#[test]
fn diverging_observes_the_order() {
    assert_layers(
        &stacked(StackOrder::Reverse, StackOffset::Diverging, &SERIES),
        &[
            [(8.0, 9.0), (6.0, 8.0), (6.0, 7.0)],
            [(5.0, 8.0), (2.0, 6.0), (4.0, 6.0)],
            [(0.0, 5.0), (0.0, 2.0), (0.0, 4.0)],
        ],
    );
}

#[test]
fn diverging_puts_negative_values_below_zero_in_order() {
    let series = [[1.0, -2.0, -1.0], [-3.0, -4.0, -2.0], [-5.0, -2.0, 4.0]];
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Diverging, &series),
        &[
            [(0.0, 1.0), (-2.0, 0.0), (-1.0, 0.0)],
            [(-3.0, 0.0), (-6.0, -2.0), (-3.0, -1.0)],
            [(-8.0, -3.0), (-8.0, -6.0), (0.0, 4.0)],
        ],
    );
}

#[test]
fn diverging_puts_zero_values_at_zero_in_order() {
    let series = [[1.0, 2.0, -1.0], [3.0, 0.0, 0.0], [5.0, 2.0, 4.0]];
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Diverging, &series),
        &[
            [(0.0, 1.0), (0.0, 2.0), (-1.0, 0.0)],
            [(1.0, 4.0), (0.0, 0.0), (0.0, 0.0)],
            [(4.0, 9.0), (2.0, 4.0), (0.0, 4.0)],
        ],
    );
}

#[test]
fn silhouette_centers_the_stack_around_zero() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Silhouette, &SERIES),
        &[
            [(-4.5, -3.5), (-4.0, -2.0), (-3.5, -2.5)],
            [(-3.5, -0.5), (-2.0, 2.0), (-2.5, -0.5)],
            [(-0.5, 4.5), (2.0, 4.0), (-0.5, 3.5)],
        ],
    );
}

#[test]
fn silhouette_treats_nan_as_zero() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Silhouette, &SERIES_WITH_NAN),
        &[
            [(-4.5, -3.5), (-2.0, 0.0), (-3.5, -2.5)],
            [(-3.5, -0.5), (0.0, NAN), (-2.5, -0.5)],
            [(-0.5, 4.5), (0.0, 2.0), (-0.5, 3.5)],
        ],
    );
}

#[test]
fn silhouette_observes_the_order() {
    assert_layers(
        &stacked(StackOrder::Reverse, StackOffset::Silhouette, &SERIES),
        &[
            [(3.5, 4.5), (2.0, 4.0), (2.5, 3.5)],
            [(0.5, 3.5), (-2.0, 2.0), (0.5, 2.5)],
            [(-4.5, 0.5), (-4.0, -2.0), (-3.5, 0.5)],
        ],
    );
}

#[test]
fn wiggle_minimizes_weighted_wiggle() {
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Wiggle, &SERIES),
        &[
            [(0.0, 1.0), (-1.0, 1.0), (0.7857143, 1.7857143)],
            [(1.0, 4.0), (1.0, 5.0), (1.7857143, 3.7857143)],
            [(4.0, 9.0), (5.0, 7.0), (3.7857143, 7.7857143)],
        ],
    );
}

#[test]
fn wiggle_treats_nan_as_zero() {
    let series = [
        [1.0, 2.0, 1.0],
        [NAN, NAN, NAN],
        [3.0, 4.0, 2.0],
        [5.0, 2.0, 4.0],
    ];
    assert_layers(
        &stacked(StackOrder::Given, StackOffset::Wiggle, &series),
        &[
            [(0.0, 1.0), (-1.0, 1.0), (0.7857143, 1.7857143)],
            [(1.0, NAN), (1.0, NAN), (1.7857143, NAN)],
            [(1.0, 4.0), (1.0, 5.0), (1.7857143, 3.7857143)],
            [(4.0, 9.0), (5.0, 7.0), (3.7857143, 7.7857143)],
        ],
    );
}

#[test]
fn wiggle_observes_the_order() {
    assert_layers(
        &stacked(StackOrder::Reverse, StackOffset::Wiggle, &SERIES),
        &[
            [(8.0, 9.0), (8.0, 10.0), (7.21428571, 8.21428571)],
            [(5.0, 8.0), (4.0, 8.0), (5.21428571, 7.21428571)],
            [(0.0, 5.0), (2.0, 4.0), (1.21428571, 5.21428571)],
        ],
    );
}
