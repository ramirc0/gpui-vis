//! After d3-shape's `curve/monotone.js`.
//!
//! The tangents follow Steffen (1990), "A Simple Method for Monotonic
//! Interpolation in One Dimension".

use kurbo::{BezPath, Point};

use super::{Run, Writer};

pub(crate) struct Monotone {
    /// Whether the curve is monotone in y. Points are then swapped on the way in and out.
    reflected: bool,
    run: Run,
    points: usize,
    p0: Point,
    p1: Point,
    /// The tangent at `p1`.
    slope: f64,
}

impl Monotone {
    pub(crate) fn in_x() -> Self {
        Self::new(false)
    }

    pub(crate) fn in_y() -> Self {
        Self::new(true)
    }

    fn new(reflected: bool) -> Self {
        Self {
            reflected,
            run: Run::default(),
            points: 0,
            p0: Point::ZERO,
            p1: Point::ZERO,
            slope: f64::NAN,
        }
    }

    fn oriented(&self, point: Point) -> Point {
        if self.reflected {
            Point::new(point.y, point.x)
        } else {
            point
        }
    }

    /// The tangent at `p1`, given the point after it.
    fn slope_through(&self, p2: Point) -> f64 {
        let sign = |slope: f64| if slope < 0.0 { -1.0 } else { 1.0 };
        let signed_zero = |other: f64| if other < 0.0 { -0.0 } else { 0.0 };
        let h0 = self.p1.x - self.p0.x;
        let h1 = p2.x - self.p1.x;
        let s0 = (self.p1.y - self.p0.y) / if h0 == 0.0 { signed_zero(h1) } else { h0 };
        let s1 = (p2.y - self.p1.y) / if h1 == 0.0 { signed_zero(h0) } else { h1 };
        let p = (s0 * h1 + s1 * h0) / (h0 + h1);
        // JavaScript's `Math.min` returns NaN for a NaN argument, and d3 maps that to zero.
        if s0.is_nan() || s1.is_nan() || p.is_nan() {
            return 0.0;
        }
        let slope = (sign(s0) + sign(s1)) * s0.abs().min(s1.abs()).min(0.5 * p.abs());
        if slope.is_nan() { 0.0 } else { slope }
    }

    /// The tangent at one end of a run, given the tangent at the other end of its segment.
    fn end_slope(&self, other: f64) -> f64 {
        let h = self.p1.x - self.p0.x;
        if h == 0.0 {
            other
        } else {
            (3.0 * (self.p1.y - self.p0.y) / h - other) / 2.0
        }
    }

    /// Writes the Hermite segment from `p0` to `p1` with the tangents `t0` and `t1`.
    fn segment(&self, path: &mut BezPath, t0: f64, t1: f64) {
        let (p0, p1) = (self.p0, self.p1);
        let dx = (p1.x - p0.x) / 3.0;
        path.curve_to(
            self.oriented(Point::new(p0.x + dx, p0.y + dx * t0)),
            self.oriented(Point::new(p1.x - dx, p1.y - dx * t1)),
            self.oriented(p1),
        );
    }
}

impl Writer for Monotone {
    fn line_start(&mut self, run: Run) {
        *self = Self {
            run,
            ..Self::new(self.reflected)
        };
    }

    fn line_end(&mut self, path: &mut BezPath) {
        match self.points {
            0 | 1 => {}
            2 => path.line_to(self.oriented(self.p1)),
            _ => self.segment(path, self.slope, self.end_slope(self.slope)),
        }
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let point = self.oriented(point);
        if self.points > 0 && point == self.p1 {
            return;
        }
        let mut slope = f64::NAN;
        match self.points {
            0 => self.run.begin(path, self.oriented(point)),
            1 => {}
            2 => {
                slope = self.slope_through(point);
                self.segment(path, self.end_slope(slope), slope);
            }
            _ => {
                slope = self.slope_through(point);
                self.segment(path, self.slope, slope);
            }
        }
        self.points += 1;
        self.p0 = self.p1;
        self.p1 = point;
        self.slope = slope;
    }
}
