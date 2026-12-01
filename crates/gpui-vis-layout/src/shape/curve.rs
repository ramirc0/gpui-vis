//! Curves decide how a generator joins consecutive points.

mod basis;
mod bundle;
mod linear;
mod step;

use kurbo::{BezPath, PathEl, Point};

/// How a line or an area joins its points.
///
/// The variants are d3-shape's curves. A closed curve joins its last point
/// back to its first. An open curve skips the first and last segments, so the
/// path stays inside the outer points.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Curve, line};
///
/// let points = [(0.0, 1.0), (2.0, 3.0)];
/// assert_eq!(line(points, Curve::Linear).to_svg(), "M0,1 L2,3");
/// assert_eq!(line(points, Curve::LinearClosed).to_svg(), "M0,1 L2,3 Z");
/// assert_eq!(line(points, Curve::StepAfter).to_svg(), "M0,1 L2,1 L2,3");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Curve {
    /// A straight segment between consecutive points.
    #[default]
    Linear,
    /// Straight segments, with one more from the last point back to the first.
    LinearClosed,
    /// Horizontal and vertical segments. The y value changes midway between two points.
    Step,
    /// Horizontal and vertical segments. The y value changes at the earlier point.
    StepBefore,
    /// Horizontal and vertical segments. The y value changes at the later point.
    StepAfter,
    /// A cubic B-spline. It passes through the first and last points and near the others.
    Basis,
    /// A cubic B-spline that forms a loop.
    BasisClosed,
    /// A cubic B-spline that stops short of the first and last points.
    BasisOpen,
    /// A B-spline pulled toward the straight line from the first point to the last.
    ///
    /// `beta` runs from 0, the straight line, to 1, the same curve as `Basis`.
    /// d3 defaults to 0.85. The curve suits lines, such as bundled edges. It
    /// writes nothing for a single point.
    Bundle {
        /// How closely the curve follows its points, from 0 to 1.
        beta: f64,
    },
}

impl Curve {
    pub(crate) fn writer(self) -> Box<dyn Writer> {
        match self {
            Curve::Linear => Box::new(linear::Linear::default()),
            Curve::LinearClosed => Box::new(linear::LinearClosed::default()),
            Curve::Step => Box::new(step::Step::new(0.5)),
            Curve::StepBefore => Box::new(step::Step::new(0.0)),
            Curve::StepAfter => Box::new(step::Step::new(1.0)),
            Curve::Basis => Box::new(basis::Basis::default()),
            Curve::BasisClosed => Box::new(basis::BasisClosed::default()),
            Curve::BasisOpen => Box::new(basis::BasisOpen::default()),
            Curve::Bundle { beta } => Box::new(bundle::Bundle::new(beta)),
        }
    }
}

/// Writes one curve into a path, a run of points at a time, as a d3 curve object does.
pub(crate) trait Writer {
    fn line_start(&mut self, run: Run);
    fn line_end(&mut self, path: &mut BezPath);
    fn point(&mut self, path: &mut BezPath, point: Point);
}

/// Where a run of points sits in its shape. It stands in for the `_line` field of a d3 curve.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Run {
    /// A line of its own.
    #[default]
    Line,
    /// The first edge of an area.
    Top,
    /// The second edge of an area. It continues the path of the first and closes it.
    Base,
}

impl Run {
    /// Writes the first point of a run.
    fn begin(self, path: &mut BezPath, point: Point) {
        if self == Run::Base {
            path.line_to(point);
        } else {
            path.move_to(point);
        }
    }

    /// Ends a run. `dot` says that the run wrote its first point and nothing after it.
    fn finish(self, path: &mut BezPath, dot: bool) {
        let open = !matches!(path.elements().last(), None | Some(PathEl::ClosePath));
        if open && (self == Run::Base || (self == Run::Line && dot)) {
            path.close_path();
        }
    }
}
