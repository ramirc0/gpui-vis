//! Ported from d3-zoom v3.0.1 `test/transform-test.js`.
//!
//! Skipped: `toString`. `applyX`, `applyY`, `invertX` and `invertY` are
//! tested through `apply` and `invert`. d3 leaves `rescaleX` and `rescaleY`
//! untested. The tests for them and for `scaled_about` are in `src/zoom.rs`.

use gpui_vis_layout::{kurbo::Point, zoom::Transform};

fn transform(scale: f64, x: f64, y: f64) -> Transform {
    Transform { scale, x, y }
}

#[test]
fn identity_contains_scale_1_and_x_y_0() {
    assert_eq!(Transform::IDENTITY, transform(1.0, 0.0, 0.0));
}

#[test]
fn scaled_returns_a_new_transform_scaled_with_k() {
    let scaled = Transform::IDENTITY.scaled(2.5);
    assert_eq!(scaled.scaled(2.0), transform(5.0, 0.0, 0.0));
}

#[test]
fn translated_returns_a_new_transform_translated_with_x_and_y() {
    let translated = Transform::IDENTITY.translated(2.0, 3.0);
    assert_eq!(translated.translated(-4.0, 4.0), transform(1.0, -2.0, 7.0));
    assert_eq!(
        translated.scaled(2.0).translated(-4.0, 4.0),
        transform(2.0, -6.0, 11.0)
    );
}

#[test]
fn apply_returns_the_transformation_of_the_point() {
    let moved = Transform::IDENTITY.translated(2.0, 3.0).scaled(2.0);
    assert_eq!(moved.apply((4.0, 5.0)), Point::new(10.0, 13.0));
}

#[test]
fn apply_transforms_each_coordinate_alone() {
    let across = Transform::IDENTITY.translated(2.0, 0.0).scaled(2.0);
    assert_eq!(across.apply((4.0, 0.0)).x, 10.0);
    let down = Transform::IDENTITY.translated(0.0, 3.0).scaled(2.0);
    assert_eq!(down.apply((0.0, 5.0)).y, 13.0);
}

#[test]
fn invert_returns_the_inverse_transformation_of_the_point() {
    let moved = Transform::IDENTITY.translated(2.0, 3.0).scaled(2.0);
    assert_eq!(moved.invert((4.0, 5.0)), Point::new(1.0, 1.0));
}

#[test]
fn invert_transforms_each_coordinate_alone() {
    let across = Transform::IDENTITY.translated(2.0, 0.0).scaled(2.0);
    assert_eq!(across.invert((4.0, 0.0)).x, 1.0);
    let down = Transform::IDENTITY.translated(0.0, 3.0).scaled(2.0);
    assert_eq!(down.invert((0.0, 5.0)).y, 1.0);
}
