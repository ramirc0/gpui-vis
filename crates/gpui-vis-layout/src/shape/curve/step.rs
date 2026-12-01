//! After d3-shape's `curve/step.js`.

use kurbo::{BezPath, Point};

use super::{Run, Writer};

pub(crate) struct Step {
    /// How far between two points the change in y falls, from 0 to 1.
    change: f64,
    run: Run,
    points: usize,
    last: Point,
}

impl Step {
    pub(crate) fn new(change: f64) -> Self {
        Self {
            change,
            run: Run::default(),
            points: 0,
            last: Point::ZERO,
        }
    }

    /// The second edge of an area runs backward, so its steps mirror.
    fn change(&self) -> f64 {
        if self.run == Run::Base {
            1.0 - self.change
        } else {
            self.change
        }
    }
}

impl Writer for Step {
    fn line_start(&mut self, run: Run) {
        self.run = run;
        self.points = 0;
    }

    fn line_end(&mut self, path: &mut BezPath) {
        let change = self.change();
        if 0.0 < change && change < 1.0 && self.points >= 2 {
            path.line_to(self.last);
        }
        self.run.finish(path, self.points == 1);
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        let change = self.change();
        if self.points == 0 {
            self.run.begin(path, point);
        } else if change <= 0.0 {
            path.line_to((self.last.x, point.y));
            path.line_to(point);
        } else {
            let x = self.last.x * (1.0 - change) + point.x * change;
            path.line_to((x, self.last.y));
            path.line_to((x, point.y));
        }
        self.points += 1;
        self.last = point;
    }
}
