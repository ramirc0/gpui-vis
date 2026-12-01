//! After d3-path's `arc`.

use std::f64::consts::TAU;

use kurbo::{Arc, BezPath, Point, Vec2};

/// The largest distance between a circular arc and the cubics that stand in for it.
const TOLERANCE: f64 = 1e-4;

/// The least distance and the least angle that count, as in d3-path.
const EPSILON: f64 = 1e-6;

/// Appends the arc of the circle about `center` from angle `start` to angle `end`.
///
/// Angles are in radians from the positive x axis and grow clockwise on a
/// screen. A line joins the path's last point to the arc's first one. A span
/// of a whole turn or more draws the circle once.
pub(crate) fn arc(
    path: &mut BezPath,
    center: Point,
    radius: f64,
    start: f64,
    end: f64,
    anticlockwise: bool,
) {
    let from = center + radius * Vec2::from_angle(start);
    match path.current_position() {
        None => path.move_to(from),
        Some(last) if (last.x - from.x).abs() > EPSILON || (last.y - from.y).abs() > EPSILON => {
            path.line_to(from);
        }
        Some(_) => {}
    }
    if radius == 0.0 || radius.is_nan() {
        return;
    }
    let mut span = if anticlockwise {
        start - end
    } else {
        end - start
    };
    if span < 0.0 {
        span = span % TAU + TAU;
    }
    if span > TAU {
        span = TAU;
    }
    if span > EPSILON {
        let sweep = if anticlockwise { -span } else { span };
        path.extend(Arc::new(center, (radius, radius), start, sweep, 0.0).append_iter(TOLERANCE));
    }
}
