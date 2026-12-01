//! After d3-shape's `curve/natural.js`.

use kurbo::{BezPath, Point};

use super::{Run, Writer};

#[derive(Default)]
pub(crate) struct Natural {
    run: Run,
    points: Vec<Point>,
}

impl Writer for Natural {
    fn line_start(&mut self, run: Run) {
        self.run = run;
        self.points.clear();
    }

    fn line_end(&mut self, path: &mut BezPath) {
        match self.points[..] {
            [] => {}
            [only] => self.run.begin(path, only),
            [first, second] => {
                self.run.begin(path, first);
                path.line_to(second);
            }
            [first, ..] => {
                self.run.begin(path, first);
                let (x1, x2) = control_points(self.points.iter().map(|p| p.x).collect());
                let (y1, y2) = control_points(self.points.iter().map(|p| p.y).collect());
                for (i, &end) in self.points[1..].iter().enumerate() {
                    path.curve_to(Point::new(x1[i], y1[i]), Point::new(x2[i], y2[i]), end);
                }
            }
        }
        self.run.finish(path, self.points.len() == 1);
    }

    fn point(&mut self, _: &mut BezPath, point: Point) {
        self.points.push(point);
    }
}

/// Returns the first and second Bézier control coordinates of each segment through `x`.
///
/// It solves the tridiagonal system of a natural cubic spline. See
/// <https://www.particleincell.com/2012/bezier-splines/> for the derivation.
/// `x` holds at least three values.
fn control_points(x: Vec<f64>) -> (Vec<f64>, Vec<f64>) {
    let n = x.len() - 1;
    let mut a = vec![1.0; n];
    let mut b = vec![4.0; n];
    let mut r: Vec<f64> = (0..n).map(|i| 4.0 * x[i] + 2.0 * x[i + 1]).collect();
    (a[0], b[0], r[0]) = (0.0, 2.0, x[0] + 2.0 * x[1]);
    (a[n - 1], b[n - 1], r[n - 1]) = (2.0, 7.0, 8.0 * x[n - 1] + x[n]);
    for i in 1..n {
        let m = a[i] / b[i - 1];
        b[i] -= m;
        r[i] -= m * r[i - 1];
    }
    a[n - 1] = r[n - 1] / b[n - 1];
    for i in (0..n - 1).rev() {
        a[i] = (r[i] - a[i + 1]) / b[i];
    }
    b[n - 1] = (x[n] + a[n - 1]) / 2.0;
    for i in 0..n - 1 {
        b[i] = 2.0 * x[i + 1] - a[i + 1];
    }
    (a, b)
}
