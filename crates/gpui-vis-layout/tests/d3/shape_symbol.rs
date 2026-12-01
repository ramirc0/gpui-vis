//! Ported from d3-shape v3.2.1 `test/symbol-test.js` and `test/symbols-test.js`.
//!
//! Skipped: accessor and context tests. A `Symbol` is an enum, and its path
//! takes a center and an area. d3 draws about the origin. The circle is
//! compared as an outline, because kurbo writes an arc as cubics.

use std::f64::consts::PI;

use gpui_vis_layout::{
    kurbo::{Point, Shape},
    shape::Symbol,
};

use crate::support::{assert_close, assert_outline, assert_path};

#[track_caller]
fn assert_symbol(symbol: Symbol, area: f64, expected: &str) {
    assert_path(&symbol.path(Point::ORIGIN, area), expected);
}

#[track_caller]
fn assert_fills(symbol: Symbol) {
    for area in [1.0, 240.0] {
        assert_close(symbol.path(Point::ORIGIN, area).area().abs(), area);
    }
}

#[test]
fn filled_is_the_array_of_symbols_to_fill() {
    assert_eq!(
        Symbol::FILLED,
        [
            Symbol::Circle,
            Symbol::Cross,
            Symbol::Diamond,
            Symbol::Square,
            Symbol::Star,
            Symbol::Triangle,
            Symbol::Wye,
        ]
    );
}

#[test]
fn stroked_is_the_array_of_symbols_to_stroke() {
    assert_eq!(
        Symbol::STROKED,
        [
            Symbol::Circle,
            Symbol::Plus,
            Symbol::Times,
            Symbol::Triangle2,
            Symbol::Asterisk,
            Symbol::Square2,
            Symbol::Diamond2,
        ]
    );
}

#[test]
fn circle_generates_the_expected_path() {
    let circle = |area| Symbol::Circle.path(Point::ORIGIN, area);
    assert_outline(&circle(0.0), "M0,0");
    assert_outline(&circle(PI), "M1,0A1,1,0,1,1,-1,0A1,1,0,1,1,1,0");
    assert_outline(&circle(4.0 * PI), "M2,0A2,2,0,1,1,-2,0A2,2,0,1,1,2,0");
    assert_outline(
        &circle(20.0),
        "M2.523133,0A2.523133,2.523133,0,1,1,-2.523133,0A2.523133,2.523133,0,1,1,2.523133,0",
    );
    assert_outline(
        &circle(64.0),
        "M4.513517,0A4.513517,4.513517,0,1,1,-4.513517,0A4.513517,4.513517,0,1,1,4.513517,0",
    );
}

#[test]
fn asterisk_generates_the_expected_path() {
    assert_symbol(Symbol::Asterisk, 0.0, "M0,0L0,0M0,0L0,0M0,0L0,0");
    assert_symbol(
        Symbol::Asterisk,
        20.0,
        "M0,2.705108L0,-2.705108M-2.342692,-1.352554L2.342692,1.352554M-2.342692,1.352554L2.342692,-1.352554",
    );
}

#[test]
fn cross_generates_a_polygon_with_the_specified_size() {
    assert_fills(Symbol::Cross);
}

#[test]
fn cross_generates_the_expected_path() {
    assert_symbol(
        Symbol::Cross,
        0.0,
        "M0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0Z",
    );
    assert_symbol(
        Symbol::Cross,
        20.0,
        "M-3,-1L-1,-1L-1,-3L1,-3L1,-1L3,-1L3,1L1,1L1,3L-1,3L-1,1L-3,1Z",
    );
}

#[test]
fn diamond_generates_a_polygon_with_the_specified_size() {
    assert_fills(Symbol::Diamond);
}

#[test]
fn diamond_generates_the_expected_path() {
    assert_symbol(Symbol::Diamond, 0.0, "M0,0L0,0L0,0L0,0Z");
    assert_symbol(
        Symbol::Diamond,
        10.0,
        "M0,-2.942831L1.699044,0L0,2.942831L-1.699044,0Z",
    );
}

#[test]
fn diamond2_generates_the_expected_path() {
    assert_symbol(Symbol::Diamond2, 0.0, "M0,0L0,0L0,0L0,0Z");
    assert_symbol(
        Symbol::Diamond2,
        20.0,
        "M0,-2.800675L2.800675,0L0,2.800675L-2.800675,0Z",
    );
}

#[test]
fn plus_generates_the_expected_path() {
    assert_symbol(Symbol::Plus, 0.0, "M0,0L0,0M0,0L0,0");
    assert_symbol(
        Symbol::Plus,
        20.0,
        "M-3.714814,0L3.714814,0M0,3.714814L0,-3.714814",
    );
}

#[test]
fn star_generates_a_polygon_with_the_specified_size() {
    assert_fills(Symbol::Star);
}

#[test]
fn star_generates_the_expected_path() {
    assert_symbol(
        Symbol::Star,
        0.0,
        "M0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0Z",
    );
    assert_symbol(
        Symbol::Star,
        10.0,
        "M0,-2.984649L0.670095,-0.922307L2.838570,-0.922307L1.084237,0.352290L1.754333,2.414632L0,1.140035L-1.754333,2.414632L-1.084237,0.352290L-2.838570,-0.922307L-0.670095,-0.922307Z",
    );
}

#[test]
fn square_generates_a_polygon_with_the_specified_size() {
    assert_fills(Symbol::Square);
}

#[test]
fn square_generates_the_expected_path() {
    assert_symbol(Symbol::Square, 0.0, "M0,0h0v0h0Z");
    assert_symbol(Symbol::Square, 4.0, "M-1,-1h2v2h-2Z");
    assert_symbol(Symbol::Square, 16.0, "M-2,-2h4v4h-4Z");
}

#[test]
fn square2_generates_the_expected_path() {
    assert_symbol(Symbol::Square2, 0.0, "M0,0L0,0L0,0L0,0Z");
    assert_symbol(
        Symbol::Square2,
        20.0,
        "M1.981603,1.981603L1.981603,-1.981603L-1.981603,-1.981603L-1.981603,1.981603Z",
    );
}

#[test]
fn triangle_generates_a_polygon_with_the_specified_size() {
    assert_fills(Symbol::Triangle);
}

#[test]
fn triangle_generates_the_expected_path() {
    assert_symbol(Symbol::Triangle, 0.0, "M0,0L0,0L0,0Z");
    assert_symbol(
        Symbol::Triangle,
        10.0,
        "M0,-2.774528L2.402811,1.387264L-2.402811,1.387264Z",
    );
}

#[test]
fn triangle2_generates_the_expected_path() {
    assert_symbol(Symbol::Triangle2, 0.0, "M0,0L0,0L0,0Z");
    assert_symbol(
        Symbol::Triangle2,
        20.0,
        "M0,-3.051786L2.642924,1.525893L-2.642924,1.525893Z",
    );
}

#[test]
fn wye_generates_a_polygon_with_the_specified_size() {
    assert_fills(Symbol::Wye);
}

#[test]
fn wye_generates_the_expected_path() {
    assert_symbol(Symbol::Wye, 0.0, "M0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0L0,0Z");
    assert_symbol(
        Symbol::Wye,
        10.0,
        "M0.853360,0.492688L0.853360,2.199408L-0.853360,2.199408L-0.853360,0.492688L-2.331423,-0.360672L-1.478063,-1.838735L0,-0.985375L1.478063,-1.838735L2.331423,-0.360672Z",
    );
}

#[test]
fn times_generates_the_expected_path() {
    assert_symbol(Symbol::Times, 0.0, "M0,0L0,0M0,0L0,0");
    assert_symbol(
        Symbol::Times,
        20.0,
        "M-2.647561,-2.647561L2.647561,2.647561M-2.647561,2.647561L2.647561,-2.647561",
    );
}
