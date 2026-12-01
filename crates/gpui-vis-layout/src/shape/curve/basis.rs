//! After d3-shape's `curve/basis.js`, `curve/basisOpen.js` and `curve/basisClosed.js`.

use kurbo::{BezPath, Point, Vec2};

use super::{Run, Writer};

/// Writes the B-spline segment that the control points `p0`, `p1` and `p` define.
fn segment(path: &mut BezPath, p0: Vec2, p1: Vec2, p: Vec2) {
    path.curve_to(
        ((2.0 * p0 + p1) / 3.0).to_point(),
        ((p0 + 2.0 * p1) / 3.0).to_point(),
        knot(p0, p1, p),
    );
}

/// The point on the spline nearest the control point `p1`.
fn knot(p0: Vec2, p1: Vec2, p: Vec2) -> Point {
    ((p0 + 4.0 * p1 + p) / 6.0).to_point()
}

#[derive(Default)]
pub(crate) struct Basis {
    run: Run,
    points: usize,
    p0: Vec2,
    p1: Vec2,
}

impl Writer for Basis {
    fn line_start(&mut self, run: Run) {
        *self = Self {
            run,
            ..Self::default()
        };
    }

    fn line_end(&mut self, path: &mut BezPath) {
        if self.points >= 3 {
            segment(path, self.p0, self.p1, self.p1);
        }
        if self.points >= 2 {
            path.line_to(self.p1.to_point());
        }
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let p = point.to_vec2();
        match self.points {
            0 => self.run.begin(path, point),
            1 => {}
            2 => {
                path.line_to(((5.0 * self.p0 + self.p1) / 6.0).to_point());
                segment(path, self.p0, self.p1, p);
            }
            _ => segment(path, self.p0, self.p1, p),
        }
        self.points += 1;
        self.p0 = self.p1;
        self.p1 = p;
    }
}

#[derive(Default)]
pub(crate) struct BasisOpen {
    run: Run,
    points: usize,
    p0: Vec2,
    p1: Vec2,
}

impl Writer for BasisOpen {
    fn line_start(&mut self, run: Run) {
        *self = Self {
            run,
            ..Self::default()
        };
    }

    fn line_end(&mut self, path: &mut BezPath) {
        self.run.finish(path, self.points == 3);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let p = point.to_vec2();
        match self.points {
            0 | 1 => {}
            2 => self.run.begin(path, knot(self.p0, self.p1, p)),
            _ => segment(path, self.p0, self.p1, p),
        }
        self.points += 1;
        self.p0 = self.p1;
        self.p1 = p;
    }
}

#[derive(Default)]
pub(crate) struct BasisClosed {
    points: usize,
    p0: Vec2,
    p1: Vec2,
    /// The first three points. They are written again at the end to close the loop.
    first: [Point; 3],
}

impl Writer for BasisClosed {
    fn line_start(&mut self, _: Run) {
        *self = Self::default();
    }

    fn line_end(&mut self, path: &mut BezPath) {
        let [a, b, _] = self.first.map(Point::to_vec2);
        match self.points {
            0 => {}
            1 => {
                path.move_to(a.to_point());
                path.close_path();
            }
            2 => {
                path.move_to(((a + 2.0 * b) / 3.0).to_point());
                path.line_to(((b + 2.0 * a) / 3.0).to_point());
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
        match self.points {
            0 | 1 => self.first[self.points] = point,
            2 => {
                self.first[2] = point;
                path.move_to(knot(self.p0, self.p1, p));
            }
            _ => segment(path, self.p0, self.p1, p),
        }
        self.points += 1;
        self.p0 = self.p1;
        self.p1 = p;
    }
}
