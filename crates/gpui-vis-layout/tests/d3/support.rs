//! Assertions shared by the ported tests.

use std::fs;
use std::path::Path;

use gpui_vis_layout::hierarchy::Hierarchy;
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

/// Parses path data made of `M`, `L`, `Q`, `A` and `Z`. `BezPath::from_svg` allows an arc an error of 0.1.
fn with_fine_arcs(data: &str) -> BezPath {
    let mut path = BezPath::new();
    let commands = data.split_inclusive(|c: char| c.is_ascii_uppercase());
    let mut letter = None;
    for chunk in commands {
        let (numbers, next) = match chunk.char_indices().last() {
            Some((at, c)) if c.is_ascii_uppercase() => (&chunk[..at], Some(c)),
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
            (Some('Q'), &[cx, cy, x, y]) => path.quad_to((cx, cy), (x, y)),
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
                    Some(fine) => {
                        path.extend(fine.append_iter(1e-9));
                        // The last cubic ends a rounding error away from the
                        // point as written. A curve back to the start of the
                        // path must meet it exactly.
                        if let Some(PathEl::CurveTo(.., end)) = path.elements_mut().last_mut() {
                            *end = arc.to;
                        }
                    }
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

/// Reads the rows of a comma-separated file in `data/`, without its header.
pub fn table(name: &str) -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/d3/data")
        .join(name);
    let text = fs::read_to_string(path).expect("the fixture exists");
    let row = |line: &str| line.split(',').map(String::from).collect();
    text.lines().skip(1).map(row).collect()
}

/// Nests rows of `(dotted id, value)`. A parent comes before its children.
fn nested<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>) -> Datum {
    let mut rows = rows.into_iter().map(|(id, value)| Datum {
        name: id.into(),
        value: value.parse().unwrap_or(0.0),
        children: Vec::new(),
    });
    let mut root = rows.next().expect("a root row");
    for datum in rows {
        let mut parent = &mut root;
        while parent.name.len() < datum.name.rfind('.').expect("a parent id") {
            parent = parent
                .children
                .iter_mut()
                .find(|child| datum.name.starts_with(&format!("{}.", child.name)))
                .expect("a parent comes before its children");
        }
        parent.children.push(datum);
    }
    root
}

/// The trees that `data/layouts.csv` covers: `flare.csv` and each case in `shapes.csv`.
pub const CASES: [&str; 7] = [
    "flare", "single", "pair", "chain", "uneven", "wide", "empty",
];

impl Datum {
    /// Returns the data of one of [`CASES`]. Each name is the full dotted id.
    pub fn case(name: &str) -> Self {
        if name == "flare" {
            let rows = table("flare.csv");
            return nested(rows.iter().map(|row| (&*row[0], &*row[1])));
        }
        let rows = table("shapes.csv");
        let rows = rows.iter().filter(|row| row[0] == name);
        nested(rows.map(|row| (&*row[1], &*row[2])))
    }

    /// Sums the values. Flare is also sorted as d3's flare tests sort it:
    /// larger values first, ties by id.
    pub fn hierarchy(&self) -> Hierarchy<&Datum> {
        let hierarchy = Hierarchy::new(self, |datum| &datum.children).sum(|datum| datum.value);
        if self.name != "flare" {
            return hierarchy;
        }
        hierarchy.sort(|a, b| {
            b.value()
                .total_cmp(&a.value())
                .then_with(|| a.data().name.cmp(&b.data().name))
        })
    }
}

/// Returns what d3 computes for one of [`CASES`], one row of numbers per node in index order.
pub fn expected<const N: usize>(case: &str, layout: &str) -> Vec<[f64; N]> {
    let number = |text: &String| text.parse().expect("a number");
    table("layouts.csv")
        .iter()
        .filter(|row| row[0] == case && row[1] == layout)
        .map(|row| std::array::from_fn(|at| number(&row[2 + at])))
        .collect()
}

impl Datum {
    /// Returns a datum without children.
    pub fn leaf(value: f64) -> Self {
        Self {
            value,
            ..Self::default()
        }
    }

    /// Returns a datum without a value of its own.
    pub fn branch(children: impl IntoIterator<Item = Datum>) -> Self {
        Self {
            children: children.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Returns a branch with one leaf per value.
    pub fn leaves(values: impl IntoIterator<Item = f64>) -> Self {
        Self::branch(values.into_iter().map(Self::leaf))
    }
}

/// Rounds to two decimals as d3's tests do, with `Math.round(x * 100) / 100`.
pub fn hundredths(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}
