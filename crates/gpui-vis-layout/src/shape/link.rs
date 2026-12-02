//! After d3-shape's `link.js` and the link components of visx-shape.

use std::f64::consts::{PI, TAU};

use kurbo::{BezPath, Point, Vec2};

use super::arc::arc;

/// How a [`link`] runs from its source to its target.
///
/// The radial kinds read both points as positions about the origin, as
/// [`polar`](super::polar) returns them.
///
/// # Examples
///
/// ```
/// use std::f64::consts::FRAC_PI_2;
///
/// use gpui_vis_layout::shape::{Link, link, polar};
///
/// let parent = polar(0.0, 40.0);
/// let child = polar(FRAC_PI_2, 80.0);
/// let edge = link(parent, child, Link::Radial);
/// assert_eq!(edge.elements().len(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Link {
    /// A straight line.
    Line,
    /// An S-shaped curve that leaves and arrives horizontally. It suits a tree that grows sideways.
    Horizontal,
    /// An S-shaped curve that leaves and arrives vertically. It suits a tree that grows downward.
    Vertical,
    /// An S-shaped curve that leaves and arrives along the rays through its
    /// ends. It suits a tree that grows outward from the origin.
    ///
    /// An end at the origin has no ray. The curve takes the other end's ray there.
    Radial,
    /// A curve that bows to one side. `bend` is how far its control points
    /// swing out, as a fraction of the distance. visx uses 0.2.
    Curve {
        /// The size of the bow. Zero gives a straight line.
        bend: f64,
    },
    /// Horizontal, vertical, then horizontal again.
    StepHorizontal {
        /// Where the vertical part sits, as a fraction of the way across. visx uses 0.5.
        at: f64,
    },
    /// Vertical, horizontal, then vertical again.
    StepVertical {
        /// Where the horizontal part sits, as a fraction of the way down. visx uses 0.5.
        at: f64,
    },
    /// Around the origin at the source's radius, the short way, then straight along the target's ray.
    StepRadial,
}

/// Returns the path that joins `source` to `target`: an edge of a tree, a
/// flow between two nodes, or a connector to a label.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::{Link, link};
///
/// let edge = link((0.0, 0.0), (100.0, 40.0), Link::Horizontal);
/// assert_eq!(edge.to_svg(), "M0,0 C50,0 50,40 100,40");
///
/// let elbow = link((0.0, 0.0), (100.0, 40.0), Link::StepHorizontal { at: 0.5 });
/// assert_eq!(elbow.to_svg(), "M0,0 L50,0 L50,40 L100,40");
/// ```
pub fn link(source: impl Into<Point>, target: impl Into<Point>, kind: Link) -> BezPath {
    let (source, target) = (source.into(), target.into());
    let middle = source.midpoint(target);
    let mut path = BezPath::new();
    path.move_to(source);
    match kind {
        Link::Line => path.line_to(target),
        Link::Horizontal => path.curve_to(
            Point::new(middle.x, source.y),
            Point::new(middle.x, target.y),
            target,
        ),
        Link::Vertical => path.curve_to(
            Point::new(source.x, middle.y),
            Point::new(target.x, middle.y),
            target,
        ),
        Link::Radial => {
            let (from, to) = (source.to_vec2(), target.to_vec2());
            let radius = (from.hypot() + to.hypot()) / 2.0;
            let ray = |end: Vec2, other: Vec2| {
                let along = if end == Vec2::ZERO { other } else { end };
                if along == Vec2::ZERO {
                    Point::ORIGIN
                } else {
                    (along * (radius / along.hypot())).to_point()
                }
            };
            path.curve_to(ray(from, to), ray(to, from), target);
        }
        Link::Curve { bend } => {
            let delta = target - source;
            let swing = Vec2::new(bend * (delta.x + delta.y), bend * (delta.y - delta.x));
            let back = Vec2::new(swing.y, -swing.x);
            path.curve_to(source + swing, target + back, target);
        }
        Link::StepHorizontal { at } => {
            let turn = source.x + (target.x - source.x) * at;
            path.line_to((turn, source.y));
            path.line_to((turn, target.y));
            path.line_to(target);
        }
        Link::StepVertical { at } => {
            let turn = source.y + (target.y - source.y) * at;
            path.line_to((source.x, turn));
            path.line_to((target.x, turn));
            path.line_to(target);
        }
        Link::StepRadial => {
            let (from, to) = (source.to_vec2(), target.to_vec2());
            let start = from.atan2();
            let end = if to == Vec2::ZERO { start } else { to.atan2() };
            let anticlockwise = (end - start).rem_euclid(TAU) > PI;
            arc(
                &mut path,
                Point::ORIGIN,
                from.hypot(),
                start,
                end,
                anticlockwise,
            );
            path.line_to(target);
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use kurbo::{PathEl, Shape};

    use super::*;
    use crate::shape::polar;

    // The expected paths follow the formulas in visx-shape's `shapes/link`, at v4.0.0.

    #[test]
    fn a_curve_swings_its_control_points_by_the_bend() {
        let path = link((0.0, 0.0), (10.0, 20.0), Link::Curve { bend: 0.2 });
        assert_eq!(path.to_svg(), "M0,0 C6,2 12,14 10,20");
    }

    #[test]
    fn a_curve_without_bend_is_straight() {
        let path = link((0.0, 0.0), (10.0, 20.0), Link::Curve { bend: 0.0 });
        assert_eq!(path.to_svg(), "M0,0 C0,0 10,20 10,20");
    }

    #[test]
    fn steps_turn_at_the_given_fraction() {
        let across = link((0.0, 0.0), (10.0, 20.0), Link::StepHorizontal { at: 0.25 });
        assert_eq!(across.to_svg(), "M0,0 L2.5,0 L2.5,20 L10,20");
        let down = link((0.0, 0.0), (10.0, 20.0), Link::StepVertical { at: 0.25 });
        assert_eq!(down.to_svg(), "M0,0 L0,5 L10,5 L10,20");
    }

    #[test]
    fn a_radial_step_follows_the_source_circle_the_short_way() {
        let quarter = TAU / 4.0;
        let path = link(polar(0.0, 10.0), polar(quarter, 30.0), Link::StepRadial);
        let bounds = path.bounding_box();
        assert!((bounds.y0 + 10.0).abs() < 1e-9 && (bounds.x1 - 30.0).abs() < 1e-9);
        assert!((path.perimeter(1e-9) - (10.0 * quarter + 20.0)).abs() < 1e-3);

        let back = link(
            polar(quarter, 10.0),
            polar(-quarter, 30.0),
            Link::StepRadial,
        );
        assert!((back.perimeter(1e-9) - (10.0 * 2.0 * quarter + 20.0)).abs() < 1e-3);
        let wrapped = link(polar(0.1, 10.0), polar(TAU - 0.1, 10.0), Link::StepRadial);
        assert!((wrapped.perimeter(1e-9) - 2.0).abs() < 1e-3);
    }

    #[test]
    fn a_radial_link_from_the_origin_is_straight() {
        let path = link((0.0, 0.0), (0.0, 30.0), Link::Radial);
        assert_eq!(path.to_svg(), "M0,0 C0,15 0,15 0,30");
        let step = link((0.0, 0.0), (0.0, 30.0), Link::StepRadial);
        assert_eq!(
            step.elements().last(),
            Some(&PathEl::LineTo((0.0, 30.0).into()))
        );
        assert!(step.is_finite());
        assert!(link((0.0, 0.0), (0.0, 0.0), Link::Radial).is_finite());
    }
}
