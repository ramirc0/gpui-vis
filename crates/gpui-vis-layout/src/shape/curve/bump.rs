//! After d3-shape's `curve/bump.js`. The radial bump belongs to `link`.

use kurbo::{BezPath, Point};

use super::{Run, Writer};

pub(crate) struct Bump {
    /// Whether the tangents at each point are horizontal. They are vertical otherwise.
    horizontal: bool,
    run: Run,
    points: usize,
    last: Point,
}

impl Bump {
    pub(crate) fn in_x() -> Self {
        Self::new(true)
    }

    pub(crate) fn in_y() -> Self {
        Self::new(false)
    }

    fn new(horizontal: bool) -> Self {
        Self {
            horizontal,
            run: Run::default(),
            points: 0,
            last: Point::ZERO,
        }
    }
}

impl Writer for Bump {
    fn line_start(&mut self, run: Run) {
        self.run = run;
        self.points = 0;
    }

    fn line_end(&mut self, path: &mut BezPath) {
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let middle = self.last.midpoint(point);
        if self.points == 0 {
            self.run.begin(path, point);
        } else if self.horizontal {
            path.curve_to(
                Point::new(middle.x, self.last.y),
                Point::new(middle.x, point.y),
                point,
            );
        } else {
            path.curve_to(
                Point::new(self.last.x, middle.y),
                Point::new(point.x, middle.y),
                point,
            );
        }
        self.points += 1;
        self.last = point;
    }
}
