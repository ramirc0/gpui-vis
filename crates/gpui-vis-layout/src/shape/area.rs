//! After d3-shape's `area.js`.

use kurbo::{BezPath, Point};

use super::Curve;
use super::curve::{Run, Writer};

/// Returns the region between `points` and the horizontal line at `baseline`.
///
/// `baseline` is a y position. Pass the scaled zero, such as `y.at(0.0)`.
/// A point with a non-finite coordinate is a gap, as in [`line`](super::line).
/// The region ends before the gap and a new one starts after it.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Curve, area};
///
/// let path = area([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], 0.0, Curve::Linear);
/// assert_eq!(path.to_svg(), "M0,1 L2,3 L4,5 L4,0 L2,0 L0,0 Z");
/// ```
pub fn area(
    points: impl IntoIterator<Item = impl Into<Point>>,
    baseline: f64,
    curve: Curve,
) -> BezPath {
    let edges = points.into_iter().map(|point| {
        let point = point.into();
        (Point::new(point.x, baseline), point)
    });
    between(edges, curve)
}

/// Returns the region between two runs of points, such as a band around a line.
///
/// The path follows `upper` forward and returns along `lower`. The two are
/// paired in order, and the longer one is cut to the length of the shorter.
/// A pair with a non-finite coordinate in either point is a gap.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Curve, area_between};
///
/// let low = [(0.0, 1.0), (2.0, 2.0)];
/// let high = [(0.0, 4.0), (2.0, 6.0)];
/// let path = area_between(low, high, Curve::Linear);
/// assert_eq!(path.to_svg(), "M0,4 L2,6 L2,2 L0,1 Z");
/// ```
pub fn area_between(
    lower: impl IntoIterator<Item = impl Into<Point>>,
    upper: impl IntoIterator<Item = impl Into<Point>>,
    curve: Curve,
) -> BezPath {
    let edges = lower
        .into_iter()
        .zip(upper)
        .map(|(lower, upper)| (lower.into(), upper.into()));
    between(edges, curve)
}

fn between(edges: impl Iterator<Item = (Point, Point)>, curve: Curve) -> BezPath {
    let mut path = BezPath::new();
    let mut writer = curve.writer();
    let mut base = Vec::new();
    for (lower, upper) in edges {
        if lower.is_finite() && upper.is_finite() {
            if base.is_empty() {
                writer.line_start(Run::Top);
            }
            writer.point(&mut path, upper);
            base.push(lower);
        } else {
            close(&mut *writer, &mut path, &mut base);
        }
    }
    close(&mut *writer, &mut path, &mut base);
    path
}

/// Ends the first edge of a region, then writes `base` in reverse as the second.
fn close(writer: &mut dyn Writer, path: &mut BezPath, base: &mut Vec<Point>) {
    if base.is_empty() {
        return;
    }
    writer.line_end(path);
    writer.line_start(Run::Base);
    for point in base.drain(..).rev() {
        writer.point(path, point);
    }
    writer.line_end(path);
}
