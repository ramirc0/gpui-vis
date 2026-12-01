//! Ported from d3-shape v3.2.1 `test/curve/cardinal-test.js`, `cardinalOpen-test.js` and `cardinalClosed-test.js`.
//!
//! Skipped: the default and coercion tests. `tension` has no default here.

use gpui_vis_layout::shape::{Curve, area, line};

use crate::support::assert_path;

#[test]
fn line_cardinal_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::Cardinal { tension: 0.0 })
            .elements()
            .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::Cardinal { tension: 0.0 }),
        "M0,1Z",
    );
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0)], Curve::Cardinal { tension: 0.0 }),
        "M0,1L1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::Cardinal { tension: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,2,1,2,1",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::Cardinal { tension: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3,3,3,3",
    );
}

#[test]
fn line_cardinal_tension_tension_uses_the_specified_tension() {
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::Cardinal { tension: 0.5 },
        ),
        "M0,1C0,1,0.833333,3,1,3C1.166667,3,1.833333,1,2,1C2.166667,1,3,3,3,3",
    );
}

#[test]
fn area_cardinal_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::Cardinal { tension: 0.0 })
            .elements()
            .is_empty()
    );
    assert_path(
        &area([(0.0, 1.0)], 0.0, Curve::Cardinal { tension: 0.0 }),
        "M0,1L0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0)],
            0.0,
            Curve::Cardinal { tension: 0.0 },
        ),
        "M0,1L1,3L1,0L0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            0.0,
            Curve::Cardinal { tension: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,2,1,2,1L2,0C2,0,1.333333,0,1,0C0.666667,0,0,0,0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::Cardinal { tension: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3,3,3,3L3,0C3,0,2.333333,0,2,0C1.666667,0,1.333333,0,1,0C0.666667,0,0,0,0,0Z",
    );
}

#[test]
fn area_cardinal_tension_tension_uses_the_specified_tension() {
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::Cardinal { tension: 0.5 },
        ),
        "M0,1C0,1,0.833333,3,1,3C1.166667,3,1.833333,1,2,1C2.166667,1,3,3,3,3L3,0C3,0,2.166667,0,2,0C1.833333,0,1.166667,0,1,0C0.833333,0,0,0,0,0Z",
    );
}

#[test]
fn line_cardinal_open_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::CardinalOpen { tension: 0.0 })
            .elements()
            .is_empty()
    );
    assert!(
        line([(0.0, 1.0)], Curve::CardinalOpen { tension: 0.0 })
            .elements()
            .is_empty()
    );
    assert!(
        line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CardinalOpen { tension: 0.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CardinalOpen { tension: 0.0 },
        ),
        "M1,3Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CardinalOpen { tension: 0.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1",
    );
}

#[test]
fn line_cardinal_open_tension_tension_uses_the_specified_tension() {
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CardinalOpen { tension: 0.5 },
        ),
        "M1,3C1.166667,3,1.833333,1,2,1",
    );
}

#[test]
fn area_cardinal_open_generates_the_expected_path() {
    assert!(
        area(
            [] as [(f64, f64); 0],
            0.0,
            Curve::CardinalOpen { tension: 0.0 }
        )
        .elements()
        .is_empty()
    );
    assert!(
        area([(0.0, 1.0)], 0.0, Curve::CardinalOpen { tension: 0.0 })
            .elements()
            .is_empty()
    );
    assert!(
        area(
            [(0.0, 1.0), (1.0, 3.0)],
            0.0,
            Curve::CardinalOpen { tension: 0.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            0.0,
            Curve::CardinalOpen { tension: 0.0 },
        ),
        "M1,3L1,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::CardinalOpen { tension: 0.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1L2,0C1.666667,0,1.333333,0,1,0Z",
    );
}

#[test]
fn area_cardinal_open_tension_tension_uses_the_specified_tension() {
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::CardinalOpen { tension: 0.5 },
        ),
        "M1,3C1.166667,3,1.833333,1,2,1L2,0C1.833333,0,1.166667,0,1,0Z",
    );
}

#[test]
fn line_cardinal_closed_generates_the_expected_path() {
    assert!(
        line(
            [] as [(f64, f64); 0],
            Curve::CardinalClosed { tension: 0.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::CardinalClosed { tension: 0.0 }),
        "M0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CardinalClosed { tension: 0.0 },
        ),
        "M1,3L0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CardinalClosed { tension: 0.0 },
        ),
        "M1,3C1.333333,3,2.166667,1.333333,2,1C1.833333,0.666667,0.166667,0.666667,0,1C-0.166667,1.333333,0.666667,3,1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CardinalClosed { tension: 0.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3.333333,3,3,3C2.666667,3,0.333333,1,0,1C-0.333333,1,0.666667,3,1,3",
    );
}

#[test]
fn line_cardinal_closed_tension_tension_uses_the_specified_tension() {
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CardinalClosed { tension: 0.5 },
        ),
        "M1,3C1.166667,3,1.833333,1,2,1C2.166667,1,3.166667,3,3,3C2.833333,3,0.166667,1,0,1C-0.166667,1,0.833333,3,1,3",
    );
}

#[test]
fn area_cardinal_closed_generates_the_expected_path() {
    assert!(
        area(
            [] as [(f64, f64); 0],
            0.0,
            Curve::CardinalClosed { tension: 0.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &area([(0.0, 1.0)], 0.0, Curve::CardinalClosed { tension: 0.0 }),
        "M0,1ZM0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0)],
            0.0,
            Curve::CardinalClosed { tension: 0.0 },
        ),
        "M1,3L0,1ZM0,0L1,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            0.0,
            Curve::CardinalClosed { tension: 0.0 },
        ),
        "M1,3C1.333333,3,2.166667,1.333333,2,1C1.833333,0.666667,0.166667,0.666667,0,1C-0.166667,1.333333,0.666667,3,1,3M1,0C0.666667,0,-0.166667,0,0,0C0.166667,0,1.833333,0,2,0C2.166667,0,1.333333,0,1,0",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::CardinalClosed { tension: 0.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3.333333,3,3,3C2.666667,3,0.333333,1,0,1C-0.333333,1,0.666667,3,1,3M2,0C1.666667,0,1.333333,0,1,0C0.666667,0,-0.333333,0,0,0C0.333333,0,2.666667,0,3,0C3.333333,0,2.333333,0,2,0",
    );
}

#[test]
fn area_cardinal_closed_tension_tension_uses_the_specified_tension() {
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::CardinalClosed { tension: 0.5 },
        ),
        "M1,3C1.166667,3,1.833333,1,2,1C2.166667,1,3.166667,3,3,3C2.833333,3,0.166667,1,0,1C-0.166667,1,0.833333,3,1,3M2,0C1.833333,0,1.166667,0,1,0C0.833333,0,-0.166667,0,0,0C0.166667,0,2.833333,0,3,0C3.166667,0,2.166667,0,2,0",
    );
}
