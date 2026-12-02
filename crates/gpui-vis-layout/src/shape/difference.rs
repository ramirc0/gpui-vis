//! The regions between two lines, split by which line is on top.
//!
//! visx's `Threshold` clips one area by two others. GPUI clips to rectangles
//! only, so the regions are computed here instead.

use kurbo::{BezPath, Line, PathEl, Point};

use super::{Curve, line};

/// How far a flattened curve may stray from the curve, in pixels.
const TOLERANCE: f64 = 0.1;

/// The regions between two lines. Create it with [`difference`].
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Curve, difference};
///
/// let rising = [(0.0, 10.0), (10.0, 0.0)];
/// let level = [(0.0, 5.0), (10.0, 5.0)];
/// let regions = difference(rising, level, Curve::Linear);
/// assert_eq!(regions.below.to_svg(), "M0,10 L5,5 L0,5 Z");
/// assert_eq!(regions.above.to_svg(), "M5,5 L10,0 L10,5 Z");
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Difference {
    /// Where the first line is above the second on screen, at a smaller y.
    pub above: BezPath,
    /// Where the first line is below the second on screen, at a larger y.
    pub below: BezPath,
}

/// Returns the regions between the lines through `first` and `second`, split where the lines cross.
///
/// Fill the two regions in different colors to show which series leads. Both
/// lines are drawn with `curve`. They need not share x positions, and a
/// region covers only the x positions both lines cover. A point with a
/// non-finite coordinate is a gap. The x positions must not decrease. Curved
/// lines are followed to within a tenth of a pixel.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Curve, difference};
///
/// let actual = [(0.0, 40.0), (50.0, 20.0), (100.0, 60.0)];
/// let planned = [(0.0, 30.0), (100.0, 30.0)];
/// let regions = difference(actual, planned, Curve::Linear);
/// assert_eq!(regions.above.to_svg(), "M25,30 L50,20 L62.5,30 Z");
/// assert_eq!(
///     regions.below.to_svg(),
///     "M0,40 L25,30 L0,30 Z M62.5,30 L100,60 L100,30 Z"
/// );
/// ```
pub fn difference(
    first: impl IntoIterator<Item = impl Into<Point>>,
    second: impl IntoIterator<Item = impl Into<Point>>,
    curve: Curve,
) -> Difference {
    let (first, second) = (
        segments(&line(first, curve)),
        segments(&line(second, curve)),
    );
    let mut regions = Regions::default();
    let (mut i, mut j) = (0, 0);
    while i < first.len() && j < second.len() {
        let (a, b) = (first[i], second[j]);
        let (from, to) = (a.p0.x.max(b.p0.x), a.p1.x.min(b.p1.x));
        if from < to {
            let piece = Piece {
                first: Line::new((from, height(a, from)), (to, height(a, to))),
                second: Line::new((from, height(b, from)), (to, height(b, to))),
            };
            regions.add_split(piece);
        }
        if a.p1.x <= b.p1.x {
            i += 1;
        } else {
            j += 1;
        }
    }
    regions.close();
    regions.difference
}

/// Returns the straight pieces of `path`, each running left to right.
fn segments(path: &BezPath) -> Vec<Line> {
    let mut segments = Vec::new();
    let mut last = Point::ORIGIN;
    kurbo::flatten(path, TOLERANCE, |element| match element {
        PathEl::MoveTo(to) => last = to,
        PathEl::LineTo(to) => {
            segments.push(Line::new(last, to));
            last = to;
        }
        _ => {}
    });
    segments
}

/// Returns the y of `segment` at `x`, which lies within the segment and off its start if the segment is vertical.
fn height(segment: Line, x: f64) -> f64 {
    let along = (x - segment.p0.x) / (segment.p1.x - segment.p0.x);
    segment.p0.y + along * (segment.p1.y - segment.p0.y)
}

/// A stretch of x where each line is one straight piece.
#[derive(Clone, Copy)]
struct Piece {
    first: Line,
    second: Line,
}

/// A region that is still growing to the right: the first line's points and the second's.
struct Open {
    first: Vec<Point>,
    second: Vec<Point>,
    first_is_above: bool,
}

#[derive(Default)]
struct Regions {
    difference: Difference,
    open: Option<Open>,
}

impl Regions {
    /// Adds a piece, cut in two where its lines cross.
    fn add_split(&mut self, piece: Piece) {
        let Piece { first, second } = piece;
        let (start, end) = (first.p0.y - second.p0.y, first.p1.y - second.p1.y);
        if start * end < 0.0 {
            let along = start / (start - end);
            let crossing = first.p0.lerp(first.p1, along);
            self.add(Piece {
                first: Line::new(first.p0, crossing),
                second: Line::new(second.p0, crossing),
            });
            self.add(Piece {
                first: Line::new(crossing, first.p1),
                second: Line::new(crossing, second.p1),
            });
        } else {
            self.add(piece);
        }
    }

    /// Adds a piece whose lines do not cross, to the open region if it continues that one.
    fn add(&mut self, piece: Piece) {
        let Piece { first, second } = piece;
        let gap = (first.p0.y - second.p0.y) + (first.p1.y - second.p1.y);
        if gap == 0.0 {
            self.close();
            return;
        }
        let first_is_above = gap < 0.0;
        let continues = |open: &Open| {
            open.first_is_above == first_is_above
                && open.first.last().is_some_and(|last| last.x == first.p0.x)
        };
        if !self.open.as_ref().is_some_and(continues) {
            self.close();
        }
        let open = self.open.get_or_insert(Open {
            first: Vec::new(),
            second: Vec::new(),
            first_is_above,
        });
        open.first.extend([first.p0, first.p1]);
        open.second.extend([second.p0, second.p1]);
    }

    /// Ends the open region and writes its outline: along the first line, then back along the second.
    fn close(&mut self) {
        let Some(open) = self.open.take() else {
            return;
        };
        let mut outline: Vec<Point> = open.first;
        outline.extend(open.second.into_iter().rev());
        outline.dedup();
        if outline.last() == outline.first() {
            outline.pop();
        }
        // Where two pieces meet on a straight stretch, the shared point adds nothing.
        let count = outline.len();
        let turns = |index: &usize| {
            let (before, at) = (outline[(index + count - 1) % count], outline[*index]);
            (at - before).cross(outline[(index + 1) % count] - at) != 0.0
        };
        let outline: Vec<Point> = (0..count)
            .filter(turns)
            .map(|index| outline[index])
            .collect();
        let path = if open.first_is_above {
            &mut self.difference.above
        } else {
            &mut self.difference.below
        };
        if let Some((start, rest)) = outline.split_first() {
            path.move_to(*start);
            for point in rest {
                path.line_to(*point);
            }
            path.close_path();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_that_cross_once_give_one_region_on_each_side() {
        let regions = difference(
            [(0.0, 0.0), (10.0, 10.0)],
            [(0.0, 10.0), (10.0, 0.0)],
            Curve::Linear,
        );
        assert_eq!(regions.above.to_svg(), "M0,0 L5,5 L0,10 Z");
        assert_eq!(regions.below.to_svg(), "M5,5 L10,10 L10,0 Z");
    }

    #[test]
    fn lines_that_never_cross_give_one_region() {
        let regions = difference(
            [(0.0, 1.0), (5.0, 2.0), (10.0, 1.0)],
            [(0.0, 4.0), (10.0, 4.0)],
            Curve::Linear,
        );
        assert_eq!(regions.above.to_svg(), "M0,1 L5,2 L10,1 L10,4 L0,4 Z");
        assert!(regions.below.is_empty());
    }

    #[test]
    fn lines_that_touch_end_the_region_there() {
        let regions = difference(
            [(0.0, 0.0), (5.0, 4.0), (10.0, 0.0)],
            [(0.0, 4.0), (5.0, 4.0), (10.0, 4.0)],
            Curve::Linear,
        );
        assert_eq!(regions.above.to_svg(), "M0,0 L5,4 L10,0 L10,4 L0,4 Z");
    }

    #[test]
    fn a_region_covers_only_where_both_lines_are() {
        let regions = difference(
            [(0.0, 0.0), (10.0, 0.0)],
            [(4.0, 2.0), (6.0, 2.0), (20.0, 2.0)],
            Curve::Linear,
        );
        assert_eq!(regions.above.to_svg(), "M4,0 L10,0 L10,2 L4,2 Z");
    }

    #[test]
    fn a_gap_in_either_line_splits_the_region() {
        let regions = difference(
            [
                (0.0, 0.0),
                (2.0, 0.0),
                (f64::NAN, 0.0),
                (6.0, 0.0),
                (8.0, 0.0),
            ],
            [(0.0, 2.0), (8.0, 2.0)],
            Curve::Linear,
        );
        assert_eq!(
            regions.above.to_svg(),
            "M0,0 L2,0 L2,2 L0,2 Z M6,0 L8,0 L8,2 L6,2 Z"
        );
    }

    #[test]
    fn a_step_that_jumps_over_the_other_line_changes_sides() {
        let regions = difference(
            [(0.0, 0.0), (4.0, 6.0), (8.0, 6.0)],
            [(0.0, 3.0), (8.0, 3.0)],
            Curve::StepAfter,
        );
        assert_eq!(regions.above.to_svg(), "M0,0 L4,0 L4,3 L0,3 Z");
        assert_eq!(regions.below.to_svg(), "M4,6 L8,6 L8,3 L4,3 Z");
    }

    #[test]
    fn curved_lines_are_followed_closely() {
        let wave = [(0.0, 0.0), (50.0, 100.0), (100.0, 0.0)];
        let regions = difference(wave, [(0.0, 50.0), (100.0, 50.0)], Curve::MonotoneX);
        let area = |path: &BezPath| kurbo::Shape::area(path).abs();
        let exact = kurbo::Shape::area(&crate::shape::area(wave, 50.0, Curve::MonotoneX));
        assert!(area(&regions.below) > 1000.0);
        assert!(((area(&regions.below) - area(&regions.above)) - exact.abs()).abs() < 20.0);
        assert_eq!(
            regions
                .above
                .elements()
                .iter()
                .filter(|el| matches!(el, PathEl::MoveTo(_)))
                .count(),
            2
        );
        assert_eq!(
            regions
                .below
                .elements()
                .iter()
                .filter(|el| matches!(el, PathEl::MoveTo(_)))
                .count(),
            1
        );
    }

    #[test]
    fn empty_input_gives_empty_regions() {
        let none: [(f64, f64); 0] = [];
        assert_eq!(
            difference(none, [(0.0, 1.0)], Curve::Linear),
            Difference::default()
        );
    }
}
