//! Fewer points for a line that has many per pixel.

use kurbo::Point;

/// The points of one pixel column, in the order they came.
struct Column {
    /// The floor of each point's x.
    x: f64,
    count: usize,
    first: Point,
    /// The point with the least y, and its place in the column.
    least: (usize, Point),
    greatest: (usize, Point),
    last: Point,
}

impl Column {
    fn starting_at(point: Point) -> Self {
        Self {
            x: point.x.floor(),
            count: 1,
            first: point,
            least: (0, point),
            greatest: (0, point),
            last: point,
        }
    }

    fn add(&mut self, point: Point) {
        if point.y < self.least.1.y {
            self.least = (self.count, point);
        }
        if point.y > self.greatest.1.y {
            self.greatest = (self.count, point);
        }
        self.last = point;
        self.count += 1;
    }

    /// Appends the first, least, greatest and last points, each once, in the order they came.
    fn keep(self, kept: &mut Vec<Point>) {
        let (early, late) = if self.least.0 <= self.greatest.0 {
            (self.least, self.greatest)
        } else {
            (self.greatest, self.least)
        };
        let mut places = [(0, self.first), early, late, (self.count - 1, self.last)].to_vec();
        places.dedup_by_key(|(place, _)| *place);
        kept.extend(places.into_iter().map(|(_, point)| point));
    }
}

/// Returns the points a line needs to look the same, at most four per pixel column.
///
/// The points are positions in pixels, such as the output of two scales. A
/// column is one pixel wide in x. Of the consecutive points that fall in one
/// column, the first, the lowest, the highest and the last are kept, in their
/// order. A line through them has the same extent in every column and looks
/// close to the full one, so a line through a million points costs no more to
/// draw than one through a few thousand.
///
/// A point with a non-finite coordinate is kept, because it is a gap in
/// [`line`](super::line). The result suits [`Curve::Linear`](super::Curve::Linear).
/// A smooth curve bends differently through fewer points.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::thinned;
///
/// let dense = [(0.1, 5.0), (0.2, 9.0), (0.4, 7.0), (0.6, 1.0), (0.9, 4.0), (1.5, 3.0)];
/// let kept = thinned(dense);
/// let expected = [(0.1, 5.0), (0.2, 9.0), (0.6, 1.0), (0.9, 4.0), (1.5, 3.0)];
/// assert_eq!(kept, expected.map(kurbo::Point::from));
/// ```
pub fn thinned(points: impl IntoIterator<Item = impl Into<Point>>) -> Vec<Point> {
    let mut kept = Vec::new();
    let mut column: Option<Column> = None;
    for point in points {
        let point = point.into();
        match &mut column {
            Some(column) if point.is_finite() && column.x == point.x.floor() => column.add(point),
            _ => {
                if let Some(column) = column.take() {
                    column.keep(&mut kept);
                }
                if point.is_finite() {
                    column = Some(Column::starting_at(point));
                } else {
                    kept.push(point);
                }
            }
        }
    }
    if let Some(column) = column {
        column.keep(&mut kept);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(pairs: &[(f64, f64)]) -> Vec<Point> {
        pairs.iter().copied().map(Point::from).collect()
    }

    #[test]
    fn nothing_gives_nothing() {
        assert_eq!(thinned(points(&[])), []);
    }

    #[test]
    fn points_in_columns_of_their_own_are_all_kept() {
        let sparse = points(&[(0.0, 1.0), (1.0, 5.0), (2.5, 2.0), (7.0, 3.0)]);
        assert_eq!(thinned(sparse.clone()), sparse);
    }

    #[test]
    fn a_column_keeps_its_first_lowest_highest_and_last_point() {
        let column = [
            (3.0, 5.0),
            (3.1, 6.0),
            (3.2, 2.0),
            (3.3, 4.0),
            (3.4, 8.0),
            (3.5, 7.0),
            (3.9, 5.5),
        ];
        let kept = [(3.0, 5.0), (3.2, 2.0), (3.4, 8.0), (3.9, 5.5)];
        assert_eq!(thinned(points(&column)), points(&kept));
    }

    #[test]
    fn the_highest_point_comes_first_when_it_came_first() {
        let column = [(3.0, 5.0), (3.1, 9.0), (3.2, 6.0), (3.3, 1.0), (3.4, 4.0)];
        let kept = [(3.0, 5.0), (3.1, 9.0), (3.3, 1.0), (3.4, 4.0)];
        assert_eq!(thinned(points(&column)), points(&kept));
    }

    #[test]
    fn a_point_that_plays_two_parts_is_kept_once() {
        let rising = [(0.0, 1.0), (0.2, 2.0), (0.4, 3.0), (0.6, 4.0)];
        assert_eq!(thinned(points(&rising)), points(&[(0.0, 1.0), (0.6, 4.0)]));
        let flat = [(0.0, 1.0), (0.2, 1.0), (0.4, 1.0)];
        assert_eq!(thinned(points(&flat)), points(&[(0.0, 1.0), (0.4, 1.0)]));
        assert_eq!(thinned(points(&[(0.5, 1.0)])), points(&[(0.5, 1.0)]));
    }

    #[test]
    fn a_column_ends_where_x_leaves_it_in_either_direction() {
        let back_and_forth = [
            (1.2, 0.0),
            (1.4, 1.0),
            (0.8, 2.0),
            (0.6, 3.0),
            (0.4, 9.0),
            (1.5, 4.0),
        ];
        let kept = [(1.2, 0.0), (1.4, 1.0), (0.8, 2.0), (0.4, 9.0), (1.5, 4.0)];
        assert_eq!(thinned(points(&back_and_forth)), points(&kept));
    }

    #[test]
    fn negative_positions_use_the_floor() {
        let around_zero = [
            (-0.6, 1.0),
            (-0.4, 2.0),
            (-0.2, 3.0),
            (0.2, 4.0),
            (0.4, 5.0),
            (0.6, 6.0),
        ];
        let kept = [(-0.6, 1.0), (-0.2, 3.0), (0.2, 4.0), (0.6, 6.0)];
        assert_eq!(thinned(points(&around_zero)), points(&kept));
    }

    #[test]
    fn a_gap_is_kept_and_ends_its_column() {
        let gapped = [
            (0.1, 1.0),
            (0.2, 5.0),
            (0.3, 3.0),
            (0.4, f64::NAN),
            (0.5, 2.0),
            (0.6, 7.0),
            (0.7, 4.0),
        ];
        let kept = thinned(points(&gapped));
        assert_eq!(kept.len(), 7);
        assert_eq!(kept[..3], points(&gapped[..3]));
        assert!(kept[3].y.is_nan());
        assert_eq!(kept[4..], points(&gapped[4..]));

        let longer = [
            (0.1, 1.0),
            (0.2, 2.0),
            (0.3, 3.0),
            (f64::INFINITY, 0.0),
            (0.5, 2.0),
        ];
        let kept = thinned(points(&longer));
        assert_eq!(kept[..2], points(&[(0.1, 1.0), (0.3, 3.0)]));
        assert_eq!(kept.len(), 4);
    }

    #[test]
    fn a_long_line_keeps_at_most_four_points_per_column_and_its_extremes() {
        let wave = |step: usize| {
            let x = step as f64 * 800.0 / 1_000_000.0;
            Point::new(x, (step as f64 * 0.37).sin() * (step % 97) as f64)
        };
        let dense: Vec<Point> = (0..1_000_000).map(wave).collect();
        let kept = thinned(dense.clone());
        assert!(kept.len() <= 4 * 800);
        let extent = |points: &[Point]| {
            let ys = points.iter().map(|point| point.y);
            (
                ys.clone().fold(f64::INFINITY, f64::min),
                ys.fold(f64::NEG_INFINITY, f64::max),
            )
        };
        assert_eq!(extent(&kept), extent(&dense));
        assert_eq!((kept[0], kept[kept.len() - 1]), (dense[0], dense[999_999]));
    }
}
