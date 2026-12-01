//! After d3-shape's `arc.js`.

use std::f64::consts::{FRAC_PI_2, TAU};

use kurbo::{BezPath, Point, Vec2};

use super::arc::arc;

/// The least radius and the least angle that count, as in d3-shape.
const EPSILON: f64 = 1e-12;

/// Reports whether a radius or an angle is large enough to draw. NaN is not.
fn counts(amount: f64) -> bool {
    amount > EPSILON
}

/// A slice of a disc or of a ring, about the origin: a pie slice, a donut
/// segment or a radial bar.
///
/// Angles are in radians. They are zero at twelve o'clock and grow clockwise,
/// as in [`polar`](super::polar). A span of a whole turn or more is a full
/// disc or ring.
///
/// # Examples
///
/// ```
/// use std::f64::consts::FRAC_PI_2;
///
/// use gpui_vis_layout::shape::Sector;
///
/// let quarter = Sector::new(50.0, 100.0, 0.0, FRAC_PI_2);
/// let bounds = kurbo::Shape::bounding_box(&quarter.path());
/// assert!((bounds.x1 - 100.0).abs() < 1e-3 && (bounds.y0 + 100.0).abs() < 1e-3);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sector {
    inner_radius: f64,
    outer_radius: f64,
    start_angle: f64,
    end_angle: f64,
}

impl Sector {
    /// Creates the sector between two radii and two angles.
    ///
    /// An inner radius of zero gives a pie slice. The two radii may come in
    /// either order. An end angle below the start angle runs anticlockwise.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::PI;
    ///
    /// use gpui_vis_layout::shape::Sector;
    ///
    /// let half_disc = Sector::new(0.0, 10.0, 0.0, PI);
    /// assert!((kurbo::Shape::area(&half_disc.path()) - 50.0 * PI).abs() < 1e-2);
    /// ```
    pub fn new(inner_radius: f64, outer_radius: f64, start_angle: f64, end_angle: f64) -> Self {
        Self {
            inner_radius,
            outer_radius,
            start_angle,
            end_angle,
        }
    }

    /// Returns the sector's outline as a closed path.
    ///
    /// A ring is two subpaths that run in opposite directions, so a nonzero
    /// fill leaves the hole empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::FRAC_PI_2;
    ///
    /// use gpui_vis_layout::shape::Sector;
    /// use kurbo::{PathEl, Point};
    ///
    /// let path = Sector::new(0.0, 10.0, 0.0, FRAC_PI_2).path();
    /// let [.., corner, close] = path.elements() else { panic!() };
    /// assert_eq!(*corner, PathEl::LineTo(Point::ORIGIN));
    /// assert_eq!(*close, PathEl::ClosePath);
    /// ```
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        let inner = self.inner_radius.min(self.outer_radius);
        let outer = self.inner_radius.max(self.outer_radius);
        let start = self.start_angle - FRAC_PI_2;
        let end = self.end_angle - FRAC_PI_2;
        let span = (end - start).abs();
        let clockwise = end > start;

        if !counts(outer) {
            path.move_to(Point::ORIGIN);
        } else if span > TAU - EPSILON {
            path.move_to((outer * Vec2::from_angle(start)).to_point());
            arc(&mut path, Point::ORIGIN, outer, start, end, !clockwise);
            if counts(inner) {
                path.move_to((inner * Vec2::from_angle(end)).to_point());
                arc(&mut path, Point::ORIGIN, inner, end, start, clockwise);
            }
        } else {
            path.move_to((outer * Vec2::from_angle(start)).to_point());
            arc(&mut path, Point::ORIGIN, outer, start, end, !clockwise);
            if counts(inner) {
                arc(&mut path, Point::ORIGIN, inner, end, start, clockwise);
            } else {
                path.line_to((inner * Vec2::from_angle(end)).to_point());
            }
        }
        path.close_path();
        path
    }

    /// Returns the middle of the sector: the point halfway between its radii
    /// and halfway between its angles. A label fits there.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::PI;
    ///
    /// use gpui_vis_layout::shape::Sector;
    ///
    /// let middle = Sector::new(0.0, 100.0, 0.0, PI).centroid();
    /// assert!((middle.x - 50.0).abs() < 1e-9 && middle.y.abs() < 1e-9);
    /// ```
    pub fn centroid(&self) -> Point {
        let radius = (self.inner_radius + self.outer_radius) / 2.0;
        let angle = (self.start_angle + self.end_angle) / 2.0 - FRAC_PI_2;
        (radius * Vec2::from_angle(angle)).to_point()
    }
}
