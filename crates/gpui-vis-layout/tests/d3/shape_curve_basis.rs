//! Ported from d3-shape v3.2.1 `test/curve/basis-test.js`, `basisOpen-test.js` and `basisClosed-test.js`.
//!
//! Skipped: nothing.

use gpui_vis_layout::shape::{Curve, area, line};

use crate::support::assert_path;

#[test]
fn line_basis_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::Basis)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 1.0)], Curve::Basis), "M0,1Z");
    assert_path(&line([(0.0, 1.0), (1.0, 3.0)], Curve::Basis), "M0,1L1,3");
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], Curve::Basis),
        "M0,1L0.166667,1.333333C0.333333,1.666667,0.666667,2.333333,1,2.333333C1.333333,2.333333,1.666667,1.666667,1.833333,1.333333L2,1",
    );
}

#[test]
fn area_basis_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::Basis)
            .elements()
            .is_empty()
    );
    assert_path(&area([(0.0, 1.0)], 0.0, Curve::Basis), "M0,1L0,0Z");
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0)], 0.0, Curve::Basis),
        "M0,1L1,3L1,0L0,0Z",
    );
    assert_path(
        &area([(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)], 0.0, Curve::Basis),
        "M0,1L0.166667,1.333333C0.333333,1.666667,0.666667,2.333333,1,2.333333C1.333333,2.333333,1.666667,1.666667,1.833333,1.333333L2,1L2,0L1.833333,0C1.666667,0,1.333333,0,1,0C0.666667,0,0.333333,0,0.166667,0L0,0Z",
    );
}

#[test]
fn line_basis_open_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::BasisOpen)
            .elements()
            .is_empty()
    );
    assert!(line([(0.0, 0.0)], Curve::BasisOpen).elements().is_empty());
    assert!(
        line([(0.0, 0.0), (0.0, 10.0)], Curve::BasisOpen)
            .elements()
            .is_empty()
    );
    assert_path(
        &line([(0.0, 0.0), (0.0, 10.0), (10.0, 10.0)], Curve::BasisOpen),
        "M1.666667,8.333333Z",
    );
    assert_path(
        &line(
            [(0.0, 0.0), (0.0, 10.0), (10.0, 10.0), (10.0, 0.0)],
            Curve::BasisOpen,
        ),
        "M1.666667,8.333333C3.333333,10,6.666667,10,8.333333,8.333333",
    );
    assert_path(
        &line(
            [
                (0.0, 0.0),
                (0.0, 10.0),
                (10.0, 10.0),
                (10.0, 0.0),
                (0.0, 0.0),
            ],
            Curve::BasisOpen,
        ),
        "M1.666667,8.333333C3.333333,10,6.666667,10,8.333333,8.333333C10,6.666667,10,3.333333,8.333333,1.666667",
    );
}

#[test]
fn area_basis_open_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::BasisOpen)
            .elements()
            .is_empty()
    );
    assert!(
        area([(0.0, 1.0)], 0.0, Curve::BasisOpen)
            .elements()
            .is_empty()
    );
    assert!(
        area([(0.0, 1.0), (1.0, 3.0)], 0.0, Curve::BasisOpen)
            .elements()
            .is_empty()
    );
    assert_path(
        &area(
            [(0.0, 0.0), (0.0, 10.0), (10.0, 10.0)],
            0.0,
            Curve::BasisOpen,
        ),
        "M1.666667,8.333333L1.666667,0Z",
    );
    assert_path(
        &area(
            [(0.0, 0.0), (0.0, 10.0), (10.0, 10.0), (10.0, 0.0)],
            0.0,
            Curve::BasisOpen,
        ),
        "M1.666667,8.333333C3.333333,10,6.666667,10,8.333333,8.333333L8.333333,0C6.666667,0,3.333333,0,1.666667,0Z",
    );
    assert_path(
        &area(
            [
                (0.0, 0.0),
                (0.0, 10.0),
                (10.0, 10.0),
                (10.0, 0.0),
                (0.0, 0.0),
            ],
            0.0,
            Curve::BasisOpen,
        ),
        "M1.666667,8.333333C3.333333,10,6.666667,10,8.333333,8.333333C10,6.666667,10,3.333333,8.333333,1.666667L8.333333,0C10,0,10,0,8.333333,0C6.666667,0,3.333333,0,1.666667,0Z",
    );
}

#[test]
fn line_basis_closed_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::BasisClosed)
            .elements()
            .is_empty()
    );
    assert_path(&line([(0.0, 0.0)], Curve::BasisClosed), "M0,0Z");
    assert_path(
        &line([(0.0, 0.0), (0.0, 10.0)], Curve::BasisClosed),
        "M0,6.666667L0,3.333333Z",
    );
    assert_path(
        &line([(0.0, 0.0), (0.0, 10.0), (10.0, 10.0)], Curve::BasisClosed),
        "M1.666667,8.333333C3.333333,10,6.666667,10,6.666667,8.333333C6.666667,6.666667,3.333333,3.333333,1.666667,3.333333C0,3.333333,0,6.666667,1.666667,8.333333",
    );
    assert_path(
        &line(
            [(0.0, 0.0), (0.0, 10.0), (10.0, 10.0), (10.0, 0.0)],
            Curve::BasisClosed,
        ),
        "M1.666667,8.333333C3.333333,10,6.666667,10,8.333333,8.333333C10,6.666667,10,3.333333,8.333333,1.666667C6.666667,0,3.333333,0,1.666667,1.666667C0,3.333333,0,6.666667,1.666667,8.333333",
    );
    assert_path(
        &line(
            [
                (0.0, 0.0),
                (0.0, 10.0),
                (10.0, 10.0),
                (10.0, 0.0),
                (0.0, 0.0),
            ],
            Curve::BasisClosed,
        ),
        "M1.666667,8.333333C3.333333,10,6.666667,10,8.333333,8.333333C10,6.666667,10,3.333333,8.333333,1.666667C6.666667,0,3.333333,0,1.666667,0C0,0,0,0,0,1.666667C0,3.333333,0,6.666667,1.666667,8.333333",
    );
}
