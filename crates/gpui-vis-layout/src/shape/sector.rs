//! After d3-shape's `arc.js`.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use kurbo::{BezPath, Point, Vec2};

use super::arc::arc;
use crate::javascript;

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
    corner_radius: f64,
    pad_angle: f64,
    pad_radius: Option<f64>,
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
            corner_radius: 0.0,
            pad_angle: 0.0,
            pad_radius: None,
        }
    }

    /// Rounds the sector's corners with circles of `radius`.
    ///
    /// The radius is cut to half the distance between the sector's radii.
    /// It shrinks further where the sector is too narrow for it.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::FRAC_PI_2;
    ///
    /// use gpui_vis_layout::shape::Sector;
    ///
    /// let square = Sector::new(50.0, 100.0, 0.0, FRAC_PI_2);
    /// let rounded = square.corner_radius(5.0);
    /// assert!(kurbo::Shape::area(&rounded.path()) < kurbo::Shape::area(&square.path()));
    /// ```
    pub fn corner_radius(mut self, radius: f64) -> Self {
        self.corner_radius = radius;
        self
    }

    /// Leaves a gap of `angle` radians between this sector and its
    /// neighbors, half on each side.
    ///
    /// The gap has parallel edges: the sides are moved inward by the same
    /// distance at every radius. That distance is the pad angle times the
    /// [`pad_radius`](Self::pad_radius). [`Pie`](super::Pie) reserves the
    /// angle, so the sectors of its slices are padded already.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::FRAC_PI_2;
    ///
    /// use gpui_vis_layout::shape::Sector;
    ///
    /// let whole = Sector::new(50.0, 100.0, 0.0, FRAC_PI_2);
    /// let padded = whole.pad_angle(0.1);
    /// assert!(kurbo::Shape::area(&padded.path()) < kurbo::Shape::area(&whole.path()));
    /// ```
    pub fn pad_angle(mut self, angle: f64) -> Self {
        self.pad_angle = angle;
        self
    }

    /// Sets the radius at which the [`pad_angle`](Self::pad_angle) is
    /// measured. The default is the root of the sum of the squared radii.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::FRAC_PI_2;
    ///
    /// use gpui_vis_layout::shape::Sector;
    ///
    /// let padded = Sector::new(50.0, 100.0, 0.0, FRAC_PI_2).pad_angle(0.1);
    /// let wider = padded.pad_radius(200.0);
    /// assert!(kurbo::Shape::area(&wider.path()) < kurbo::Shape::area(&padded.path()));
    /// ```
    pub fn pad_radius(mut self, radius: f64) -> Self {
        self.pad_radius = Some(radius);
        self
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
            self.partial(&mut path, inner, outer, start, end);
        }
        path.close_path();
        path
    }

    /// Writes a sector that spans less than a whole turn. The angles count from the x axis.
    fn partial(&self, path: &mut BezPath, inner: f64, outer: f64, start: f64, end: f64) {
        let span = (end - start).abs();
        let clockwise = end > start;
        let (mut outer_start, mut outer_end) = (start, end);
        let (mut inner_start, mut inner_end) = (start, end);
        let (mut inner_span, mut outer_span) = (span, span);

        let half_pad = self.pad_angle / 2.0;
        if counts(half_pad) {
            let pad_radius = self.pad_radius.unwrap_or_else(|| inner.hypot(outer));
            if counts(pad_radius) {
                let middle = (start + end) / 2.0;
                let toward_end = if clockwise { 1.0 } else { -1.0 };
                let inner_pad = asin(pad_radius / inner * half_pad.sin());
                let outer_pad = asin(pad_radius / outer * half_pad.sin());
                inner_span -= inner_pad * 2.0;
                if counts(inner_span) {
                    inner_start += inner_pad * toward_end;
                    inner_end -= inner_pad * toward_end;
                } else {
                    (inner_span, inner_start, inner_end) = (0.0, middle, middle);
                }
                outer_span -= outer_pad * 2.0;
                if counts(outer_span) {
                    outer_start += outer_pad * toward_end;
                    outer_end -= outer_pad * toward_end;
                } else {
                    (outer_span, outer_start, outer_end) = (0.0, middle, middle);
                }
            }
        }

        let outer_from = outer * Vec2::from_angle(outer_start);
        let outer_to = outer * Vec2::from_angle(outer_end);
        let inner_from = inner * Vec2::from_angle(inner_start);
        let inner_to = inner * Vec2::from_angle(inner_end);

        let corner = ((outer - inner).abs() / 2.0).min(self.corner_radius);
        let (mut inner_corner, mut outer_corner) = (corner, corner);
        // A narrow sector has less room for a corner than its ring's width suggests.
        if counts(corner) && span < PI {
            match intersection(outer_from, inner_from, outer_to, inner_to) {
                Some(apex) => {
                    let (a, b) = (outer_from - apex, outer_to - apex);
                    let half = acos(a.dot(b) / (a.hypot() * b.hypot())) / 2.0;
                    let (reach, apex_radius) = (1.0 / half.sin(), apex.hypot());
                    inner_corner = javascript::min(corner, (inner - apex_radius) / (reach - 1.0));
                    outer_corner = javascript::min(corner, (outer - apex_radius) / (reach + 1.0));
                }
                None => (inner_corner, outer_corner) = (0.0, 0.0),
            }
        }

        if !counts(outer_span) {
            path.move_to(outer_from.to_point());
        } else if counts(outer_corner) {
            let first = Corner::new(inner_from, outer_from, outer, outer_corner, clockwise);
            let second = Corner::new(outer_to, inner_to, outer, outer_corner, clockwise);
            path.move_to(first.center + first.to_side);
            if outer_corner < corner {
                // The two corners have merged into one arc.
                let (from, to) = (first.to_side.atan2(), second.to_side.atan2());
                arc(path, first.center, outer_corner, from, to, !clockwise);
            } else {
                first.round(path, outer_corner, true, !clockwise);
                let from = (first.center.to_vec2() + first.to_ring).atan2();
                let to = (second.center.to_vec2() + second.to_ring).atan2();
                arc(path, Point::ORIGIN, outer, from, to, !clockwise);
                second.round(path, outer_corner, false, !clockwise);
            }
        } else {
            path.move_to(outer_from.to_point());
            arc(
                path,
                Point::ORIGIN,
                outer,
                outer_start,
                outer_end,
                !clockwise,
            );
        }

        if !counts(inner) || !counts(inner_span) {
            path.line_to(inner_to.to_point());
        } else if counts(inner_corner) {
            let first = Corner::new(inner_to, outer_to, inner, -inner_corner, clockwise);
            let second = Corner::new(outer_from, inner_from, inner, -inner_corner, clockwise);
            path.line_to(first.center + first.to_side);
            if inner_corner < corner {
                let (from, to) = (first.to_side.atan2(), second.to_side.atan2());
                arc(path, first.center, inner_corner, from, to, !clockwise);
            } else {
                first.round(path, inner_corner, true, !clockwise);
                let from = (first.center.to_vec2() + first.to_ring).atan2();
                let to = (second.center.to_vec2() + second.to_ring).atan2();
                arc(path, Point::ORIGIN, inner, from, to, clockwise);
                second.round(path, inner_corner, false, !clockwise);
            }
        } else {
            arc(
                path,
                Point::ORIGIN,
                inner,
                inner_end,
                inner_start,
                clockwise,
            );
        }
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

/// The circle that rounds one corner of a sector. d3 calls this `cornerTangents`.
struct Corner {
    center: Point,
    /// From the center to where the circle touches the sector's straight side.
    to_side: Vec2,
    /// From the center to where the circle touches the ring.
    to_ring: Vec2,
}

impl Corner {
    /// Fits a circle of `radius` between the side from `from` to `to` and the ring of `ring_radius`.
    ///
    /// A negative radius puts the circle outside the ring, which is where a
    /// corner of the inner ring sits.
    fn new(from: Vec2, to: Vec2, ring_radius: f64, radius: f64, clockwise: bool) -> Self {
        let side = from - to;
        let scale = if clockwise { radius } else { -radius } / side.hypot();
        let offset = Vec2::new(scale * side.y, -scale * side.x);
        // The side moved inward by the radius. The center lies on it.
        let (start, end) = (from + offset, to + offset);
        let middle = (start + end) / 2.0;
        let along = end - start;
        let length_squared = along.hypot2();
        let reach = ring_radius - radius;
        let cross = start.cross(end);
        let sign = if along.y < 0.0 { -1.0 } else { 1.0 };
        let root = sign
            * (reach * reach * length_squared - cross * cross)
                .max(0.0)
                .sqrt();
        let first = Vec2::new(
            (cross * along.y - along.x * root) / length_squared,
            (-cross * along.x - along.y * root) / length_squared,
        );
        let second = Vec2::new(
            (cross * along.y + along.x * root) / length_squared,
            (-cross * along.x + along.y * root) / length_squared,
        );
        // The line meets the circle of centers twice. The corner is the nearer one.
        let center = if (first - middle).hypot2() > (second - middle).hypot2() {
            second
        } else {
            first
        };
        Self {
            center: center.to_point(),
            to_side: -offset,
            to_ring: center * (ring_radius / reach - 1.0),
        }
    }

    /// Draws the corner, from the side to the ring or back.
    fn round(&self, path: &mut BezPath, radius: f64, toward_ring: bool, anticlockwise: bool) {
        let (side, ring) = (self.to_side.atan2(), self.to_ring.atan2());
        let (from, to) = if toward_ring {
            (side, ring)
        } else {
            (ring, side)
        };
        arc(path, self.center, radius, from, to, anticlockwise);
    }
}

/// Returns where the line through `a` and `b` meets the line through `c` and `d`.
fn intersection(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<Vec2> {
    let (first, second) = (b - a, d - c);
    let cross = second.y * first.x - second.x * first.y;
    if cross * cross < EPSILON {
        return None;
    }
    let along = (second.x * (a.y - c.y) - second.y * (a.x - c.x)) / cross;
    Some(a + along * first)
}

/// As `f64::asin`, for input that rounding or a zero radius pushed out of range.
fn asin(sine: f64) -> f64 {
    if sine >= 1.0 {
        FRAC_PI_2
    } else if sine <= -1.0 {
        -FRAC_PI_2
    } else {
        sine.asin()
    }
}

/// As `f64::acos`, for input that rounding pushed out of range.
fn acos(cosine: f64) -> f64 {
    if cosine > 1.0 {
        0.0
    } else if cosine < -1.0 {
        PI
    } else {
        cosine.acos()
    }
}
