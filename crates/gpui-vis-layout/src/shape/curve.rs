//! Curves decide how a generator joins consecutive points.

mod basis;
mod bump;
mod bundle;
mod cardinal;
mod catmull_rom;
mod linear;
mod monotone;
mod natural;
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
/// assert_eq!(line(points, Curve::BumpX).to_svg(), "M0,1 C1,1 1,3 2,3");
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
    /// A cardinal spline through every point.
    ///
    /// `tension` runs from 0, the loosest curve, to 1, which gives straight segments.
    /// d3 defaults to 0.
    Cardinal {
        /// How tight the curve is, from 0 to 1.
        tension: f64,
    },
    /// A cardinal spline that forms a loop.
    CardinalClosed {
        /// How tight the curve is, from 0 to 1.
        tension: f64,
    },
    /// A cardinal spline that starts at the second point and ends at the second to last.
    CardinalOpen {
        /// How tight the curve is, from 0 to 1.
        tension: f64,
    },
    /// A Catmull-Rom spline through every point.
    ///
    /// An `alpha` of 0 is the uniform spline, 0.5 the centripetal one and 1 the
    /// chordal one. d3 defaults to 0.5, which forms no loops or cusps.
    CatmullRom {
        /// How much the distance between points shapes the curve, from 0 to 1.
        alpha: f64,
    },
    /// A Catmull-Rom spline that forms a loop.
    CatmullRomClosed {
        /// How much the distance between points shapes the curve, from 0 to 1.
        alpha: f64,
    },
    /// A Catmull-Rom spline that starts at the second point and ends at the second to last.
    CatmullRomOpen {
        /// How much the distance between points shapes the curve, from 0 to 1.
        alpha: f64,
    },
    /// A cubic spline that adds no bumps: where the points rise or fall in y, so does the curve.
    ///
    /// The points need x values that only rise or only fall.
    MonotoneX,
    /// As `MonotoneX` with the axes swapped, for points ordered by y.
    MonotoneY,
    /// A natural cubic spline. Its curvature is continuous and is zero at both ends.
    Natural,
    /// An S-shaped segment between consecutive points, horizontal at both of them.
    BumpX,
    /// An S-shaped segment between consecutive points, vertical at both of them.
    BumpY,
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
            Curve::Cardinal { tension } => Box::new(cardinal::Cardinal::new(tension)),
            Curve::CardinalClosed { tension } => Box::new(cardinal::CardinalClosed::new(tension)),
            Curve::CardinalOpen { tension } => Box::new(cardinal::CardinalOpen::new(tension)),
            Curve::CatmullRom { alpha: 0.0 } => Box::new(cardinal::Cardinal::new(0.0)),
            Curve::CatmullRomClosed { alpha: 0.0 } => Box::new(cardinal::CardinalClosed::new(0.0)),
            Curve::CatmullRomOpen { alpha: 0.0 } => Box::new(cardinal::CardinalOpen::new(0.0)),
            Curve::CatmullRom { alpha } => Box::new(catmull_rom::CatmullRom::new(alpha)),
            Curve::CatmullRomClosed { alpha } => {
                Box::new(catmull_rom::CatmullRomClosed::new(alpha))
            }
            Curve::CatmullRomOpen { alpha } => Box::new(catmull_rom::CatmullRomOpen::new(alpha)),
            Curve::MonotoneX => Box::new(monotone::Monotone::in_x()),
            Curve::MonotoneY => Box::new(monotone::Monotone::in_y()),
            Curve::Natural => Box::new(natural::Natural::default()),
            Curve::BumpX => Box::new(bump::Bump::in_x()),
            Curve::BumpY => Box::new(bump::Bump::in_y()),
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
