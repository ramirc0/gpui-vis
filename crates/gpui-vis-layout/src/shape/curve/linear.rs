//! After d3-shape's `curve/linear.js` and `curve/linearClosed.js`.

use kurbo::{BezPath, Point};

use super::{Run, Writer};

#[derive(Default)]
pub(crate) struct Linear {
    run: Run,
    points: usize,
}

impl Writer for Linear {
    fn line_start(&mut self, run: Run) {
        *self = Self { run, points: 0 };
    }

    fn line_end(&mut self, path: &mut BezPath) {
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        if self.points == 0 {
            self.run.begin(path, point);
        } else {
            path.line_to(point);
        }
        self.points += 1;
    }
}

#[derive(Default)]
pub(crate) struct LinearClosed {
    started: bool,
}

impl Writer for LinearClosed {
    fn line_start(&mut self, _: Run) {
        self.started = false;
    }

    fn line_end(&mut self, path: &mut BezPath) {
        if self.started {
            path.close_path();
        }
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        if self.started {
            path.line_to(point);
        } else {
            path.move_to(point);
            self.started = true;
        }
    }
}
