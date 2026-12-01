//! After d3-shape's `curve/bundle.js`.

use kurbo::{BezPath, Point, Vec2};

use super::basis::Basis;
use super::{Run, Writer};

pub(crate) struct Bundle {
    beta: f64,
    basis: Basis,
    points: Vec<Vec2>,
}

impl Bundle {
    pub(crate) fn new(beta: f64) -> Self {
        Self {
            beta,
            basis: Basis::default(),
            points: Vec::new(),
        }
    }
}

impl Writer for Bundle {
    fn line_start(&mut self, run: Run) {
        self.points.clear();
        self.basis.line_start(run);
    }

    fn line_end(&mut self, path: &mut BezPath) {
        if let [first, .., last] = self.points[..] {
            let segments = (self.points.len() - 1) as f64;
            for (i, &point) in self.points.iter().enumerate() {
                let chord = first + (i as f64 / segments) * (last - first);
                let pulled = self.beta * point + (1.0 - self.beta) * chord;
                self.basis.point(path, pulled.to_point());
            }
        }
        self.basis.line_end(path);
    }

    fn point(&mut self, _: &mut BezPath, point: Point) {
        self.points.push(point.to_vec2());
    }
}
