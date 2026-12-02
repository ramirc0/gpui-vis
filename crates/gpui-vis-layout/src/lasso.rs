//! A freehand selection: the polygon a pointer draws around marks.

use kurbo::{BezPath, Point, Rect};

use crate::search::PointGrid;

/// The most bands a lasso sorts its edges into.
const MOST_BANDS: usize = 1024;

/// A closed polygon, such as the outline a pointer draws around marks to select them.
///
/// The last corner joins the first. A point is inside by the even-odd rule,
/// so a loop that crosses itself leaves out what it circles twice.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::lasso::Lasso;
///
/// let lasso = Lasso::new([(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
/// assert!(lasso.contains((5.0, 5.0)));
/// assert!(!lasso.contains((15.0, 5.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Lasso {
    corners: Vec<Point>,
    bounds: Rect,
    /// The edges that reach into each of the equal bands of y that `bounds` is cut into, by first corner.
    bands: Vec<Vec<u32>>,
}

impl Lasso {
    /// Creates the polygon through `corners`, in order. Corners that are not finite are left out.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::lasso::Lasso;
    ///
    /// let lasso = Lasso::new([(0.0, 0.0), (f64::NAN, 1.0), (4.0, 0.0), (0.0, 3.0)]);
    /// assert_eq!(lasso.corners().len(), 3);
    /// ```
    pub fn new(corners: impl IntoIterator<Item = impl Into<Point>>) -> Self {
        let corners = corners.into_iter().map(Into::into);
        let corners: Vec<Point> = corners
            .filter(|corner: &Point| corner.is_finite())
            .collect();
        let bounds = match corners.first() {
            Some(first) => {
                let around = Rect::from_points(*first, *first);
                corners
                    .iter()
                    .fold(around, |around, corner| around.union_pt(*corner))
            }
            None => Rect::ZERO,
        };
        let mut lasso = Self {
            bands: vec![Vec::new(); corners.len().clamp(1, MOST_BANDS)],
            corners,
            bounds,
        };
        for edge in 0..lasso.corners.len() {
            let (from, to) = lasso.edge(edge);
            let (first, last) = (
                lasso.band_of(from.y.min(to.y)),
                lasso.band_of(from.y.max(to.y)),
            );
            for band in &mut lasso.bands[first..=last] {
                band.push(edge as u32);
            }
        }
        lasso
    }

    /// Returns the corners, in order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, lasso::Lasso};
    ///
    /// let lasso = Lasso::new([(1.0, 2.0), (3.0, 4.0)]);
    /// assert_eq!(lasso.corners(), [Point::new(1.0, 2.0), Point::new(3.0, 4.0)]);
    /// ```
    pub fn corners(&self) -> &[Point] {
        &self.corners
    }

    /// Returns the smallest rectangle that holds every corner. It is empty at the origin without corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Rect, lasso::Lasso};
    ///
    /// let lasso = Lasso::new([(1.0, 5.0), (4.0, 2.0), (3.0, 9.0)]);
    /// assert_eq!(lasso.bounds(), Rect::new(1.0, 2.0, 4.0, 9.0));
    /// ```
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// Returns whether `point` is inside the polygon.
    ///
    /// A polygon with fewer than three corners holds nothing. A point on an
    /// edge may count as either side.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::lasso::Lasso;
    ///
    /// let wedge = Lasso::new([(0.0, 0.0), (8.0, 0.0), (0.0, 8.0)]);
    /// assert!(wedge.contains((2.0, 2.0)));
    /// assert!(!wedge.contains((6.0, 6.0)));
    /// assert!(!Lasso::new([(0.0, 0.0), (8.0, 0.0)]).contains((4.0, 0.0)));
    /// ```
    pub fn contains(&self, point: impl Into<Point>) -> bool {
        let point = point.into();
        if self.corners.len() < 3 || !self.bounds.contains(point) {
            return false;
        }
        // A ray toward greater x crosses the outline an odd number of times from inside.
        let crosses = |edge: &&u32| {
            let (from, to) = self.edge(**edge as usize);
            (from.y > point.y) != (to.y > point.y)
                && point.x < from.x + (point.y - from.y) / (to.y - from.y) * (to.x - from.x)
        };
        self.bands[self.band_of(point.y)]
            .iter()
            .filter(crosses)
            .count()
            % 2
            == 1
    }

    /// Returns the polygon with each corner moved by `moved`.
    ///
    /// A lasso is drawn in pixels. Two inverted scales turn it into one over
    /// the data, which then holds the same marks under any zoom.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, lasso::Lasso, scale::Linear};
    ///
    /// let x = Linear::new([0.0, 1.0], (0.0, 200.0));
    /// let y = Linear::new([0.0, 1.0], (100.0, 0.0));
    /// let drawn = Lasso::new([(0.0, 100.0), (100.0, 100.0), (100.0, 0.0)]);
    /// let over_data = drawn.mapped(|corner| Point::new(x.invert(corner.x), y.invert(corner.y)));
    /// assert!(over_data.contains((0.4, 0.2)));
    /// assert!(!over_data.contains((0.2, 0.9)));
    /// ```
    pub fn mapped(&self, moved: impl Fn(Point) -> Point) -> Self {
        Self::new(self.corners.iter().map(|corner| moved(*corner)))
    }

    /// Returns the outline as a closed path. It is empty without corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::lasso::Lasso;
    ///
    /// let lasso = Lasso::new([(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)]);
    /// assert_eq!(lasso.path().to_svg(), "M0,0 L4,0 L0,3 Z");
    /// ```
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        let mut corners = self.corners.iter();
        if let Some(first) = corners.next() {
            path.move_to(*first);
            for corner in corners {
                path.line_to(*corner);
            }
            path.close_path();
        }
        path
    }

    /// Returns the indices of the `points` inside the polygon, ascending.
    ///
    /// `grid` must hold the same points in the same order. It names the
    /// points near the polygon's bounds, so the time follows those and not
    /// all of them.
    ///
    /// # Panics
    ///
    /// Panics if `grid` was made from more points than `points` holds.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{lasso::Lasso, search::PointGrid};
    ///
    /// let points: Vec<(f64, f64)> = (0..100).map(|step| (f64::from(step % 10), f64::from(step / 10))).collect();
    /// let grid = PointGrid::new(points.iter().copied(), 10);
    /// let lasso = Lasso::new([(-0.5, -0.5), (3.0, -0.5), (-0.5, 3.0)]);
    /// assert_eq!(lasso.indices_inside(&grid, &points), [0, 1, 2, 10, 11, 20]);
    /// ```
    pub fn indices_inside<P: Into<Point> + Copy>(
        &self,
        grid: &PointGrid,
        points: &[P],
    ) -> Vec<usize> {
        let mut near = grid.indices_near(self.bounds);
        near.retain(|index| self.contains(points[*index]));
        near
    }

    /// Returns the edge that starts at corner `index` and ends at the next one, the first after the last.
    fn edge(&self, index: usize) -> (Point, Point) {
        let next = (index + 1) % self.corners.len();
        (self.corners[index], self.corners[next])
    }

    /// Returns the band that holds `y`, which lies within the bounds.
    fn band_of(&self, y: f64) -> usize {
        let share = (y - self.bounds.y0) / self.bounds.height();
        // A flat polygon has no height, and the share is NaN, which casts to 0.
        ((share * self.bands.len() as f64) as usize).min(self.bands.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lcg::Lcg;

    /// Returns whether `point` is inside by a test of every edge.
    fn inside_by_every_edge(corners: &[Point], point: Point) -> bool {
        let mut inside = false;
        for (index, from) in corners.iter().enumerate() {
            let to = corners[(index + 1) % corners.len()];
            if (from.y > point.y) != (to.y > point.y)
                && point.x < from.x + (point.y - from.y) / (to.y - from.y) * (to.x - from.x)
            {
                inside = !inside;
            }
        }
        inside
    }

    #[test]
    fn a_lasso_without_area_holds_nothing() {
        assert!(!Lasso::new([] as [Point; 0]).contains((0.0, 0.0)));
        assert!(!Lasso::new([(1.0, 1.0)]).contains((1.0, 1.0)));
        let flat = Lasso::new([(0.0, 2.0), (5.0, 2.0), (9.0, 2.0)]);
        assert!(!flat.contains((4.0, 2.0)));
        assert!(!flat.contains((f64::NAN, 2.0)));
        assert_eq!(Lasso::new([] as [Point; 0]).path().to_svg(), "");
    }

    #[test]
    fn a_dent_is_outside() {
        let dented = Lasso::new([
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (5.0, 2.0),
            (0.0, 10.0),
        ]);
        assert!(dented.contains((1.0, 5.0)));
        assert!(dented.contains((9.0, 5.0)));
        assert!(!dented.contains((5.0, 8.0)));
    }

    #[test]
    fn what_a_loop_circles_twice_is_outside() {
        // A square walked around twice, the second time smaller.
        let twice = Lasso::new([
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
            (0.0, 0.0),
            (3.0, 3.0),
            (7.0, 3.0),
            (7.0, 7.0),
            (3.0, 7.0),
            (3.0, 3.0),
        ]);
        assert!(twice.contains((1.0, 5.0)));
        assert!(!twice.contains((5.0, 5.0)));
    }

    #[test]
    fn the_bands_agree_with_a_test_of_every_edge() {
        let mut random = Lcg::new(7);
        // A ragged ring of 500 corners, so that most bands hold several edges.
        let corners: Vec<Point> = (0..500)
            .map(|step| {
                let angle = f64::from(step) / 500.0 * std::f64::consts::TAU;
                let radius = 20.0 + 60.0 * random.next();
                Point::new(100.0 + radius * angle.cos(), 100.0 + radius * angle.sin())
            })
            .collect();
        let lasso = Lasso::new(corners.iter().copied());
        let mut inside = 0;
        for _ in 0..20_000 {
            let point = Point::new(200.0 * random.next(), 200.0 * random.next());
            assert_eq!(
                lasso.contains(point),
                inside_by_every_edge(&corners, point),
                "{point:?}"
            );
            inside += usize::from(lasso.contains(point));
        }
        assert!((2000..12_000).contains(&inside), "{inside}");
    }

    #[test]
    fn a_lasso_of_few_corners_agrees_with_a_test_of_every_edge() {
        let mut random = Lcg::new(11);
        let corners = [
            (1.5, 7.4),
            (5.3, 7.9),
            (8.1, 4.2),
            (5.5, 0.8),
            (1.2, 2.2),
            (0.2, 5.4),
        ]
        .map(Point::from);
        let lasso = Lasso::new(corners);
        for _ in 0..50_000 {
            let point = Point::new(-4.0 + 16.0 * random.next(), -1.0 + 12.0 * random.next());
            assert_eq!(
                lasso.contains(point),
                inside_by_every_edge(&corners, point),
                "{point:?}"
            );
        }
    }

    #[test]
    fn the_points_inside_come_from_the_grid_in_order() {
        let mut random = Lcg::new(3);
        let points: Vec<Point> = (0..5000)
            .map(|_| Point::new(100.0 * random.next(), 100.0 * random.next()))
            .collect();
        let grid = PointGrid::new(points.iter().copied(), 32);
        let lasso = Lasso::new([(20.0, 10.0), (70.0, 30.0), (40.0, 90.0), (10.0, 50.0)]);
        let expected: Vec<usize> = (0..points.len())
            .filter(|index| lasso.contains(points[*index]))
            .collect();
        assert!(expected.len() > 500);
        assert_eq!(lasso.indices_inside(&grid, &points), expected);
    }
}
