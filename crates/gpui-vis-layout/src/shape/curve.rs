//! Curves decide how a generator joins consecutive points.

mod linear;

use kurbo::{BezPath, Point};

/// How a line or an area joins its points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Curve {
    /// A straight segment between consecutive points.
    #[default]
    Linear,
}

impl Curve {
    pub(crate) fn writer(self) -> Box<dyn Writer> {
        match self {
            Curve::Linear => Box::new(linear::Linear::default()),
        }
    }
}

/// Writes one curve into a path, a run of points at a time, as a d3 curve object does.
pub(crate) trait Writer {
    fn line_start(&mut self);
    fn line_end(&mut self, path: &mut BezPath);
    fn point(&mut self, path: &mut BezPath, point: Point);
}
