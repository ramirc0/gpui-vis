//! After d3-shape's `curve/cardinal.js`, `curve/cardinalOpen.js` and `curve/cardinalClosed.js`.

use kurbo::{BezPath, Point, Vec2};

use super::{Run, Writer};

/// The last three points of a run.
#[derive(Default)]
struct Knots {
    /// A sixth of one minus the tension.
    slack: f64,
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
}

impl Knots {
    fn new(tension: f64) -> Self {
        Self {
            slack: (1.0 - tension) / 6.0,
            ..Self::default()
        }
    }

    fn restart(&mut self) {
        *self = Self {
            slack: self.slack,
            ..Self::default()
        };
    }

    /// Writes the segment from `p1` to `p2`. `p` is the point after `p2`.
    fn segment(&self, path: &mut BezPath, p: Vec2) {
        path.curve_to(
            (self.p1 + self.slack * (self.p2 - self.p0)).to_point(),
            (self.p2 + self.slack * (self.p1 - p)).to_point(),
            self.p2.to_point(),
        );
    }

    fn advance(&mut self, p: Vec2) {
        self.p0 = self.p1;
        self.p1 = self.p2;
        self.p2 = p;
    }
}

pub(crate) struct Cardinal {
    run: Run,
    points: usize,
    knots: Knots,
}

impl Cardinal {
    pub(crate) fn new(tension: f64) -> Self {
        Self {
            run: Run::default(),
            points: 0,
            knots: Knots::new(tension),
        }
    }
}

impl Writer for Cardinal {
    fn line_start(&mut self, run: Run) {
        self.run = run;
        self.points = 0;
        self.knots.restart();
    }

    fn line_end(&mut self, path: &mut BezPath) {
        match self.points {
            0 | 1 => {}
            2 => path.line_to(self.knots.p2.to_point()),
            _ => self.knots.segment(path, self.knots.p1),
        }
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let p = point.to_vec2();
        match self.points {
            0 => self.run.begin(path, point),
            // The first segment then reads the second point as the one before the first,
            // which gives it a zero tangent at its start.
            1 => self.knots.p1 = p,
            _ => self.knots.segment(path, p),
        }
        self.points += 1;
        self.knots.advance(p);
    }
}

pub(crate) struct CardinalOpen {
    run: Run,
    points: usize,
    knots: Knots,
}

impl CardinalOpen {
    pub(crate) fn new(tension: f64) -> Self {
        Self {
            run: Run::default(),
            points: 0,
            knots: Knots::new(tension),
        }
    }
}

impl Writer for CardinalOpen {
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
        match self.points {
            0 | 1 => {}
            2 => self.run.begin(path, self.knots.p2.to_point()),
            _ => self.knots.segment(path, p),
        }
        self.points += 1;
        self.knots.advance(p);
    }
}

pub(crate) struct CardinalClosed {
    points: usize,
    knots: Knots,
    /// The first three points. They are written again at the end to close the loop.
    first: [Point; 3],
}

impl CardinalClosed {
    pub(crate) fn new(tension: f64) -> Self {
        Self {
            points: 0,
            knots: Knots::new(tension),
            first: [Point::ZERO; 3],
        }
    }
}

impl Writer for CardinalClosed {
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
