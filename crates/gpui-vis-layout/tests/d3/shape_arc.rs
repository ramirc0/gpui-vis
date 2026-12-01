//! Ported from d3-shape v3.2.1 `test/arc-test.js`.
//!
//! Skipped: accessor and context tests. A `Sector` holds numbers. The paths are
//! compared as outlines, because kurbo writes an arc as cubics.

use std::f64::consts::PI;

use gpui_vis_layout::shape::Sector;

use crate::support::{assert_close, assert_outline};

#[test]
fn centroid_computes_the_midpoint_of_the_center_line_of_the_arc() {
    let centroid = |inner, outer, end| Sector::new(inner, outer, 0.0, end).centroid();
    let cases = [
        (centroid(0.0, 100.0, PI), (50.0, 0.0)),
        (centroid(0.0, 100.0, PI / 2.0), (35.355339, -35.355339)),
        (centroid(50.0, 100.0, -PI), (-75.0, 0.0)),
        (centroid(50.0, 100.0, -PI / 2.0), (-53.033009, -53.033009)),
    ];
    for (actual, expected) in cases {
        assert_close(actual.x, expected.0);
        assert_close(actual.y, expected.1);
    }
}

#[test]
fn zero_radii_render_a_point() {
    assert_outline(&Sector::new(0.0, 0.0, 0.0, 2.0 * PI).path(), "M0,0Z");
    assert_outline(&Sector::new(0.0, 0.0, 0.0, 0.0).path(), "M0,0Z");
}

#[test]
fn a_negative_angle_span_proceeds_anticlockwise() {
    assert_outline(
        &Sector::new(0.0, 100.0, 0.0, -PI / 2.0).path(),
        "M0,-100A100,100,0,0,0,-100,0L0,0Z",
    );
}

#[test]
fn renders_a_clockwise_circle_if_the_span_is_at_least_tau() {
    let circle = |start, end| Sector::new(0.0, 100.0, start, end).path();
    let from_top = "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100Z";
    let from_bottom = "M0,100A100,100,0,1,1,0,-100A100,100,0,1,1,0,100Z";
    assert_outline(&circle(0.0, 2.0 * PI), from_top);
    assert_outline(&circle(0.0, 3.0 * PI), from_top);
    assert_outline(&circle(-2.0 * PI, 0.0), from_top);
    assert_outline(&circle(-PI, PI), from_bottom);
    assert_outline(&circle(-3.0 * PI, 0.0), from_bottom);
}

#[test]
fn renders_an_anticlockwise_circle_if_the_span_is_at_most_minus_tau() {
    let circle = |start, end| Sector::new(0.0, 100.0, start, end).path();
    let from_top = "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100Z";
    let from_bottom = "M0,100A100,100,0,1,0,0,-100A100,100,0,1,0,0,100Z";
    assert_outline(&circle(0.0, -2.0 * PI), from_top);
    assert_outline(&circle(0.0, -3.0 * PI), from_top);
    assert_outline(&circle(2.0 * PI, 0.0), from_top);
    assert_outline(&circle(PI, -PI), from_bottom);
    assert_outline(&circle(3.0 * PI, 0.0), from_bottom);
}

// The outer ring starts and ends at the start angle. The inner ring starts and ends at the end angle.
#[test]
fn renders_a_clockwise_annulus_if_the_span_is_at_least_tau() {
    let annulus = |start, end| Sector::new(50.0, 100.0, start, end).path();
    assert_outline(
        &annulus(0.0, 2.0 * PI),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100M0,-50A50,50,0,1,0,0,50A50,50,0,1,0,0,-50Z",
    );
    assert_outline(
        &annulus(0.0, 3.0 * PI),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100M0,50A50,50,0,1,0,0,-50A50,50,0,1,0,0,50Z",
    );
    assert_outline(
        &annulus(-2.0 * PI, 0.0),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100M0,-50A50,50,0,1,0,0,50A50,50,0,1,0,0,-50Z",
    );
    assert_outline(
        &annulus(-PI, PI),
        "M0,100A100,100,0,1,1,0,-100A100,100,0,1,1,0,100M0,50A50,50,0,1,0,0,-50A50,50,0,1,0,0,50Z",
    );
    assert_outline(
        &annulus(-3.0 * PI, 0.0),
        "M0,100A100,100,0,1,1,0,-100A100,100,0,1,1,0,100M0,-50A50,50,0,1,0,0,50A50,50,0,1,0,0,-50Z",
    );
}

#[test]
fn renders_an_anticlockwise_annulus_if_the_span_is_at_most_minus_tau() {
    let annulus = |start, end| Sector::new(50.0, 100.0, start, end).path();
    assert_outline(
        &annulus(0.0, -2.0 * PI),
        "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100M0,-50A50,50,0,1,1,0,50A50,50,0,1,1,0,-50Z",
    );
    assert_outline(
        &annulus(0.0, -3.0 * PI),
        "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100M0,50A50,50,0,1,1,0,-50A50,50,0,1,1,0,50Z",
    );
    assert_outline(
        &annulus(2.0 * PI, 0.0),
        "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100M0,-50A50,50,0,1,1,0,50A50,50,0,1,1,0,-50Z",
    );
    assert_outline(
        &annulus(PI, -PI),
        "M0,100A100,100,0,1,0,0,-100A100,100,0,1,0,0,100M0,50A50,50,0,1,1,0,-50A50,50,0,1,1,0,50Z",
    );
    assert_outline(
        &annulus(3.0 * PI, 0.0),
        "M0,100A100,100,0,1,0,0,-100A100,100,0,1,0,0,100M0,-50A50,50,0,1,1,0,50A50,50,0,1,1,0,-50Z",
    );
}

#[test]
fn renders_a_small_clockwise_sector() {
    let sector = |start, end| Sector::new(0.0, 100.0, start, end).path();
    assert_outline(&sector(0.0, PI / 2.0), "M0,-100A100,100,0,0,1,100,0L0,0Z");
    assert_outline(
        &sector(2.0 * PI, 5.0 * PI / 2.0),
        "M0,-100A100,100,0,0,1,100,0L0,0Z",
    );
    assert_outline(&sector(-PI, -PI / 2.0), "M0,100A100,100,0,0,1,-100,0L0,0Z");
}

#[test]
fn renders_a_small_anticlockwise_sector() {
    let sector = |start, end| Sector::new(0.0, 100.0, start, end).path();
    assert_outline(&sector(0.0, -PI / 2.0), "M0,-100A100,100,0,0,0,-100,0L0,0Z");
    assert_outline(
        &sector(-2.0 * PI, -5.0 * PI / 2.0),
        "M0,-100A100,100,0,0,0,-100,0L0,0Z",
    );
    assert_outline(&sector(PI, PI / 2.0), "M0,100A100,100,0,0,0,100,0L0,0Z");
}

#[test]
fn renders_a_large_clockwise_sector() {
    let sector = |start, end| Sector::new(0.0, 100.0, start, end).path();
    assert_outline(
        &sector(0.0, 3.0 * PI / 2.0),
        "M0,-100A100,100,0,1,1,-100,0L0,0Z",
    );
    assert_outline(
        &sector(2.0 * PI, 7.0 * PI / 2.0),
        "M0,-100A100,100,0,1,1,-100,0L0,0Z",
    );
    assert_outline(&sector(-PI, PI / 2.0), "M0,100A100,100,0,1,1,100,0L0,0Z");
}

#[test]
fn renders_a_large_anticlockwise_sector() {
    let sector = |start, end| Sector::new(0.0, 100.0, start, end).path();
    assert_outline(
        &sector(0.0, -3.0 * PI / 2.0),
        "M0,-100A100,100,0,1,0,100,0L0,0Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -7.0 * PI / 2.0),
        "M0,-100A100,100,0,1,0,100,0L0,0Z",
    );
    assert_outline(&sector(PI, -PI / 2.0), "M0,100A100,100,0,1,0,-100,0L0,0Z");
}

// The outer ring is clockwise. The inner ring is anticlockwise.
#[test]
fn renders_a_small_clockwise_annular_sector() {
    let sector = |start, end| Sector::new(50.0, 100.0, start, end).path();
    assert_outline(
        &sector(0.0, PI / 2.0),
        "M0,-100A100,100,0,0,1,100,0L50,0A50,50,0,0,0,0,-50Z",
    );
    assert_outline(
        &sector(2.0 * PI, 5.0 * PI / 2.0),
        "M0,-100A100,100,0,0,1,100,0L50,0A50,50,0,0,0,0,-50Z",
    );
    assert_outline(
        &sector(-PI, -PI / 2.0),
        "M0,100A100,100,0,0,1,-100,0L-50,0A50,50,0,0,0,0,50Z",
    );
}

#[test]
fn renders_a_small_anticlockwise_annular_sector() {
    let sector = |start, end| Sector::new(50.0, 100.0, start, end).path();
    assert_outline(
        &sector(0.0, -PI / 2.0),
        "M0,-100A100,100,0,0,0,-100,0L-50,0A50,50,0,0,1,0,-50Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -5.0 * PI / 2.0),
        "M0,-100A100,100,0,0,0,-100,0L-50,0A50,50,0,0,1,0,-50Z",
    );
    assert_outline(
        &sector(PI, PI / 2.0),
        "M0,100A100,100,0,0,0,100,0L50,0A50,50,0,0,1,0,50Z",
    );
}

#[test]
fn renders_a_large_clockwise_annular_sector() {
    let sector = |start, end| Sector::new(50.0, 100.0, start, end).path();
    assert_outline(
        &sector(0.0, 3.0 * PI / 2.0),
        "M0,-100A100,100,0,1,1,-100,0L-50,0A50,50,0,1,0,0,-50Z",
    );
    assert_outline(
        &sector(2.0 * PI, 7.0 * PI / 2.0),
        "M0,-100A100,100,0,1,1,-100,0L-50,0A50,50,0,1,0,0,-50Z",
    );
    assert_outline(
        &sector(-PI, PI / 2.0),
        "M0,100A100,100,0,1,1,100,0L50,0A50,50,0,1,0,0,50Z",
    );
}

#[test]
fn renders_a_large_anticlockwise_annular_sector() {
    let sector = |start, end| Sector::new(50.0, 100.0, start, end).path();
    assert_outline(
        &sector(0.0, -3.0 * PI / 2.0),
        "M0,-100A100,100,0,1,0,100,0L50,0A50,50,0,1,1,0,-50Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -7.0 * PI / 2.0),
        "M0,-100A100,100,0,1,0,100,0L50,0A50,50,0,1,1,0,-50Z",
    );
    assert_outline(
        &sector(PI, -PI / 2.0),
        "M0,100A100,100,0,1,0,-100,0L-50,0A50,50,0,1,1,0,50Z",
    );
}

#[test]
fn edge_case_with_the_end_angle_close_to_tau() {
    assert_outline(
        &Sector::new(55.0, 75.0, 0.0, 6.283179980513967).path(),
        "M0,-75A75,75,0,0,1,0,75A75,75,0,0,1,0,-75L0,-55A55,55,0,0,0,0,55A55,55,0,0,0,0,-55Z",
    );
}
