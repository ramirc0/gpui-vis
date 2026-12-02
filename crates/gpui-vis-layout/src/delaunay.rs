//! Delaunay triangulations, after d3-delaunay.
//!
//! A triangulation answers which point is nearest to a position without
//! measuring every point, and which points are next to each other. Its
//! Voronoi diagram gives each point the region closest to it.

mod voronoi;

use delaunator::{EMPTY, next_halfedge, triangulate};
use kurbo::{BezPath, Point};

pub use voronoi::Voronoi;

/// The Delaunay triangulation of a set of points.
///
/// Points are named by their position in the input. Coincident points stay in
/// [`points`](Self::points), but only the first of them is part of a triangle.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Point};
///
/// let dots = [(10.0, 10.0), (50.0, 40.0), (90.0, 10.0), (50.0, 90.0)];
/// let delaunay = Delaunay::new(dots);
/// let pointer = Point::new(55.0, 35.0);
/// assert_eq!(delaunay.find(pointer), Some(1));
/// ```
#[derive(Clone, Debug)]
pub struct Delaunay {
    points: Vec<Point>,
    /// Three point indices per triangle. With one or two distinct points it
    /// holds one stand-in triangle, which the walks below rely on.
    triangles: Vec<usize>,
    /// For each triangle edge, the same edge in the adjacent triangle, or `EMPTY` on the hull.
    halfedges: Vec<usize>,
    hull: Vec<usize>,
    /// For each point, one edge that ends at it, or `EMPTY`. On the hull it is the edge without a twin.
    inedges: Vec<usize>,
    /// For each point, its position in `hull`, or `EMPTY`.
    hull_index: Vec<usize>,
    /// The points in order along their line, when they all lie on one.
    collinear: Option<Vec<usize>>,
}

impl Delaunay {
    /// Triangulates `points`.
    ///
    /// Points that all lie on one line have no triangles. They are moved by a
    /// hundred-millionth of their extent, so that each still gets neighbors
    /// and a Voronoi cell.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::delaunay::Delaunay;
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
    /// assert_eq!(delaunay.triangles().count(), 2);
    /// ```
    pub fn new(points: impl IntoIterator<Item = impl Into<Point>>) -> Self {
        let mut points: Vec<Point> = points.into_iter().map(Into::into).collect();
        let mut triangulation = triangulated(&points);
        let mut collinear = None;
        if triangulation.hull.len() > 2 && is_flat(&triangulation, &points) {
            let mut order: Vec<usize> = (0..points.len()).collect();
            // Adding zero turns -0 into 0, which `total_cmp` would order before it.
            order.sort_by(|&i, &j| {
                (points[i].x + 0.0)
                    .total_cmp(&(points[j].x + 0.0))
                    .then((points[i].y + 0.0).total_cmp(&(points[j].y + 0.0)))
            });
            let (first, last) = (points[order[0]], points[order[order.len() - 1]]);
            let radius = 1e-8 * (last - first).hypot();
            for point in &mut points {
                *point = Point::new(
                    point.x + (point.x + point.y).sin() * radius,
                    point.y + (point.x - point.y).cos() * radius,
                );
            }
            triangulation = triangulated(&points);
            collinear = Some(order);
        }
        let delaunator::Triangulation {
            mut triangles,
            mut halfedges,
            hull,
        } = triangulation;

        let mut inedges = vec![EMPTY; points.len()];
        for (edge, twin) in halfedges.iter().enumerate() {
            let end = triangles[next_halfedge(edge)];
            if *twin == EMPTY || inedges[end] == EMPTY {
                inedges[end] = edge;
            }
        }
        let mut hull_index = vec![EMPTY; points.len()];
        for (position, point) in hull.iter().enumerate() {
            hull_index[*point] = position;
        }
        if let [first, rest @ ..] = &hull[..]
            && rest.len() <= 1
        {
            triangles = vec![*first, EMPTY, EMPTY];
            halfedges = vec![EMPTY; 3];
            inedges[*first] = 1;
            if let [second] = rest {
                inedges[*second] = 0;
                triangles[1] = *second;
                triangles[2] = *second;
            }
        }
        Self {
            points,
            triangles,
            halfedges,
            hull,
            inedges,
            hull_index,
            collinear,
        }
    }

    /// Returns the points, in input order.
    ///
    /// Points that all lie on one line come back slightly moved, as
    /// [`new`](Self::new) describes.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Point};
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    /// assert_eq!(delaunay.points()[1], Point::new(1.0, 0.0));
    /// ```
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// Returns the triangles, each as the indices of its three corners.
    ///
    /// Fewer than three distinct points give no triangle.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::delaunay::Delaunay;
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
    /// let triangles: Vec<[usize; 3]> = delaunay.triangles().collect();
    /// assert_eq!(triangles, [[0, 2, 1], [2, 3, 1]]);
    /// ```
    pub fn triangles(&self) -> impl Iterator<Item = [usize; 3]> + '_ {
        let real = if self.hull.len() > 2 {
            &self.triangles[..]
        } else {
            &[]
        };
        real.as_chunks().0.iter().copied()
    }

    /// Returns the indices of the points on the convex hull, in order around it.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::delaunay::Delaunay;
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (2.0, 0.0), (1.0, 1.0), (0.0, 2.0), (2.0, 2.0)]);
    /// let mut hull = delaunay.hull().to_vec();
    /// hull.sort_unstable();
    /// assert_eq!(hull, [0, 1, 3, 4]);
    /// ```
    pub fn hull(&self) -> &[usize] {
        &self.hull
    }

    /// Returns the indices of the points that share a triangle edge with point `index`.
    ///
    /// The result is empty for an index past the end, and for a point that
    /// coincides with an earlier one.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::delaunay::Delaunay;
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
    /// assert_eq!(delaunay.neighbors(0), [1, 2]);
    /// ```
    pub fn neighbors(&self, index: usize) -> Vec<usize> {
        let mut neighbors = Vec::new();
        if let Some(order) = &self.collinear {
            if let Some(place) = order.iter().position(|&point| point == index) {
                neighbors.extend(place.checked_sub(1).map(|before| order[before]));
                neighbors.extend(order.get(place + 1));
            }
            return neighbors;
        }
        let Some(&first) = self.inedges.get(index).filter(|&&edge| edge != EMPTY) else {
            return neighbors;
        };
        let mut edge = first;
        loop {
            let neighbor = self.triangles[edge];
            if neighbor != EMPTY {
                neighbors.push(neighbor);
            }
            edge = next_halfedge(edge);
            if self.triangles[edge] != index {
                break;
            }
            edge = self.halfedges[edge];
            if edge == EMPTY {
                let on_hull = self.hull_after(index);
                if on_hull != neighbor {
                    neighbors.push(on_hull);
                }
                break;
            }
            if edge == first {
                break;
            }
        }
        neighbors
    }

    /// Returns the index of the point closest to `to`.
    ///
    /// The search walks the triangulation from the first point, so it visits
    /// far fewer points than a scan. The result is `None` without points and
    /// for a position with a NaN coordinate.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Point};
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (300.0, 0.0), (0.0, 300.0), (100.0, 100.0)]);
    /// assert_eq!(delaunay.find(Point::new(49.0, 49.0)), Some(0));
    /// assert_eq!(delaunay.find(Point::new(51.0, 51.0)), Some(3));
    /// ```
    pub fn find(&self, to: Point) -> Option<usize> {
        self.find_from(to, 0)
    }

    /// Returns the index of the point closest to `to`, walking from point `start`.
    ///
    /// Pass the last result as `start` while following a pointer. The walk is
    /// then a step or two long.
    ///
    /// # Panics
    ///
    /// Panics if there are points and `start` is not the index of one.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{delaunay::Delaunay, kurbo::Point};
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (300.0, 0.0), (0.0, 300.0), (100.0, 100.0)]);
    /// let hovered = delaunay.find(Point::new(51.0, 51.0)).unwrap();
    /// assert_eq!(delaunay.find_from(Point::new(60.0, 55.0), hovered), Some(3));
    /// ```
    pub fn find_from(&self, to: Point, start: usize) -> Option<usize> {
        if to.x.is_nan() || to.y.is_nan() {
            return None;
        }
        let mut from = start;
        loop {
            let closer = self.step(from, to)?;
            if closer == from || closer == start {
                return Some(closer);
            }
            from = closer;
        }
    }

    /// Returns `from` or one of its neighbors, whichever is closest to `to`.
    fn step(&self, from: usize, to: Point) -> Option<usize> {
        if self.points.is_empty() {
            return None;
        }
        let first = self.inedges[from];
        if first == EMPTY {
            return Some((from + 1) % self.points.len());
        }
        let mut closest = from;
        let mut least = (to - self.points[from]).hypot2();
        let mut edge = first;
        loop {
            let neighbor = self.triangles[edge];
            if neighbor != EMPTY {
                let distance = (to - self.points[neighbor]).hypot2();
                if distance < least {
                    least = distance;
                    closest = neighbor;
                }
            }
            edge = next_halfedge(edge);
            if self.triangles[edge] != from {
                break;
            }
            edge = self.halfedges[edge];
            if edge == EMPTY {
                let on_hull = self.hull_after(from);
                if on_hull != neighbor && (to - self.points[on_hull]).hypot2() < least {
                    return Some(on_hull);
                }
                break;
            }
            if edge == first {
                break;
            }
        }
        Some(closest)
    }

    /// Returns the hull point after `point`. A point off the hull gives the hull's first point.
    fn hull_after(&self, point: usize) -> usize {
        self.hull[self.hull_index[point].wrapping_add(1) % self.hull.len()]
    }

    /// Returns the edges of the triangulation, each drawn once, followed by the hull.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::delaunay::Delaunay;
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
    /// assert_eq!(delaunay.path().to_svg(), "M0,1 L1,0 M0,1 L1,1 L1,0 L0,0 Z");
    /// ```
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        for (edge, &twin) in self.halfedges.iter().enumerate() {
            if twin == EMPTY || twin < edge {
                continue;
            }
            path.move_to(self.points[self.triangles[edge]]);
            path.line_to(self.points[self.triangles[twin]]);
        }
        path.extend(self.hull_path());
        path
    }

    /// Returns the convex hull as a closed path. It is empty without points.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::delaunay::Delaunay;
    ///
    /// let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
    /// assert_eq!(delaunay.hull_path().to_svg(), "M0,1 L1,1 L1,0 L0,0 Z");
    /// ```
    pub fn hull_path(&self) -> BezPath {
        let mut path = BezPath::new();
        if let Some((first, rest)) = self.hull.split_first() {
            path.move_to(self.points[*first]);
            for point in rest {
                path.line_to(self.points[*point]);
            }
            path.close_path();
        }
        path
    }
}

fn triangulated(points: &[Point]) -> delaunator::Triangulation {
    let points: Vec<delaunator::Point> = points
        .iter()
        .map(|point| delaunator::Point {
            x: point.x,
            y: point.y,
        })
        .collect();
    triangulate(&points)
}

/// Reports whether no triangle has an area. That also holds without triangles.
fn is_flat(triangulation: &delaunator::Triangulation, points: &[Point]) -> bool {
    let (triangles, _) = triangulation.triangles.as_chunks();
    triangles.iter().all(|&[a, b, c]| {
        let (a, b, c) = (points[a], points[b], points[c]);
        (c - a).cross(b - a) <= 1e-10
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // d3-delaunay v6.0.6 `test/delaunay-test.js`: the assertions on private fields.

    #[test]
    fn halfedges_and_inedges_match_d3() {
        let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        assert_eq!(delaunay.halfedges, [EMPTY, 5, EMPTY, EMPTY, EMPTY, 1]);
        assert_eq!(delaunay.inedges, [2, 4, 0, 3]);
    }

    #[test]
    fn a_coincident_point_has_no_inedge() {
        let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
        assert_eq!(delaunay.inedges, [2, 1, 0, EMPTY]);
    }

    #[test]
    fn only_points_on_one_line_are_collinear() {
        let order = |points: Vec<(f64, f64)>| Delaunay::new(points).collinear;
        assert_eq!(order(vec![(0.0, 0.0); 125]), None);
        let line = (0..125).map(|i| (0.0, f64::from(2 * i + 1))).collect();
        assert_eq!(order(line).map(|order| order.len()), Some(125));
        let scattered = (0..125)
            .map(|i| (f64::from(2 * i).sin(), f64::from(2 * i + 1).sin()))
            .collect();
        assert_eq!(order(scattered), None);
    }
}
