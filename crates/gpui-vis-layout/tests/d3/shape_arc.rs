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

#[test]
fn a_corner_radius_keeps_a_point() {
    let point = |end| Sector::new(0.0, 0.0, 0.0, end).corner_radius(5.0).path();
    assert_outline(&point(2.0 * PI), "M0,0Z");
    assert_outline(&point(0.0), "M0,0Z");
}

#[test]
fn a_corner_radius_keeps_a_circle() {
    let circle = |start, end| {
        Sector::new(0.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    let clockwise = "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100Z";
    let clockwise_from_bottom = "M0,100A100,100,0,1,1,0,-100A100,100,0,1,1,0,100Z";
    assert_outline(&circle(0.0, 2.0 * PI), clockwise);
    assert_outline(&circle(0.0, 3.0 * PI), clockwise);
    assert_outline(&circle(-2.0 * PI, 0.0), clockwise);
    assert_outline(&circle(-PI, PI), clockwise_from_bottom);
    assert_outline(&circle(-3.0 * PI, 0.0), clockwise_from_bottom);
    let anticlockwise = "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100Z";
    let anticlockwise_from_bottom = "M0,100A100,100,0,1,0,0,-100A100,100,0,1,0,0,100Z";
    assert_outline(&circle(0.0, -2.0 * PI), anticlockwise);
    assert_outline(&circle(0.0, -3.0 * PI), anticlockwise);
    assert_outline(&circle(2.0 * PI, 0.0), anticlockwise);
    assert_outline(&circle(PI, -PI), anticlockwise_from_bottom);
    assert_outline(&circle(3.0 * PI, 0.0), anticlockwise_from_bottom);
}

#[test]
fn a_corner_radius_keeps_an_annulus() {
    let annulus = |start, end| {
        Sector::new(50.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &annulus(0.0, 2.0 * PI),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100M0,-50A50,50,0,1,0,0,50A50,50,0,1,0,0,-50Z",
    );
    assert_outline(
        &annulus(0.0, 3.0 * PI),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100M0,50A50,50,0,1,0,0,-50A50,50,0,1,0,0,50Z",
    );
    assert_outline(
        &annulus(-PI, PI),
        "M0,100A100,100,0,1,1,0,-100A100,100,0,1,1,0,100M0,50A50,50,0,1,0,0,-50A50,50,0,1,0,0,50Z",
    );
    assert_outline(
        &annulus(0.0, -2.0 * PI),
        "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100M0,-50A50,50,0,1,1,0,50A50,50,0,1,1,0,-50Z",
    );
    assert_outline(
        &annulus(0.0, -3.0 * PI),
        "M0,-100A100,100,0,1,0,0,100A100,100,0,1,0,0,-100M0,50A50,50,0,1,1,0,-50A50,50,0,1,1,0,50Z",
    );
    assert_outline(
        &annulus(PI, -PI),
        "M0,100A100,100,0,1,0,0,-100A100,100,0,1,0,0,100M0,50A50,50,0,1,1,0,-50A50,50,0,1,1,0,50Z",
    );
}

#[test]
fn rounds_a_small_clockwise_sector() {
    let sector = |start, end| {
        Sector::new(0.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,0,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(2.0 * PI, 5.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,0,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(-PI, -PI / 2.0),
        "M0,94.868330A5,5,0,0,1,-5.263158,99.861400A100,100,0,0,1,-99.861400,5.263158A5,5,0,0,1,-94.868330,0L0,0Z",
    );
}

#[test]
fn rounds_a_small_anticlockwise_sector() {
    let sector = |start, end| {
        Sector::new(0.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, -PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,0,0,-99.861400,-5.263158A5,5,0,0,0,-94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -5.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,0,0,-99.861400,-5.263158A5,5,0,0,0,-94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(PI, PI / 2.0),
        "M0,94.868330A5,5,0,0,0,5.263158,99.861400A100,100,0,0,0,99.861400,5.263158A5,5,0,0,0,94.868330,0L0,0Z",
    );
}

#[test]
fn rounds_a_large_clockwise_sector() {
    let sector = |start, end| {
        Sector::new(0.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, 3.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,1,1,-99.861400,5.263158A5,5,0,0,1,-94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(2.0 * PI, 7.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,1,1,-99.861400,5.263158A5,5,0,0,1,-94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(-PI, PI / 2.0),
        "M0,94.868330A5,5,0,0,1,-5.263158,99.861400A100,100,0,1,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L0,0Z",
    );
}

#[test]
fn rounds_a_large_anticlockwise_sector() {
    let sector = |start, end| {
        Sector::new(0.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, -3.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,1,0,99.861400,5.263158A5,5,0,0,0,94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -7.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,1,0,99.861400,5.263158A5,5,0,0,0,94.868330,0L0,0Z",
    );
    assert_outline(
        &sector(PI, -PI / 2.0),
        "M0,94.868330A5,5,0,0,0,5.263158,99.861400A100,100,0,1,0,-99.861400,-5.263158A5,5,0,0,0,-94.868330,0L0,0Z",
    );
}

#[test]
fn rounds_a_small_clockwise_annular_sector() {
    let sector = |start, end| {
        Sector::new(50.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,0,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L54.772256,0A5,5,0,0,1,49.792960,-4.545455A50,50,0,0,0,4.545455,-49.792960A5,5,0,0,1,0,-54.772256Z",
    );
    assert_outline(
        &sector(2.0 * PI, 5.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,0,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L54.772256,0A5,5,0,0,1,49.792960,-4.545455A50,50,0,0,0,4.545455,-49.792960A5,5,0,0,1,0,-54.772256Z",
    );
    assert_outline(
        &sector(-PI, -PI / 2.0),
        "M0,94.868330A5,5,0,0,1,-5.263158,99.861400A100,100,0,0,1,-99.861400,5.263158A5,5,0,0,1,-94.868330,0L-54.772256,0A5,5,0,0,1,-49.792960,4.545455A50,50,0,0,0,-4.545455,49.792960A5,5,0,0,1,0,54.772256Z",
    );
}

#[test]
fn rounds_a_small_anticlockwise_annular_sector() {
    let sector = |start, end| {
        Sector::new(50.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, -PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,0,0,-99.861400,-5.263158A5,5,0,0,0,-94.868330,0L-54.772256,0A5,5,0,0,0,-49.792960,-4.545455A50,50,0,0,1,-4.545455,-49.792960A5,5,0,0,0,0,-54.772256Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -5.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,0,0,-99.861400,-5.263158A5,5,0,0,0,-94.868330,0L-54.772256,0A5,5,0,0,0,-49.792960,-4.545455A50,50,0,0,1,-4.545455,-49.792960A5,5,0,0,0,0,-54.772256Z",
    );
    assert_outline(
        &sector(PI, PI / 2.0),
        "M0,94.868330A5,5,0,0,0,5.263158,99.861400A100,100,0,0,0,99.861400,5.263158A5,5,0,0,0,94.868330,0L54.772256,0A5,5,0,0,0,49.792960,4.545455A50,50,0,0,1,4.545455,49.792960A5,5,0,0,0,0,54.772256Z",
    );
}

#[test]
fn rounds_a_large_clockwise_annular_sector() {
    let sector = |start, end| {
        Sector::new(50.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, 3.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,1,1,-99.861400,5.263158A5,5,0,0,1,-94.868330,0L-54.772256,0A5,5,0,0,1,-49.792960,4.545455A50,50,0,1,0,4.545455,-49.792960A5,5,0,0,1,0,-54.772256Z",
    );
    assert_outline(
        &sector(2.0 * PI, 7.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,1,1,-99.861400,5.263158A5,5,0,0,1,-94.868330,0L-54.772256,0A5,5,0,0,1,-49.792960,4.545455A50,50,0,1,0,4.545455,-49.792960A5,5,0,0,1,0,-54.772256Z",
    );
    assert_outline(
        &sector(-PI, PI / 2.0),
        "M0,94.868330A5,5,0,0,1,-5.263158,99.861400A100,100,0,1,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L54.772256,0A5,5,0,0,1,49.792960,-4.545455A50,50,0,1,0,-4.545455,49.792960A5,5,0,0,1,0,54.772256Z",
    );
}

#[test]
fn rounds_a_large_anticlockwise_annular_sector() {
    let sector = |start, end| {
        Sector::new(50.0, 100.0, start, end)
            .corner_radius(5.0)
            .path()
    };
    assert_outline(
        &sector(0.0, -3.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,1,0,99.861400,5.263158A5,5,0,0,0,94.868330,0L54.772256,0A5,5,0,0,0,49.792960,4.545455A50,50,0,1,1,-4.545455,-49.792960A5,5,0,0,0,0,-54.772256Z",
    );
    assert_outline(
        &sector(-2.0 * PI, -7.0 * PI / 2.0),
        "M0,-94.868330A5,5,0,0,0,-5.263158,-99.861400A100,100,0,1,0,99.861400,5.263158A5,5,0,0,0,94.868330,0L54.772256,0A5,5,0,0,0,49.792960,4.545455A50,50,0,1,1,-4.545455,-49.792960A5,5,0,0,0,0,-54.772256Z",
    );
    assert_outline(
        &sector(PI, -PI / 2.0),
        "M0,94.868330A5,5,0,0,0,5.263158,99.861400A100,100,0,1,0,-99.861400,-5.263158A5,5,0,0,0,-94.868330,0L-54.772256,0A5,5,0,0,0,-49.792960,-4.545455A50,50,0,1,1,4.545455,49.792960A5,5,0,0,0,0,54.772256Z",
    );
}

#[test]
fn restricts_the_corner_radius_to_half_the_ring_width() {
    let sector = |inner, outer| {
        Sector::new(inner, outer, 0.0, PI / 2.0)
            .corner_radius(f64::INFINITY)
            .path()
    };
    let expected = "M0,-94.868330A5,5,0,0,1,5.263158,-99.861400A100,100,0,0,1,99.861400,-5.263158A5,5,0,0,1,94.868330,0L94.868330,0A5,5,0,0,1,89.875260,-4.736842A90,90,0,0,0,4.736842,-89.875260A5,5,0,0,1,0,-94.868330Z";
    assert_outline(&sector(90.0, 100.0), expected);
    assert_outline(&sector(100.0, 90.0), expected);
}

#[test]
fn merges_adjacent_corners_when_the_corner_radius_is_relatively_large() {
    let sector = |inner, outer| {
        Sector::new(inner, outer, 0.0, PI / 2.0)
            .corner_radius(f64::INFINITY)
            .path()
    };
    let expected = "M0,-41.421356A41.421356,41.421356,0,1,1,41.421356,0L24.142136,0A24.142136,24.142136,0,0,1,0,-24.142136Z";
    assert_outline(&sector(10.0, 100.0), expected);
    assert_outline(&sector(100.0, 10.0), expected);
}

#[test]
fn does_not_pad_a_point_a_circle_or_an_annulus() {
    let padded = |inner, outer| {
        Sector::new(inner, outer, 0.0, 2.0 * PI)
            .pad_angle(0.1)
            .path()
    };
    assert_outline(&padded(0.0, 0.0), "M0,0Z");
    assert_outline(
        &padded(0.0, 100.0),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100Z",
    );
    assert_outline(
        &padded(50.0, 100.0),
        "M0,-100A100,100,0,1,1,0,100A100,100,0,1,1,0,-100M0,-50A50,50,0,1,0,0,50A50,50,0,1,0,0,-50Z",
    );
}

#[test]
fn pads_the_outside_of_a_circular_sector() {
    assert_outline(
        &Sector::new(0.0, 100.0, 0.0, PI / 2.0).pad_angle(0.1).path(),
        "M4.997917,-99.875026A100,100,0,0,1,99.875026,-4.997917L0,0Z",
    );
}

#[test]
fn pads_an_annular_sector() {
    assert_outline(
        &Sector::new(50.0, 100.0, 0.0, PI / 2.0)
            .pad_angle(0.1)
            .path(),
        "M5.587841,-99.843758A100,100,0,0,1,99.843758,-5.587841L49.686779,-5.587841A50,50,0,0,0,5.587841,-49.686779Z",
    );
}

#[test]
fn padding_may_collapse_the_inside_of_an_annular_sector() {
    assert_outline(
        &Sector::new(10.0, 100.0, 0.0, PI / 2.0)
            .pad_angle(0.2)
            .path(),
        "M10.033134,-99.495408A100,100,0,0,1,99.495408,-10.033134L7.071068,-7.071068Z",
    );
}

#[test]
fn rounds_and_pads_a_circular_sector() {
    assert_outline(
        &Sector::new(0.0, 100.0, 0.0, PI / 2.0)
            .pad_angle(0.1)
            .corner_radius(10.0)
            .path(),
        "M4.470273,-89.330939A10,10,0,0,1,16.064195,-98.701275A100,100,0,0,1,98.701275,-16.064195A10,10,0,0,1,89.330939,-4.470273L0,0Z",
    );
}

#[test]
fn rounds_and_pads_an_annular_sector() {
    assert_outline(
        &Sector::new(50.0, 100.0, 0.0, PI / 2.0)
            .pad_angle(0.1)
            .corner_radius(10.0)
            .path(),
        "M5.587841,-88.639829A10,10,0,0,1,17.319823,-98.488698A100,100,0,0,1,98.488698,-17.319823A10,10,0,0,1,88.639829,-5.587841L57.939790,-5.587841A10,10,0,0,1,48.283158,-12.989867A50,50,0,0,0,12.989867,-48.283158A10,10,0,0,1,5.587841,-57.939790Z",
    );
}

#[test]
fn rounds_and_pads_a_collapsed_annular_sector() {
    assert_outline(
        &Sector::new(10.0, 100.0, 0.0, PI / 2.0)
            .pad_angle(0.2)
            .corner_radius(10.0)
            .path(),
        "M9.669396,-88.145811A10,10,0,0,1,21.849183,-97.583878A100,100,0,0,1,97.583878,-21.849183A10,10,0,0,1,88.145811,-9.669396L7.071068,-7.071068Z",
    );
}

#[test]
fn handles_a_very_small_arc_with_rounded_corners() {
    assert_outline(
        &Sector::new(15.0, 24.0, 1.2 - 1e-8, 1.2)
            .corner_radius(4.0)
            .path(),
        "M22.369,-8.697L13.981,-5.435Z",
    );
}
