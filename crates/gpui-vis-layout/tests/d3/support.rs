//! Assertions shared by the ported tests.

use gpui_vis_layout::kurbo::{BezPath, PathEl, Point};

/// Asserts that `actual` matches the SVG path data `expected`, element by element, within 1e-6.
#[track_caller]
pub fn assert_path(actual: &BezPath, expected: &str) {
    let expected_path = BezPath::from_svg(expected).expect("valid SVG path data");
    let near = |a: Point, b: Point| (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6;
    let same = |a: &PathEl, b: &PathEl| match (*a, *b) {
        (PathEl::MoveTo(a), PathEl::MoveTo(b)) | (PathEl::LineTo(a), PathEl::LineTo(b)) => {
            near(a, b)
        }
        (PathEl::QuadTo(a1, a2), PathEl::QuadTo(b1, b2)) => near(a1, b1) && near(a2, b2),
        (PathEl::CurveTo(a1, a2, a3), PathEl::CurveTo(b1, b2, b3)) => {
            near(a1, b1) && near(a2, b2) && near(a3, b3)
        }
        (PathEl::ClosePath, PathEl::ClosePath) => true,
        _ => false,
    };
    let (ours, theirs) = (actual.elements(), expected_path.elements());
    assert!(
        ours.len() == theirs.len() && ours.iter().zip(theirs).all(|(a, b)| same(a, b)),
        "path {:?} does not match {expected:?}",
        actual.to_svg()
    );
}
