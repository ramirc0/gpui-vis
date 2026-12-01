//! After d3-shape's `line.js`.

use kurbo::{BezPath, Point};

use super::Curve;
use super::curve::Run;

/// Returns the path through `points`, joined by `curve`.
///
/// A point with a non-finite coordinate is a gap: the path ends before it and
/// restarts after it. Map a missing value to `f64::NAN` to leave a hole.
/// A point isolated by gaps becomes a closed, zero-length subpath, which a
/// round or square line cap draws as a dot.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Curve, line};
///
/// let path = line([(0.0, 1.0), (2.0, 3.0), (4.0, 5.0)], Curve::Linear);
/// assert_eq!(path.to_svg(), "M0,1 L2,3 L4,5");
/// ```
pub fn line(points: impl IntoIterator<Item = impl Into<Point>>, curve: Curve) -> BezPath {
    let mut path = BezPath::new();
    let mut writer = curve.writer();
    let mut drawing = false;
    for point in points {
        let point = point.into();
        if point.is_finite() != drawing {
            drawing = !drawing;
            if drawing {
                writer.line_start(Run::Line);
            } else {
                writer.line_end(&mut path);
            }
        }
        if drawing {
            writer.point(&mut path, point);
        }
    }
    if drawing {
        writer.line_end(&mut path);
    }
    path
}
