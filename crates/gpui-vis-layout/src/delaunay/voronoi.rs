//! The Voronoi diagram of a triangulation, cut to a rectangle.

use delaunator::{EMPTY, next_halfedge};
use kurbo::{BezPath, Point, Rect, Vec2};

use super::Delaunay;

/// Which sides of the bounds a point lies beyond, or on, as one bit per side.
type Sides = u8;
const LEFT: Sides = 0b0001;
const RIGHT: Sides = 0b0010;
const TOP: Sides = 0b0100;
const BOTTOM: Sides = 0b1000;

/// The Voronoi diagram of a [`Delaunay`] triangulation, inside a rectangle.
///
/// The cell of a point is the region closer to it than to any other point.
/// Create a diagram with [`Delaunay::voronoi`].
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Rect};
///
/// let delaunay = Delaunay::new([(25.0, 50.0), (75.0, 50.0)]);
/// let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 100.0, 100.0));
/// let left_half = voronoi.cell(0).unwrap();
/// assert_eq!(left_half.to_svg(), "M0,100 L0,0 L50,0 L50,100 Z");
/// ```
#[derive(Clone, Debug)]
pub struct Voronoi<'a> {
    delaunay: &'a Delaunay,
    /// One per triangle. The corners of the cells.
    circumcenters: Vec<Point>,
    /// For each hull point, the directions of the two rays that bound its
    /// open cell: the first toward the previous hull point's side, then the next.
    vectors: Vec<(Vec2, Vec2)>,
    bounds: Rect,
}

impl Delaunay {
    /// Returns the Voronoi diagram of these points, cut to `bounds`.
    ///
    /// # Panics
    ///
    /// Panics if a coordinate of `bounds` is NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::{Point, Rect}};
    ///
    /// let delaunay = Delaunay::new([(10.0, 10.0), (36.0, 27.0), (90.0, 19.0), (50.0, 75.0)]);
    /// let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 100.0, 90.0));
    /// assert!(voronoi.contains(3, Point::new(50.0, 80.0)));
    /// ```
    pub fn voronoi(&self, bounds: Rect) -> Voronoi<'_> {
        assert!(!bounds.is_nan(), "Voronoi bounds must not be NaN");
        let points = &self.points;
        let mut hull_center = None;
        let (triangles, _) = self.triangles.as_chunks();
        let circumcenters = triangles
            .iter()
            .map(|&[a, b, c]| {
                if b == EMPTY {
                    return Point::new(f64::NAN, f64::NAN);
                }
                let (first, d, e) = (points[a], points[b] - points[a], points[c] - points[a]);
                let doubled_area = d.cross(e) * 2.0;
                if doubled_area.abs() < 1e-9 {
                    // A flat triangle's circumcenter is at infinity. It stands a billion
                    // edge lengths out, on the side away from the middle of the hull.
                    let center = *hull_center.get_or_insert_with(|| {
                        let sum = self
                            .hull
                            .iter()
                            .fold(Vec2::ZERO, |sum, &h| sum + points[h].to_vec2());
                        (sum / self.hull.len() as f64).to_point()
                    });
                    let away = 1e9 * sign((center - first).cross(e));
                    first.midpoint(points[c]) + Vec2::new(-away * e.y, away * e.x)
                } else {
                    let (d2, e2) = (d.hypot2(), e.hypot2());
                    first
                        + Vec2::new(e.y * d2 - d.y * e2, d.x * e2 - e.x * d2) * (1.0 / doubled_area)
                }
            })
            .collect();

        let mut vectors = vec![(Vec2::ZERO, Vec2::ZERO); points.len()];
        if let Some(&last) = self.hull.last() {
            let mut previous = last;
            for &next in &self.hull {
                let (from, to) = (points[previous], points[next]);
                let outward = Vec2::new(from.y - to.y, to.x - from.x);
                vectors[previous].1 = outward;
                vectors[next].0 = outward;
                previous = next;
            }
        }
        Voronoi {
            delaunay: self,
            circumcenters,
            vectors,
            bounds: bounds.abs(),
        }
    }
}

impl Voronoi<'_> {
    /// Returns the edges between cells, each drawn once and cut to the bounds.
    ///
    /// The path is empty for fewer than two distinct points.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Rect};
    ///
    /// let delaunay = Delaunay::new([(25.0, 50.0), (75.0, 50.0)]);
    /// let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 100.0, 100.0));
    /// let bounds = voronoi.path().control_box();
    /// assert_eq!(bounds, Rect::new(50.0, 0.0, 50.0, 100.0));
    /// ```
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        let delaunay = self.delaunay;
        let Some(&last) = delaunay.hull.last().filter(|_| delaunay.hull.len() > 1) else {
            return path;
        };
        for (edge, &twin) in delaunay.halfedges.iter().enumerate() {
            if twin == EMPTY || twin < edge {
                continue;
            }
            self.segment(
                self.circumcenters[edge / 3],
                self.circumcenters[twin / 3],
                &mut path,
            );
        }
        let mut previous = last;
        for &next in &delaunay.hull {
            let corner = self.circumcenters[delaunay.inedges[next] / 3];
            if let Some(end) = self.projected(corner, self.vectors[previous].1) {
                self.segment(corner, end, &mut path);
            }
            previous = next;
        }
        path
    }

    /// Returns the cell of point `index` as a closed path.
    ///
    /// The result is `None` when the cell lies outside the bounds, when the
    /// point coincides with an earlier one, and for an index past the end.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Rect};
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    /// let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    /// let cell = voronoi.cell(0).unwrap();
    /// assert_eq!(cell.to_svg(), "M-1,-1 L0.5,-1 L0.5,0.5 L-1,0.5 Z");
    /// ```
    pub fn cell(&self, index: usize) -> Option<BezPath> {
        let corners = self.clipped(index)?;
        let (first, rest) = corners.split_first()?;
        let mut path = BezPath::new();
        path.move_to(*first);
        let mut previous = first;
        let closing = rest.iter().rev().take_while(|corner| *corner == first);
        for corner in &rest[..rest.len() - closing.count()] {
            if corner != previous {
                path.line_to(*corner);
            }
            previous = corner;
        }
        path.close_path();
        Some(path)
    }

    /// Returns each cell that reaches into the bounds, with the index of its point.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Rect};
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (3.0, 3.0), (1.0, 1.0), (-3.0, -2.0)]);
    /// let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 2.0, 2.0));
    /// let visible: Vec<usize> = voronoi.cells().map(|(index, _)| index).collect();
    /// assert_eq!(visible, [0, 2]);
    /// ```
    pub fn cells(&self) -> impl Iterator<Item = (usize, BezPath)> + '_ {
        (0..self.delaunay.points.len())
            .filter_map(|index| self.cell(index).map(|cell| (index, cell)))
    }

    /// Reports whether `point` is in the cell of point `index`, before the cell is cut to the bounds.
    ///
    /// It is `false` for a point with a NaN coordinate and for an index past the end.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::{Point, Rect}};
    ///
    /// let delaunay = Delaunay::new([(25.0, 50.0), (75.0, 50.0)]);
    /// let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 100.0, 100.0));
    /// assert!(voronoi.contains(0, Point::new(40.0, 10.0)));
    /// assert!(!voronoi.contains(0, Point::new(60.0, 10.0)));
    /// ```
    pub fn contains(&self, index: usize, point: Point) -> bool {
        index < self.delaunay.points.len()
            && !point.x.is_nan()
            && !point.y.is_nan()
            && self.delaunay.step(index, point) == Some(index)
    }

    /// Returns the indices of the points whose cells share an edge with the
    /// cell of point `index`, inside the bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Rect};
    ///
    /// let delaunay = Delaunay::new([(10.0, 10.0), (36.0, 27.0), (90.0, 19.0), (50.0, 75.0)]);
    /// let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 100.0, 90.0));
    /// assert_eq!(voronoi.neighbors(0), [1]);
    /// ```
    pub fn neighbors(&self, index: usize) -> Vec<usize> {
        let Some(cell) = self.clipped(index) else {
            return Vec::new();
        };
        let after = |corners: &[Point], at: usize| corners[(at + 1) % corners.len()];
        let shares_an_edge = |other: &[Point]| {
            (0..cell.len()).any(|at| {
                (0..other.len())
                    .any(|with| cell[at] == after(other, with) && after(&cell, at) == other[with])
            })
        };
        self.delaunay
            .neighbors(index)
            .into_iter()
            .filter(|&neighbor| {
                self.clipped(neighbor)
                    .is_some_and(|other| shares_an_edge(&other))
            })
            .collect()
    }

    /// Appends the part of the segment that is inside the bounds.
    fn segment(&self, from: Point, to: Point, path: &mut BezPath) {
        let (beyond_from, beyond_to) = (self.sides_beyond(from), self.sides_beyond(to));
        if let Some((from, to)) = self.clipped_segment(from, to, beyond_from, beyond_to) {
            path.move_to(from);
            path.line_to(to);
        }
    }

    /// Returns the corners around point `index`, before they are cut to the bounds.
    fn corners(&self, index: usize) -> Option<Vec<Point>> {
        let delaunay = self.delaunay;
        let first = *delaunay.inedges.get(index).filter(|&&edge| edge != EMPTY)?;
        let mut corners = Vec::new();
        let mut edge = first;
        loop {
            corners.push(self.circumcenters[edge / 3]);
            edge = next_halfedge(edge);
            if delaunay.triangles[edge] != index {
                break;
            }
            edge = delaunay.halfedges[edge];
            if edge == first || edge == EMPTY {
                break;
            }
        }
        Some(corners)
    }

    /// Returns the cell of point `index`, cut to the bounds. Corners may repeat.
    fn clipped(&self, index: usize) -> Option<Vec<Point>> {
        let Rect { x0, y0, x1, y1 } = self.bounds;
        if self.delaunay.hull == [index] {
            return Some(
                [(x1, y0), (x1, y1), (x0, y1), (x0, y0)]
                    .map(Point::from)
                    .into(),
            );
        }
        let corners = self.corners(index)?;
        let (before, after) = self.vectors[index];
        let cell = if before == Vec2::ZERO {
            self.clipped_closed(index, &corners)
        } else {
            self.clipped_open(index, corners, before, after)
        };
        simplified(cell?)
    }

    fn clipped_closed(&self, index: usize, corners: &[Point]) -> Option<Vec<Point>> {
        let mut cell: Vec<Point> = Vec::new();
        let mut to = *corners.last()?;
        let mut beyond_to = self.sides_beyond(to);
        let mut on = 0;
        for &corner in corners {
            let (from, beyond_from) = (to, beyond_to);
            to = corner;
            beyond_to = self.sides_beyond(to);
            if beyond_from == 0 && beyond_to == 0 {
                on = 0;
                cell.push(to);
                continue;
            }
            let leaving = if beyond_from == 0 {
                let Some((_, leaving)) = self.clipped_segment(from, to, beyond_from, beyond_to)
                else {
                    continue;
                };
                leaving
            } else {
                let Some((leaving, entering)) =
                    self.clipped_segment(to, from, beyond_to, beyond_from)
                else {
                    continue;
                };
                on = self.around(index, on, entering, &mut cell);
                cell.push(entering);
                leaving
            };
            on = self.around(index, on, leaving, &mut cell);
            cell.push(leaving);
        }
        if let Some(&first) = cell.first() {
            self.around(index, on, first, &mut cell);
            Some(cell)
        } else if self.contains(index, self.bounds.center()) {
            let Rect { x0, y0, x1, y1 } = self.bounds;
            Some(
                [(x1, y0), (x1, y1), (x0, y1), (x0, y0)]
                    .map(Point::from)
                    .into(),
            )
        } else {
            None
        }
    }

    /// Adds the corners of the bounds between the last point of `cell`, which
    /// is on the sides `on`, and `next`. Returns the sides `next` is on.
    fn around(&self, index: usize, on: Sides, next: Point, cell: &mut Vec<Point>) -> Sides {
        let next_on = self.sides_on(next);
        if on != 0 && next_on != 0 {
            self.corners_between(index, on, next_on, cell, cell.len());
        }
        next_on
    }

    fn clipped_open(
        &self,
        index: usize,
        mut corners: Vec<Point>,
        before: Vec2,
        after: Vec2,
    ) -> Option<Vec<Point>> {
        if let Some(start) = self.projected(corners[0], before) {
            corners.insert(0, start);
        }
        if let Some(end) = self.projected(corners[corners.len() - 1], after) {
            corners.push(end);
        }
        if let Some(mut cell) = self.clipped_closed(index, &corners) {
            let mut on = self.sides_on(cell[cell.len() - 1]);
            let mut at = 0;
            while at < cell.len() {
                let previous_on = on;
                on = self.sides_on(cell[at]);
                if previous_on != 0 && on != 0 {
                    at = self.corners_between(index, previous_on, on, &mut cell, at);
                }
                at += 1;
            }
            Some(cell)
        } else if self.contains(index, self.bounds.center()) {
            let Rect { x0, y0, x1, y1 } = self.bounds;
            Some(
                [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                    .map(Point::from)
                    .into(),
            )
        } else {
            None
        }
    }

    /// Inserts at `at` the corners of the bounds passed on the way clockwise
    /// from the sides `from` to the sides `to`, if they belong to the cell.
    /// Returns where the next point goes.
    fn corners_between(
        &self,
        index: usize,
        mut from: Sides,
        to: Sides,
        cell: &mut Vec<Point>,
        mut at: usize,
    ) -> usize {
        let Rect { x0, y0, x1, y1 } = self.bounds;
        while from != to {
            let corner = match from {
                0b0101 => {
                    from = TOP;
                    continue;
                }
                TOP => {
                    from = TOP | RIGHT;
                    Point::new(x1, y0)
                }
                0b0110 => {
                    from = RIGHT;
                    continue;
                }
                RIGHT => {
                    from = BOTTOM | RIGHT;
                    Point::new(x1, y1)
                }
                0b1010 => {
                    from = BOTTOM;
                    continue;
                }
                BOTTOM => {
                    from = BOTTOM | LEFT;
                    Point::new(x0, y1)
                }
                0b1001 => {
                    from = LEFT;
                    continue;
                }
                LEFT => {
                    from = TOP | LEFT;
                    Point::new(x0, y0)
                }
                _ => break,
            };
            if cell.get(at) != Some(&corner) && self.contains(index, corner) {
                cell.insert(at, corner);
                at += 1;
            }
        }
        at
    }

    /// Cuts a segment to the bounds. `None` means that it misses them.
    fn clipped_segment(
        &self,
        mut from: Point,
        mut to: Point,
        mut beyond_from: Sides,
        mut beyond_to: Sides,
    ) -> Option<(Point, Point)> {
        // The same segment is cut the same way from either end, so that adjacent cells agree.
        let flipped = beyond_from < beyond_to;
        if flipped {
            (from, to, beyond_from, beyond_to) = (to, from, beyond_to, beyond_from);
        }
        let Rect { x0, y0, x1, y1 } = self.bounds;
        loop {
            if beyond_from == 0 && beyond_to == 0 {
                return Some(if flipped { (to, from) } else { (from, to) });
            }
            if beyond_from & beyond_to != 0 {
                return None;
            }
            let beyond = if beyond_from != 0 {
                beyond_from
            } else {
                beyond_to
            };
            let cut = if beyond & BOTTOM != 0 {
                Point::new(
                    from.x + (to.x - from.x) * (y1 - from.y) / (to.y - from.y),
                    y1,
                )
            } else if beyond & TOP != 0 {
                Point::new(
                    from.x + (to.x - from.x) * (y0 - from.y) / (to.y - from.y),
                    y0,
                )
            } else if beyond & RIGHT != 0 {
                Point::new(
                    x1,
                    from.y + (to.y - from.y) * (x1 - from.x) / (to.x - from.x),
                )
            } else {
                Point::new(
                    x0,
                    from.y + (to.y - from.y) * (x0 - from.x) / (to.x - from.x),
                )
            };
            if beyond_from != 0 {
                from = cut;
                beyond_from = self.sides_beyond(from);
            } else {
                to = cut;
                beyond_to = self.sides_beyond(to);
            }
        }
    }

    /// Returns where the ray from `start` along `direction` meets the bounds.
    /// `None` means that it starts on or outside the side it heads for.
    fn projected(&self, start: Point, direction: Vec2) -> Option<Point> {
        let Rect { x0, y0, x1, y1 } = self.bounds;
        let mut least = f64::INFINITY;
        let mut end = None;
        if direction.y < 0.0 {
            if start.y <= y0 {
                return None;
            }
            let distance = (y0 - start.y) / direction.y;
            if distance < least {
                least = distance;
                end = Some(Point::new(start.x + distance * direction.x, y0));
            }
        } else if direction.y > 0.0 {
            if start.y >= y1 {
                return None;
            }
            let distance = (y1 - start.y) / direction.y;
            if distance < least {
                least = distance;
                end = Some(Point::new(start.x + distance * direction.x, y1));
            }
        }
        if direction.x > 0.0 {
            if start.x >= x1 {
                return None;
            }
            let distance = (x1 - start.x) / direction.x;
            if distance < least {
                end = Some(Point::new(x1, start.y + distance * direction.y));
            }
        } else if direction.x < 0.0 {
            if start.x <= x0 {
                return None;
            }
            let distance = (x0 - start.x) / direction.x;
            if distance < least {
                end = Some(Point::new(x0, start.y + distance * direction.y));
            }
        }
        end
    }

    fn sides_on(&self, point: Point) -> Sides {
        let Rect { x0, y0, x1, y1 } = self.bounds;
        let horizontal = if point.x == x0 {
            LEFT
        } else if point.x == x1 {
            RIGHT
        } else {
            0
        };
        let vertical = if point.y == y0 {
            TOP
        } else if point.y == y1 {
            BOTTOM
        } else {
            0
        };
        horizontal | vertical
    }

    fn sides_beyond(&self, point: Point) -> Sides {
        let Rect { x0, y0, x1, y1 } = self.bounds;
        let horizontal = if point.x < x0 {
            LEFT
        } else if point.x > x1 {
            RIGHT
        } else {
            0
        };
        let vertical = if point.y < y0 {
            TOP
        } else if point.y > y1 {
            BOTTOM
        } else {
            0
        };
        horizontal | vertical
    }
}

/// Drops each corner that lies on one horizontal or vertical line with the corners beside it.
fn simplified(mut cell: Vec<Point>) -> Option<Vec<Point>> {
    if cell.len() > 2 {
        let mut at = 0;
        while at < cell.len() {
            let (a, b, c) = (
                cell[at],
                cell[(at + 1) % cell.len()],
                cell[(at + 2) % cell.len()],
            );
            if (a.x == b.x && b.x == c.x) || (a.y == b.y && b.y == c.y) {
                cell.remove((at + 1) % cell.len());
            } else {
                at += 1;
            }
        }
        if cell.is_empty() {
            return None;
        }
    }
    Some(cell)
}

/// JavaScript's `Math.sign`: zero for zero, where `f64::signum` gives one.
fn sign(number: f64) -> f64 {
    if number > 0.0 {
        1.0
    } else if number < 0.0 {
        -1.0
    } else {
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // d3-delaunay v6.0.6 `test/delaunay-test.js`: the assertions on private fields.

    const BOUNDS: Rect = Rect::new(-500.0, -500.0, 500.0, 500.0);

    fn vectors(voronoi: &Voronoi<'_>) -> Vec<[f64; 4]> {
        let flat = |&(before, after): &(Vec2, Vec2)| [before.x, before.y, after.x, after.y];
        voronoi.vectors.iter().map(flat).collect()
    }

    #[test]
    fn the_diagram_of_a_square_matches_d3() {
        let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 960.0, 500.0));
        assert_eq!(voronoi.circumcenters, [Point::new(0.5, 0.5); 2]);
        assert_eq!(
            vectors(&voronoi),
            [
                [0.0, -1.0, -1.0, 0.0],
                [1.0, 0.0, 0.0, -1.0],
                [-1.0, 0.0, 0.0, 1.0],
                [0.0, 1.0, 1.0, 0.0],
            ]
        );
    }

    #[test]
    fn a_coincident_point_has_no_rays() {
        let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
        let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
        assert_eq!(voronoi.circumcenters, [Point::new(0.5, 0.5)]);
        assert_eq!(
            vectors(&voronoi),
            [
                [0.0, -1.0, -1.0, 0.0],
                [1.0, 1.0, 0.0, -1.0],
                [-1.0, 0.0, 1.0, 1.0],
                [0.0, 0.0, 0.0, 0.0],
            ]
        );
    }

    /// d3 expects the second diagram's middle two triangles in the other order.
    /// Two points are equally far from the first triangle there. The
    /// `delaunator` crate sorts them unstably, and JavaScript's keeps input order.
    #[test]
    fn mirrored_points_have_mirrored_circumcenters() {
        let points = [
            (0.0, 0.0),
            (300.0, 0.0),
            (0.0, 300.0),
            (300.0, 300.0),
            (100.0, 100.0),
        ];
        let delaunay = Delaunay::new(points);
        let expected = [
            (150.0, -50.0),
            (-50.0, 150.0),
            (250.0, 150.0),
            (150.0, 250.0),
        ];
        assert_eq!(
            delaunay.voronoi(BOUNDS).circumcenters,
            expected.map(Point::from)
        );
        let delaunay = Delaunay::new(points.map(|(x, y)| (-x, -y)));
        let expected = [
            (-150.0, 50.0),
            (50.0, -150.0),
            (-250.0, -150.0),
            (-150.0, -250.0),
        ];
        assert_eq!(
            delaunay.voronoi(BOUNDS).circumcenters,
            expected.map(Point::from)
        );
    }
}
