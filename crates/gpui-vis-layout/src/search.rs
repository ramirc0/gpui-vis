//! Finding the datum nearest to a position, for hover.

use kurbo::Point;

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
}
