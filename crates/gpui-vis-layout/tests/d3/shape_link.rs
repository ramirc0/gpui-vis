//! Ported from d3-shape v3.2.1 `test/link-test.js`.
//!
//! Skipped: accessor and context tests. `link` takes two points and a `Link`.
//! A radial link takes points about the origin, mapped through `polar`. d3
//! takes angles and radii.

use std::f64::consts::PI;

use gpui_vis_layout::shape::{Curve, Link, line, link, polar};

use crate::support::assert_path;

const SOURCE: (f64, f64) = (0.0, 1.0);
const TARGET: (f64, f64) = (2.0, 3.0);

#[test]
fn returns_a_link_with_the_given_curve() {
    assert_path(&link(SOURCE, TARGET, Link::Line), "M0,1L2,3");
}

#[test]
fn horizontal_is_a_link_with_the_bump_x_curve() {
    assert_eq!(
        link(SOURCE, TARGET, Link::Horizontal),
        line([SOURCE, TARGET], Curve::BumpX)
    );
}

#[test]
fn vertical_is_a_link_with_the_bump_y_curve() {
    assert_eq!(
        link(SOURCE, TARGET, Link::Vertical),
        line([SOURCE, TARGET], Curve::BumpY)
    );
}

#[test]
fn radial_works_as_expected() {
    assert_path(
        &link(polar(0.0, 1.0), polar(PI / 2.0, 3.0), Link::Radial),
        "M0,-1C0,-2,2,0,3,0",
    );
}
