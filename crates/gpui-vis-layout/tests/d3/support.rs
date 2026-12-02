//! Assertions shared by the ported tests.

use gpui_vis_layout::kurbo::{self, Arc, BezPath, PathEl, Point, SvgArc, Vec2};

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

/// Asserts that `actual` is within 1e-6 of `expected`, as d3's `assertInDelta`.
#[track_caller]
pub fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{actual} should be within 1e-6 of {expected}"
    );
}

/// Asserts that `actual` traces the same outline as the SVG path data `expected`, within 1e-3.
///
/// Use it where the path holds arcs. kurbo turns an arc into as many cubics
/// as its tolerance asks for, so the elements cannot be compared one by one.
/// Each subpath is walked by length instead. d3's `assertPathEqual` rounds to
/// three decimals, which is the same tolerance.
#[track_caller]
pub fn assert_outline(actual: &BezPath, expected: &str) {
    let (ours, theirs) = (outlines(actual), outlines(&with_fine_arcs(expected)));
    let matches = ours.len() == theirs.len()
        && ours.iter().zip(&theirs).all(|(a, b)| {
            (0..=64).all(|step| {
                let (a, b) = (
                    along(a, f64::from(step) / 64.0),
                    along(b, f64::from(step) / 64.0),
                );
                (a - b).hypot() < 1e-3
            })
        });
    assert!(
        matches,
        "path {:?} does not trace {expected:?}",
        actual.to_svg()
    );
}

/// Parses path data made of `M`, `L`, `A` and `Z`. `BezPath::from_svg` allows an arc an error of 0.1.
fn with_fine_arcs(data: &str) -> BezPath {
    let mut path = BezPath::new();
    let commands = data.split_inclusive(|c: char| c.is_ascii_alphabetic());
    let mut letter = None;
    for chunk in commands {
        let (numbers, next) = match chunk.char_indices().last() {
            Some((at, c)) if c.is_ascii_alphabetic() => (&chunk[..at], Some(c)),
            _ => (chunk, None),
        };
        let numbers: Vec<f64> = numbers
            .split(',')
            .filter(|number| !number.is_empty())
            .map(|number| number.parse().expect("a number"))
            .collect();
        match (letter, &numbers[..]) {
            (None, []) => {}
            (Some('M'), &[x, y]) => path.move_to((x, y)),
            (Some('L'), &[x, y]) => path.line_to((x, y)),
            (Some('A'), &[rx, ry, turn, large, sweep, x, y]) => {
                let arc = SvgArc {
                    from: path.current_position().expect("an arc follows a point"),
                    to: Point::new(x, y),
                    radii: Vec2::new(rx, ry),
                    x_rotation: turn.to_radians(),
                    large_arc: large != 0.0,
                    sweep: sweep != 0.0,
                };
                match Arc::from_svg_arc(&arc) {
                    Some(arc) => path.extend(arc.append_iter(1e-9)),
                    None => path.line_to(arc.to),
                }
            }
            (Some('Z'), []) => path.close_path(),
            _ => panic!("unsupported path data {data:?}"),
        }
        letter = next;
    }
    if letter == Some('Z') {
        path.close_path();
    }
    path
}

/// Returns each subpath as a polyline. A closed one ends where it starts.
fn outlines(path: &BezPath) -> Vec<Vec<Point>> {
    let mut outlines: Vec<Vec<Point>> = Vec::new();
    kurbo::flatten(path, 1e-6, |element| match element {
        PathEl::MoveTo(point) => outlines.push(vec![point]),
        PathEl::LineTo(point) => outlines.last_mut().expect("a move first").push(point),
        PathEl::ClosePath => {
            let outline = outlines.last_mut().expect("a move first");
            outline.push(outline[0]);
        }
        _ => unreachable!("flattening leaves lines only"),
    });
    outlines
}

/// Returns the point at `fraction` of the polyline's length.
fn along(outline: &[Point], fraction: f64) -> Point {
    let length: f64 = outline
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).hypot())
        .sum();
    let mut left = fraction * length;
    for pair in outline.windows(2) {
        let step = (pair[1] - pair[0]).hypot();
        if left <= step && step > 0.0 {
            return pair[0].lerp(pair[1], left / step);
        }
        left -= step;
    }
    *outline.last().expect("an outline has a point")
}

/// A datum that owns its children, as the objects in d3-hierarchy's tests do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Datum {
    pub name: String,
    pub value: f64,
    pub children: Vec<Datum>,
}
