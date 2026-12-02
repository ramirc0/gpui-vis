//! d3-chord v3.0.2 `test/ribbon-test.js` tests the accessors only, which the
//! port does not have.
//!
//! The expected paths are what d3 itself draws. `data/flows.mjs` writes them
//! to `data/ribbons.csv`, four per chord of each layout in `chord_chord.rs`.

use gpui_vis_layout::chord::Ribbon;
use gpui_vis_layout::kurbo::BezPath;

use crate::chord_chord::{MATRICES, layouts, matrix};
use crate::support::{assert_outline, table};

#[track_caller]
fn assert_ribbons(kind: &str, draw: impl Fn(&Ribbon) -> BezPath) {
    let rows = table("ribbons.csv");
    for name in MATRICES {
        for (layout, chord) in layouts() {
            let expected: Vec<String> = rows
                .iter()
                .filter(|row| row[0] == name && row[1] == layout && row[2] == kind)
                .map(|row| row[3..].join(","))
                .collect();
            let chords = chord.chords(&matrix(name));
            assert_eq!(chords.ribbons.len(), expected.len());
            for (ribbon, expected) in chords.ribbons.iter().zip(&expected) {
                assert_outline(&draw(ribbon), expected);
            }
        }
    }
}

#[test]
fn joins_two_arcs_with_curves_through_the_center() {
    assert_ribbons("ribbon", |ribbon| ribbon.path(240.0));
}

#[test]
fn a_pad_angle_narrows_both_ends() {
    assert_ribbons("padded", |ribbon| ribbon.padded(0.1).path(240.0));
}

#[test]
fn an_arrow_ends_in_a_point() {
    assert_ribbons("arrow", |ribbon| ribbon.arrow(240.0, 10.0));
}

#[test]
fn an_arrow_takes_a_head_radius_and_a_pad_angle() {
    assert_ribbons("long_arrow", |ribbon| {
        ribbon.padded(0.02).arrow(200.0, 30.0)
    });
}
