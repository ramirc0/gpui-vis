//! After d3-shape's `curve/radial.js`.

use kurbo::Point;

/// Returns the point at `angle` and `radius` from the origin.
///
/// The angle is in radians. It is zero at twelve o'clock and grows clockwise,
/// as in d3. Map polar data through this, then pass the points to
/// [`line`](super::line) or [`area_between`](super::area_between) to draw a
/// radial line or a radial area.
///
/// # Examples
///
/// ```
/// use std::f64::consts::FRAC_PI_2;
///
/// use gpui_vis_layout::shape::polar;
///
/// let up = polar(0.0, 10.0);
/// assert_eq!((up.x, up.y), (0.0, -10.0));
/// let right = polar(FRAC_PI_2, 10.0);
/// assert!((right.x - 10.0).abs() < 1e-12 && right.y.abs() < 1e-12);
/// ```
pub fn polar(angle: f64, radius: f64) -> Point {
    Point::new(radius * angle.sin(), radius * -angle.cos())
}
