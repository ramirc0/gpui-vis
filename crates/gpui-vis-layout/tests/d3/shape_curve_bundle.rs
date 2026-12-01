//! Ported from d3-shape v3.2.1 `test/curve/bundle-test.js`.
//!
//! Skipped: the default and coercion tests. `beta` has no default here. The last three tests are ours.

use gpui_vis_layout::shape::{Curve, line};

use crate::support::assert_path;

#[test]
fn line_bundle_beta_beta_uses_the_specified_beta() {
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::Bundle { beta: 0.5 },
        ),
        "M0,1L0.166667,1.222222C0.333333,1.444444,0.666667,1.888889,1,2C1.333333,2.111111,1.666667,1.888889,2,2C2.333333,2.111111,2.666667,2.555556,2.833333,2.777778L3,3",
    );
}

#[test]
fn a_beta_of_one_matches_the_basis_curve() {
    let points = [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)];
    assert_eq!(
        line(points, Curve::Bundle { beta: 1.0 }),
        line(points, Curve::Basis)
    );
}

#[test]
fn a_beta_of_zero_follows_the_chord() {
    let path = line(
        [(0.0, 0.0), (1.0, 5.0), (2.0, 0.0)],
        Curve::Bundle { beta: 0.0 },
    );
    assert_path(
        &path,
        "M0,0L0.166667,0C0.333333,0,0.666667,0,1,0C1.333333,0,1.666667,0,1.833333,0L2,0",
    );
}

#[test]
fn a_single_point_writes_nothing() {
    assert!(
        line([(0.0, 1.0)], Curve::Bundle { beta: 0.85 })
            .elements()
            .is_empty()
    );
}
