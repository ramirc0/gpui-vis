//! Ported from d3-shape v3.2.1 `test/pie-test.js`.
//!
//! Skipped: accessor tests and custom comparators. d3 sorts by descending
//! value unless told otherwise and returns the arcs in input order, each with
//! its rank. A `Pie` keeps the input order unless `descending` is called, and
//! returns the slices in the order they are laid out, each with its input
//! index. `arcs` turns the slices back into d3's form.

use std::f64::consts::PI;

use gpui_vis_layout::shape::Pie;

const NAN: f64 = f64::NAN;

/// Lays out `values` and returns `(rank, start angle, end angle, pad angle)` for each, in input order.
fn arcs<const N: usize>(pie: Pie, values: [f64; N]) -> [(usize, f64, f64, f64); N] {
    let slices = pie.slices(values);
    assert_eq!(slices.len(), N);
    let mut arcs = [(0, 0.0, 0.0, 0.0); N];
    for (rank, slice) in slices.iter().enumerate() {
        assert!(slice.value == values[slice.index] || slice.value.is_nan());
        arcs[slice.index] = (rank, slice.start_angle, slice.end_angle, slice.pad_angle);
    }
    arcs
}

#[test]
fn returns_arcs_in_input_order() {
    assert_eq!(
        arcs(Pie::new().descending(), [1.0, 3.0, 2.0]),
        [
            (2, 5.235987755982988, 6.283185307179585, 0.0),
            (0, 0.000000000000000, 3.141592653589793, 0.0),
            (1, 3.141592653589793, 5.235987755982988, 0.0),
        ]
    );
}

#[test]
fn treats_negative_values_as_zero() {
    assert_eq!(
        arcs(Pie::new().descending(), [1.0, 0.0, -1.0]),
        [
            (0, 0.000000000000000, 6.283185307179586, 0.0),
            (1, 6.283185307179586, 6.283185307179586, 0.0),
            (2, 6.283185307179586, 6.283185307179586, 0.0),
        ]
    );
}

#[test]
fn treats_nan_values_as_zero() {
    assert_eq!(
        arcs(Pie::new().descending(), [1.0, NAN, NAN]),
        [
            (0, 0.000000000000000, 6.283185307179586, 0.0),
            (1, 6.283185307179586, 6.283185307179586, 0.0),
            (2, 6.283185307179586, 6.283185307179586, 0.0),
        ]
    );
}

#[test]
fn puts_everything_at_the_start_angle_when_the_sum_is_zero() {
    assert_eq!(
        arcs(Pie::new().descending(), [0.0, 0.0]),
        [(0, 0.0, 0.0, 0.0), (1, 0.0, 0.0, 0.0)]
    );
    assert_eq!(
        arcs(Pie::new().descending().start_angle(1.0), [0.0, 0.0]),
        [(0, 1.0, 1.0, 0.0), (1, 1.0, 1.0, 0.0)]
    );
}

#[test]
fn restricts_the_span_to_tau() {
    let pie = |start, end| Pie::new().descending().start_angle(start).end_angle(end);
    assert_eq!(
        arcs(pie(0.0, 7.0), [1.0, 2.0]),
        [
            (1, 4.1887902047863905, 6.283185307179586, 0.0),
            (0, 0.000000000000000, 4.1887902047863905, 0.0),
        ]
    );
    assert_eq!(
        arcs(pie(7.0, 0.0), [1.0, 2.0]),
        [
            (1, 2.8112097952136095, 0.7168146928204142, 0.0),
            (0, 7.000000000000000, 2.8112097952136095, 0.0),
        ]
    );
    assert_eq!(
        arcs(pie(1.0, 8.0), [1.0, 2.0]),
        [
            (1, 5.1887902047863905, 7.283185307179586, 0.0),
            (0, 1.000000000000000, 5.1887902047863905, 0.0),
        ]
    );
    assert_eq!(
        arcs(pie(8.0, 1.0), [1.0, 2.0]),
        [
            (1, 3.8112097952136095, 1.7168146928204142, 0.0),
            (0, 8.000000000000000, 3.8112097952136095, 0.0),
        ]
    );
}

#[test]
fn start_angle_observes_the_specified_start_angle() {
    assert_eq!(
        arcs(Pie::new().descending().start_angle(PI), [1.0, 2.0, 3.0]),
        [
            (2, 5.759586531581287, 6.283185307179586, 0.0),
            (1, 4.712388980384690, 5.759586531581287, 0.0),
            (0, 3.141592653589793, 4.712388980384690, 0.0),
        ]
    );
}

#[test]
fn end_angle_observes_the_specified_end_angle() {
    assert_eq!(
        arcs(Pie::new().descending().end_angle(PI), [1.0, 2.0, 3.0]),
        [
            (2, 2.617993877991494, 3.1415926535897927, 0.0),
            (1, 1.5707963267948966, 2.617993877991494, 0.0),
            (0, 0.000000000000000, 1.5707963267948966, 0.0),
        ]
    );
}

#[test]
fn pad_angle_observes_the_specified_pad_angle() {
    assert_eq!(
        arcs(Pie::new().descending().pad_angle(0.1), [1.0, 2.0, 3.0]),
        [
            (2, 5.185987755982988, 6.283185307179585, 0.1),
            (1, 3.0915926535897933, 5.185987755982988, 0.1),
            (0, 0.000000000000000, 3.0915926535897933, 0.1),
        ]
    );
}

#[test]
fn restricts_the_pad_angle_to_the_span_divided_by_the_number_of_values() {
    let pie = |end| {
        Pie::new()
            .descending()
            .end_angle(end)
            .pad_angle(f64::INFINITY)
    };
    assert_eq!(
        arcs(pie(PI), [1.0, 2.0, 3.0]),
        [
            (2, 2.0943951023931953, 3.141592653589793, 1.0471975511965976),
            (
                1,
                1.0471975511965976,
                2.0943951023931953,
                1.0471975511965976
            ),
            (0, 0.000000000000000, 1.0471975511965976, 1.0471975511965976),
        ]
    );
    assert_eq!(
        arcs(pie(-PI), [1.0, 2.0, 3.0]),
        [
            (
                2,
                -2.0943951023931953,
                -3.141592653589793,
                1.0471975511965976
            ),
            (
                1,
                -1.0471975511965976,
                -2.0943951023931953,
                1.0471975511965976
            ),
            (
                0,
                0.000000000000000,
                -1.0471975511965976,
                1.0471975511965976
            ),
        ]
    );
}

// d3's `sort(null)`, which has no test upstream. The angles are those of d3's ascending test.
#[test]
fn keeps_the_input_order_unless_told_otherwise() {
    assert_eq!(
        arcs(Pie::new(), [1.0, 2.0, 3.0]),
        [
            (0, 0.000000000000000, 1.0471975511965976, 0.0),
            (1, 1.0471975511965976, 3.141592653589793, 0.0),
            (2, 3.141592653589793, 6.283185307179586, 0.0),
        ]
    );
}
