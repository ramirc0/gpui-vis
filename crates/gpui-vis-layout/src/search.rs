//! Finding the datum nearest to a position, for hover, and the points inside an area.

use kurbo::{Point, Rect};

/// Returns the index of the element whose position is closest to `target`.
///
/// `data` must be sorted by `position`, ascending. A tie goes to the later
/// element. The search is binary, after d3-array's `bisector(..).center`.
/// The result is `None` when `data` is empty or `target` is NaN.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{scale::Linear, search::nearest};
///
/// let days = [(1.0, "Mon"), (2.0, "Tue"), (3.0, "Wed")];
/// let x = Linear::new([1.0, 3.0], (0.0, 200.0));
/// let pointer_x = 130.0;
/// let hovered = nearest(&days, |day| x.at(day.0), pointer_x);
/// assert_eq!(hovered.map(|index| days[index].1), Some("Tue"));
/// ```
pub fn nearest<T>(data: &[T], position: impl Fn(&T) -> f64, target: f64) -> Option<usize> {
    let (last, rest) = data.split_last()?;
    if target.is_nan() {
        return None;
    }
    let after = rest.partition_point(|datum| position(datum) < target);
    let next = rest.get(after).unwrap_or(last);
    let before_is_closer =
        after > 0 && target - position(&data[after - 1]) < position(next) - target;
    Some(if before_is_closer { after - 1 } else { after })
}

/// Returns the index of the point closest to `to`, if one lies within `within` of it.
///
/// The points need no order. Every point is measured, so the cost grows with
/// their number. Points with a non-finite coordinate are passed over. A tie
/// goes to the earlier point.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{kurbo::Point, search::nearest_point};
///
/// let dots = [(10.0, 10.0), (50.0, 40.0), (90.0, 10.0)];
/// assert_eq!(nearest_point(&dots, Point::new(55.0, 35.0), 20.0), Some(1));
/// assert_eq!(nearest_point(&dots, Point::new(50.0, 90.0), 20.0), None);
/// ```
pub fn nearest_point<P: Into<Point> + Copy>(points: &[P], to: Point, within: f64) -> Option<usize> {
    if within.is_nan() || within < 0.0 {
        return None;
    }
    let mut closest = None;
    let mut least = within * within;
    for (index, point) in points.iter().enumerate() {
        let distance = (Into::<Point>::into(*point) - to).hypot2();
        if distance < least || (closest.is_none() && distance == least) {
            closest = Some(index);
            least = distance;
        }
    }
    closest
}

/// The share of the points, as one in this many, past which a search reads all of them in order
/// and sorts none.
const LARGE_SHARE: usize = 8;

/// Points sorted into a grid of cells, to find those inside an area without a look at the rest.
///
/// A chart of a million points that has zoomed in shows a small share of
/// them. With a `PointGrid` its work follows that share: it draws and
/// searches the points of the cells in view.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{kurbo::Rect, search::PointGrid};
///
/// let points = [(0.0, 0.0), (9.0, 9.0), (1.0, 0.5), (5.0, 5.0)];
/// let grid = PointGrid::new(points, 10);
/// assert_eq!(grid.indices_near(Rect::new(0.0, 0.0, 2.0, 2.0)), [0, 2]);
/// assert_eq!(grid.indices_near(Rect::new(-9.0, -9.0, 99.0, 99.0)), [0, 1, 2, 3]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PointGrid {
    /// The least and greatest coordinates of the points.
    bounds: Rect,
    /// The number of cells along each axis.
    side: usize,
    /// The number of points, the ones that are not finite included.
    count: usize,
    /// Where each cell's indices start in `sorted`, row by row, and where the last cell's end.
    starts: Vec<u32>,
    /// The indices of the points, cell by cell, ascending inside a cell.
    sorted: Vec<u32>,
    /// The cell of each point, or `u32::MAX` for one that is not finite.
    cells: Vec<u32>,
}

impl PointGrid {
    /// Sorts `points` into `side` by `side` cells over their extent.
    ///
    /// Points with a non-finite coordinate are left out. About as many
    /// cells as a chart has distinct places serves well, such as a `side`
    /// of 256. Zero cells count as one.
    ///
    /// # Panics
    ///
    /// Panics if there are more points than `u32::MAX`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Rect, search::PointGrid};
    ///
    /// let grid = PointGrid::new([(0.0, 0.0), (f64::NAN, 1.0), (4.0, 2.0)], 16);
    /// assert_eq!(grid.indices_near(Rect::new(-1.0, -1.0, 5.0, 3.0)), [0, 2]);
    /// ```
    pub fn new(points: impl IntoIterator<Item = impl Into<Point>>, side: usize) -> Self {
        let side = side.max(1);
        let points: Vec<Point> = points.into_iter().map(Into::into).collect();
        assert!(
            u32::try_from(points.len()).is_ok(),
            "too many points for a PointGrid"
        );
        let finite = || points.iter().filter(|point| point.is_finite());
        let nothing = Rect::new(
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        let bounds = finite().fold(nothing, |bounds, point| {
            let (least, greatest) = (bounds.origin(), Point::new(bounds.x1, bounds.y1));
            let least = Point::new(least.x.min(point.x), least.y.min(point.y));
            let greatest = Point::new(greatest.x.max(point.x), greatest.y.max(point.y));
            Rect::from_points(least, greatest)
        });
        let mut grid = Self {
            bounds,
            side,
            count: points.len(),
            starts: vec![0; side * side + 1],
            sorted: Vec::new(),
            cells: Vec::new(),
        };
        let cell_of = |point: &Point| {
            let cell = point.is_finite().then(|| grid.cell_of(*point) as u32);
            cell.unwrap_or(u32::MAX)
        };
        grid.cells = points.iter().map(cell_of).collect();
        // A counting sort: count each cell, turn the counts into starts, then place each index.
        for point in finite() {
            let cell = grid.cell_of(*point);
            grid.starts[cell + 1] += 1;
        }
        for cell in 0..side * side {
            grid.starts[cell + 1] += grid.starts[cell];
        }
        let mut next = grid.starts.clone();
        grid.sorted = vec![0; *grid.starts.last().unwrap_or(&0) as usize];
        for (index, point) in points
            .iter()
            .enumerate()
            .filter(|(_, point)| point.is_finite())
        {
            let cell = grid.cell_of(*point);
            grid.sorted[next[cell] as usize] = index as u32;
            next[cell] += 1;
        }
        grid
    }

    /// Returns the indices of the points in every cell that `area` touches, ascending.
    ///
    /// Every point inside `area` is among them, and so are some just outside
    /// it, up to a cell away. The indices are in the order the points were
    /// given, which a chart that draws later points over earlier ones needs.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Rect, search::PointGrid};
    ///
    /// let points = (0..100).map(|step| (f64::from(step % 10), f64::from(step / 10)));
    /// let grid = PointGrid::new(points, 10);
    /// let corner = grid.indices_near(Rect::new(0.0, 0.0, 1.5, 0.5));
    /// assert_eq!(corner, [0, 1]);
    /// ```
    pub fn indices_near(&self, area: Rect) -> Vec<usize> {
        let area = area.abs();
        if self.sorted.is_empty() || !area.is_finite() {
            return Vec::new();
        }
        let covers =
            |from: f64, to: f64, least: f64, greatest: f64| from <= least && to >= greatest;
        let all = covers(area.x0, area.x1, self.bounds.x0, self.bounds.x1)
            && covers(area.y0, area.y1, self.bounds.y0, self.bounds.y1);
        if all && self.sorted.len() == self.count {
            return (0..self.count).collect();
        }
        let misses = area.x1 < self.bounds.x0
            || area.x0 > self.bounds.x1
            || area.y1 < self.bounds.y0
            || area.y0 > self.bounds.y1;
        if misses {
            return Vec::new();
        }
        let (first_column, first_row) = self.column_and_row(Point::new(area.x0, area.y0));
        let (last_column, last_row) = self.column_and_row(Point::new(area.x1, area.y1));
        let held = |row: usize| {
            let first = self.starts[row * self.side + first_column] as usize;
            first..self.starts[row * self.side + last_column + 1] as usize
        };
        let found: usize = (first_row..=last_row).map(|row| held(row).len()).sum();
        if found > self.count / LARGE_SHARE {
            // Many points: one pass over all of them finds the same ones, in order, without a sort.
            let touched = |cell: u32| {
                let (column, row) = (cell as usize % self.side, cell as usize / self.side);
                (first_column..=last_column).contains(&column)
                    && (first_row..=last_row).contains(&row)
            };
            let touched: Vec<bool> = (0..(self.side * self.side) as u32).map(touched).collect();
            let near = |(_, cell): &(usize, &u32)| touched.get(**cell as usize) == Some(&true);
            let cells = self.cells.iter().enumerate();
            return cells.filter(near).map(|(index, _)| index).collect();
        }
        let mut indices = Vec::with_capacity(found);
        for row in first_row..=last_row {
            indices.extend(self.sorted[held(row)].iter().map(|index| *index as usize));
        }
        // Each cell is ascending already, and a stable sort merges such runs quickly.
        indices.sort();
        indices
    }

    /// Returns the column and row of the cell that holds `point`, or the nearest cell to it.
    fn column_and_row(&self, point: Point) -> (usize, usize) {
        let along = |at: f64, least: f64, length: f64| {
            let share = if length > 0.0 {
                (at - least) / length
            } else {
                0.0
            };
            ((share * self.side as f64) as usize).min(self.side - 1)
        };
        (
            along(point.x, self.bounds.x0, self.bounds.width()),
            along(point.y, self.bounds.y0, self.bounds.height()),
        )
    }

    fn cell_of(&self, point: Point) -> usize {
        let (column, row) = self.column_and_row(point);
        row * self.side + column
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_handles_one_element_and_targets_past_either_end() {
        let position = |value: &f64| *value;
        assert_eq!(nearest(&[5.0], position, -100.0), Some(0));
        assert_eq!(nearest(&[5.0], position, 100.0), Some(0));
        assert_eq!(nearest(&[1.0, 2.0, 3.0], position, -1.0), Some(0));
        assert_eq!(nearest(&[1.0, 2.0, 3.0], position, 9.0), Some(2));
    }

    #[test]
    fn nearest_breaks_a_tie_toward_the_later_element() {
        assert_eq!(nearest(&[1.0, 2.0], |value| *value, 1.5), Some(1));
    }

    #[test]
    fn nearest_has_no_answer_for_nan() {
        assert_eq!(nearest(&[1.0, 2.0], |value| *value, f64::NAN), None);
    }

    #[test]
    fn nearest_reads_positions_through_the_accessor() {
        struct Day {
            x: f64,
        }
        let days = [Day { x: 0.0 }, Day { x: 10.0 }, Day { x: 30.0 }];
        assert_eq!(nearest(&days, |day| day.x, 19.0), Some(1));
        assert_eq!(nearest(&days, |day| day.x, 21.0), Some(2));
    }

    #[test]
    fn nearest_point_respects_the_distance_limit() {
        let points = [Point::new(0.0, 0.0), Point::new(10.0, 0.0)];
        assert_eq!(nearest_point(&points, Point::new(4.0, 3.0), 5.0), Some(0));
        assert_eq!(nearest_point(&points, Point::new(4.0, 3.0), 4.9), None);
        assert_eq!(nearest_point(&points, Point::new(6.0, 0.0), 100.0), Some(1));
        assert_eq!(nearest_point(&points, Point::new(5.0, 0.0), 100.0), Some(0));
    }

    #[test]
    fn nearest_point_passes_over_non_finite_points_and_limits() {
        let points = [(f64::NAN, 0.0), (1.0, 1.0)];
        assert_eq!(nearest_point(&points, Point::new(0.0, 0.0), 5.0), Some(1));
        assert_eq!(nearest_point(&points, Point::new(0.0, 0.0), f64::NAN), None);
        assert_eq!(nearest_point(&points, Point::new(0.0, 0.0), -5.0), None);
        assert_eq!(nearest_point::<Point>(&[], Point::ZERO, 5.0), None);
        assert_eq!(
            nearest_point(&points, Point::new(0.0, 0.0), f64::INFINITY),
            Some(1)
        );
    }

    fn scattered(count: usize) -> Vec<(f64, f64)> {
        let place = |step: usize| {
            let turn = step as f64 * 0.618_033_988_75;
            (
                turn.sin() * (step % 97) as f64,
                turn.cos() * (step % 89) as f64,
            )
        };
        (0..count).map(place).collect()
    }

    #[test]
    fn the_points_near_an_area_hold_every_point_inside_it_in_order() {
        let points = scattered(5000);
        let grid = PointGrid::new(points.iter().copied(), 32);
        for area in [
            Rect::new(-10.0, -10.0, 10.0, 10.0),
            Rect::new(20.0, -80.0, 90.0, -30.0),
            Rect::new(-200.0, 0.0, 0.0, 200.0),
            Rect::new(3.0, 3.0, 3.5, 3.5),
        ] {
            let near = grid.indices_near(area);
            assert!(near.is_sorted());
            let inside = |index: &usize| area.contains(Point::from(points[*index]));
            let expected: Vec<usize> = (0..points.len()).filter(inside).collect();
            assert!(
                expected
                    .iter()
                    .all(|index| near.binary_search(index).is_ok())
            );
            assert!(near.len() < points.len());
        }
    }

    #[test]
    fn a_large_share_of_the_points_is_found_as_a_small_one_is() {
        let points = scattered(5000);
        let grid = PointGrid::new(points.iter().copied(), 32);
        // The gather and sort of a small share, applied to any area.
        let by_cells = |area: Rect| {
            let (first_column, first_row) = grid.column_and_row(Point::new(area.x0, area.y0));
            let (last_column, last_row) = grid.column_and_row(Point::new(area.x1, area.y1));
            let in_cells = |index: &usize| {
                let (column, row) = grid.column_and_row(Point::from(points[*index]));
                (first_column..=last_column).contains(&column)
                    && (first_row..=last_row).contains(&row)
            };
            (0..points.len()).filter(in_cells).collect::<Vec<_>>()
        };
        let (large, small) = (
            Rect::new(-90.0, -80.0, 40.0, 80.0),
            Rect::new(3.0, 3.0, 9.0, 9.0),
        );
        assert!(grid.indices_near(large).len() > 5000 / LARGE_SHARE);
        assert!(grid.indices_near(small).len() < 5000 / LARGE_SHARE);
        assert_eq!(grid.indices_near(large), by_cells(large));
        assert_eq!(grid.indices_near(small), by_cells(small));
    }

    #[test]
    fn an_area_over_all_points_gives_all_and_one_beside_them_none() {
        let points = scattered(500);
        let grid = PointGrid::new(points.iter().copied(), 8);
        let all = grid.indices_near(Rect::new(-1e3, -1e3, 1e3, 1e3));
        assert_eq!(all, (0..500).collect::<Vec<_>>());
        assert_eq!(grid.indices_near(Rect::new(500.0, 0.0, 600.0, 10.0)), []);
        assert_eq!(grid.indices_near(Rect::new(f64::NAN, 0.0, 600.0, 10.0)), []);
    }

    #[test]
    fn points_that_are_not_finite_or_all_alike_are_handled() {
        let gapped = [
            (1.0, 1.0),
            (f64::NAN, 2.0),
            (3.0, f64::INFINITY),
            (4.0, 4.0),
        ];
        let grid = PointGrid::new(gapped, 4);
        assert_eq!(grid.indices_near(Rect::new(0.0, 0.0, 9.0, 9.0)), [0, 3]);
        let alike = PointGrid::new([(2.0, 2.0); 5], 4);
        assert_eq!(
            alike.indices_near(Rect::new(1.0, 1.0, 3.0, 3.0)),
            [0, 1, 2, 3, 4]
        );
        let none = PointGrid::new(Vec::<(f64, f64)>::new(), 0);
        assert_eq!(none.indices_near(Rect::new(0.0, 0.0, 1.0, 1.0)), []);
    }
}
