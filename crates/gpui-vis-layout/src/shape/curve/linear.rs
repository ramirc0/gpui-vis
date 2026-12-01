//! After d3-shape's `curve/linear.js`.

use kurbo::{BezPath, Point};

use super::Writer;

#[derive(Default)]
pub(crate) struct Linear {
    points: usize,
}

impl Writer for Linear {
    fn line_start(&mut self) {
        self.points = 0;
    }

    fn line_end(&mut self, path: &mut BezPath) {
        if self.points == 1 {
            path.close_path();
        }
    }

    fn point(&mut self, path: &mut BezPath, point: Point) {
        if self.points == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
        self.points += 1;
    }
}
