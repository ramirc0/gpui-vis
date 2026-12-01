//! After d3-shape's `curve/catmullRom.js`, `curve/catmullRomOpen.js` and
//! `curve/catmullRomClosed.js`.
//!
//! d3 hands an alpha of zero to the cardinal curves. `Curve::writer` does the same.

use kurbo::{BezPath, Point, Vec2};

use super::{Run, Writer};

const EPSILON: f64 = 1e-12;

/// The last three points of a run and the distances between them.
#[derive(Default)]
struct Knots {
    alpha: f64,
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    /// Distances raised to `alpha`: `p0` to `p1`, `p1` to `p2`, and `p2` to the next point.
    l01_a: f64,
    l12_a: f64,
    l23_a: f64,
    /// The same distances raised to twice `alpha`.
    l01_2a: f64,
    l12_2a: f64,
    l23_2a: f64,
}

impl Knots {
    fn new(alpha: f64) -> Self {
        Self {
            alpha,
            ..Self::default()
        }
    }

    fn restart(&mut self) {
        *self = Self::new(self.alpha);
    }

    /// Records the distance from `p2` to `p`, the point after it.
    fn measure(&mut self, p: Vec2) {
        self.l23_2a = (self.p2 - p).hypot2().powf(self.alpha);
        self.l23_a = self.l23_2a.sqrt();
    }

    /// Writes the segment from `p1` to `p2`. `p` is the point after `p2`.
    fn segment(&self, path: &mut BezPath, p: Vec2) {
        let mut control1 = self.p1;
        let mut control2 = self.p2;
        if self.l01_a > EPSILON {
            let a = 2.0 * self.l01_2a + 3.0 * self.l01_a * self.l12_a + self.l12_2a;
            let n = 3.0 * self.l01_a * (self.l01_a + self.l12_a);
            control1 = (control1 * a - self.p0 * self.l12_2a + self.p2 * self.l01_2a) / n;
        }
        if self.l23_a > EPSILON {
            let b = 2.0 * self.l23_2a + 3.0 * self.l23_a * self.l12_a + self.l12_2a;
            let m = 3.0 * self.l23_a * (self.l23_a + self.l12_a);
            control2 = (control2 * b + self.p1 * self.l23_2a - p * self.l12_2a) / m;
        }
        path.curve_to(control1.to_point(), control2.to_point(), self.p2.to_point());
    }

    fn advance(&mut self, p: Vec2) {
        self.l01_a = self.l12_a;
        self.l12_a = self.l23_a;
        self.l01_2a = self.l12_2a;
        self.l12_2a = self.l23_2a;
        self.p0 = self.p1;
        self.p1 = self.p2;
        self.p2 = p;
    }
}

pub(crate) struct CatmullRom {
    run: Run,
    points: usize,
    knots: Knots,
}

impl CatmullRom {
    pub(crate) fn new(alpha: f64) -> Self {
        Self {
            run: Run::default(),
            points: 0,
            knots: Knots::new(alpha),
        }
    }
}

impl Writer for CatmullRom {
    fn line_start(&mut self, run: Run) {
        self.run = run;
        self.points = 0;
        self.knots.restart();
    }

    fn line_end(&mut self, path: &mut BezPath) {
        match self.points {
            0 | 1 => {}
            2 => path.line_to(self.knots.p2.to_point()),
            _ => {
                let last = self.knots.p2;
                self.knots.measure(last);
                self.knots.segment(path, last);
            }
        }
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let p = point.to_vec2();
        if self.points > 0 {
            self.knots.measure(p);
        }
        match self.points {
            0 => self.run.begin(path, point),
            1 => {}
            _ => self.knots.segment(path, p),
        }
        self.points += 1;
        self.knots.advance(p);
    }
}

pub(crate) struct CatmullRomOpen {
    run: Run,
    points: usize,
    knots: Knots,
}

impl CatmullRomOpen {
    pub(crate) fn new(alpha: f64) -> Self {
        Self {
            run: Run::default(),
            points: 0,
            knots: Knots::new(alpha),
        }
    }
}

impl Writer for CatmullRomOpen {
    fn line_start(&mut self, run: Run) {
        self.run = run;
        self.points = 0;
        self.knots.restart();
    }

    fn line_end(&mut self, path: &mut BezPath) {
        self.run.finish(path, self.points == 3);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let p = point.to_vec2();
        if self.points > 0 {
            self.knots.measure(p);
        }
        match self.points {
            0 | 1 => {}
            2 => self.run.begin(path, self.knots.p2.to_point()),
            _ => self.knots.segment(path, p),
        }
        self.points += 1;
        self.knots.advance(p);
    }
}

pub(crate) struct CatmullRomClosed {
    points: usize,
    knots: Knots,
    /// The first three points. They are written again at the end to close the loop.
    first: [Point; 3],
}

impl CatmullRomClosed {
    pub(crate) fn new(alpha: f64) -> Self {
        Self {
            points: 0,
            knots: Knots::new(alpha),
            first: [Point::ZERO; 3],
        }
    }
}

impl Writer for CatmullRomClosed {
    fn line_start(&mut self, _: Run) {
        self.points = 0;
        self.knots.restart();
    }

    fn line_end(&mut self, path: &mut BezPath) {
        match self.points {
            0 => {}
            1 => {
                path.move_to(self.first[0]);
                path.close_path();
            }
            2 => {
                path.line_to(self.first[0]);
                path.close_path();
            }
            _ => {
                for point in self.first {
                    self.point(path, point);
                }
            }
        }
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let p = point.to_vec2();
        if self.points > 0 {
            self.knots.measure(p);
        }
        match self.points {
            0 | 2 => self.first[self.points] = point,
            1 => {
                self.first[1] = point;
                path.move_to(point);
            }
            _ => self.knots.segment(path, p),
        }
        self.points += 1;
        self.knots.advance(p);
    }
}
