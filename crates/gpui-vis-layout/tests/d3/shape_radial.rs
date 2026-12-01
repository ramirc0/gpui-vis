//! Ported from d3-shape v3.2.1 `test/lineRadial-test.js` and `test/areaRadial-test.js`.
//!
//! Skipped: accessor, context and derived-line tests. A radial shape here is `line` or
//! `area_between` over points mapped through `polar`.

use gpui_vis_layout::shape::{Curve, area_between, line, polar};

use crate::support::assert_path;

const DATA: [(f64, f64); 3] = [(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)];

#[test]
fn line_radial_returns_a_default_radial_line_shape() {
    let points = DATA.map(|(angle, radius)| polar(angle, radius));
    assert_path(
        &line(points, Curve::Linear),
        "M0,-1L2.727892,1.248441L-3.784012,3.268218",
    );
}

#[test]
fn area_radial_returns_a_default_radial_area_shape() {
    let inner = DATA.map(|(angle, _)| polar(angle, 0.0));
    let outer = DATA.map(|(angle, radius)| polar(angle, radius));
    assert_path(
        &area_between(inner, outer, Curve::Linear),
        "M0,-1L2.727892,1.248441L-3.784012,3.268218L0,0L0,0L0,0Z",
    );
}
