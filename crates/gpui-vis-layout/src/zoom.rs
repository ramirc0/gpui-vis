//! Zoom transforms: a scale about the origin, then a shift, for both axes alike or for each by itself.

use kurbo::Point;

use crate::scale::Continuous;

/// A zoom and a pan: `scale` enlarges about the origin, then `x` and `y` shift.
///
/// A view keeps one of these and applies it to what it draws. It is d3-zoom's
/// transform, where `scale` is `k`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{kurbo::Point, zoom::Transform};
///
/// let zoom = Transform { scale: 2.0, x: 10.0, y: 0.0 };
/// assert_eq!(zoom.apply((5.0, 5.0)), Point::new(20.0, 10.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// The enlargement. One leaves sizes alone.
    pub scale: f64,
    /// The shift to the right, in pixels, after scaling.
    pub x: f64,
    /// The shift downward, in pixels, after scaling.
    pub y: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform {
    /// The transform that changes nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::Transform};
    ///
    /// assert_eq!(Transform::IDENTITY.apply((3.0, 4.0)), Point::new(3.0, 4.0));
    /// ```
    pub const IDENTITY: Self = Self {
        scale: 1.0,
        x: 0.0,
        y: 0.0,
    };

    /// Returns this transform with its scale multiplied by `factor`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::Transform;
    ///
    /// assert_eq!(Transform::IDENTITY.scaled(2.5).scaled(2.0).scale, 5.0);
    /// ```
    #[must_use]
    pub fn scaled(self, factor: f64) -> Self {
        Self {
            scale: self.scale * factor,
            ..self
        }
    }

    /// Returns this transform with its content moved by `(x, y)`, measured before scaling.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::Transform;
    ///
    /// let moved = Transform::IDENTITY.scaled(2.0).translated(-4.0, 4.0);
    /// assert_eq!((moved.x, moved.y), (-8.0, 8.0));
    /// ```
    #[must_use]
    pub fn translated(self, x: f64, y: f64) -> Self {
        Self {
            x: self.x + self.scale * x,
            y: self.y + self.scale * y,
            ..self
        }
    }

    /// Returns this transform enlarged by `factor`, with the content under `point` held still.
    ///
    /// `point` is a position on screen, such as the pointer's.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::Transform};
    ///
    /// let pointer = Point::new(100.0, 50.0);
    /// let before = Transform { scale: 1.5, x: 20.0, y: 0.0 };
    /// let after = before.scaled_about(pointer, 2.0);
    /// assert_eq!(after.scale, 3.0);
    /// assert_eq!(after.invert(pointer), before.invert(pointer));
    /// ```
    #[must_use]
    pub fn scaled_about(self, point: impl Into<Point>, factor: f64) -> Self {
        let held = self.invert(point);
        self.translated(held.x, held.y)
            .scaled(factor)
            .translated(-held.x, -held.y)
    }

    /// Returns this transform, or the nearest one whose scale lies from `least` to `most`.
    ///
    /// `from` is the transform this one was stepped from, by a wheel or a
    /// pinch. A step past a limit is cut short about the same point, so the
    /// view stops at the limit with the pointer's content still under it. A
    /// listener that turned such a step down instead would stop short of the
    /// limit, by up to a whole step, and a fast wheel takes large steps.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::Transform};
    ///
    /// let pointer = Point::new(100.0, 50.0);
    /// let from = Transform { scale: 8.0, x: -30.0, y: 12.0 };
    /// let far = from.scaled_about(pointer, 4.0);
    /// let held = far.limited(from, 0.5, 10.0);
    /// assert_eq!(held.scale, 10.0);
    /// let moved = held.invert(pointer) - from.invert(pointer);
    /// assert!(moved.hypot() < 1e-9);
    /// assert_eq!(from.scaled_about(pointer, 1.1).limited(from, 0.5, 10.0).scale, 8.8);
    /// ```
    #[must_use]
    pub fn limited(self, from: Self, least: f64, most: f64) -> Self {
        let scale = self.scale.clamp(least, most);
        let grown = self.scale / from.scale;
        if scale == self.scale || grown == 1.0 || !grown.is_finite() {
            return Self { scale, ..self };
        }
        // The point on screen that the step from `from` held still.
        let held = Point::new(
            (self.x - from.x * grown) / (1.0 - grown),
            (self.y - from.y * grown) / (1.0 - grown),
        );
        from.scaled_about(held, scale / from.scale)
    }

    /// Returns this transform moved so that a frame of `size` shows nothing from outside the unzoomed frame.
    ///
    /// The unzoomed frame holds all the content: what [`Transform::IDENTITY`]
    /// shows. An edge of the view that would pass an edge of the content
    /// stops there, on each axis by itself. So a zoom out near the left
    /// edge keeps that edge and opens to the right and along y, until the
    /// whole content fills the frame. A scale below 1 becomes 1.
    ///
    /// Use it after [`Transform::limited`], which cuts the scale to a range.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::Transform;
    ///
    /// let size = (800.0, 400.0);
    /// // Zoomed in twice and dragged past the content's left and top edges.
    /// let dragged = Transform { scale: 2.0, x: 150.0, y: 30.0 };
    /// assert_eq!(dragged.within(size), Transform { scale: 2.0, x: 0.0, y: 0.0 });
    /// // The right and bottom edges stop the view as well.
    /// let far = Transform { scale: 2.0, x: -5000.0, y: -5000.0 };
    /// assert_eq!(far.within(size), Transform { scale: 2.0, x: -800.0, y: -400.0 });
    /// // Zoomed out past everything, the view is the whole content.
    /// let out = Transform { scale: 0.4, x: 300.0, y: 100.0 };
    /// assert_eq!(out.within(size), Transform::IDENTITY);
    /// ```
    #[must_use]
    pub fn within(self, size: impl Into<kurbo::Size>) -> Self {
        let size = size.into();
        let scale = self.scale.max(1.0);
        // The content spans `shift` to `shift + scale * length` on screen, and must cover 0 to `length`.
        let held = |shift: f64, length: f64| shift.clamp(length * (1.0 - scale), 0.0);
        Self {
            scale,
            x: held(self.x, size.width),
            y: held(self.y, size.height),
        }
    }

    /// Returns where the transform puts `point`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::Transform};
    ///
    /// let zoom = Transform::IDENTITY.translated(2.0, 3.0).scaled(2.0);
    /// assert_eq!(zoom.apply((4.0, 5.0)), Point::new(10.0, 13.0));
    /// ```
    pub fn apply(self, point: impl Into<Point>) -> Point {
        let point = point.into();
        Point::new(point.x * self.scale + self.x, point.y * self.scale + self.y)
    }

    /// Returns the point that the transform puts at `point`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::Transform};
    ///
    /// let zoom = Transform::IDENTITY.translated(2.0, 3.0).scaled(2.0);
    /// assert_eq!(zoom.invert((4.0, 5.0)), Point::new(1.0, 1.0));
    /// ```
    pub fn invert(self, point: impl Into<Point>) -> Point {
        let point = point.into();
        Point::new(
            (point.x - self.x) / self.scale,
            (point.y - self.y) / self.scale,
        )
    }

    /// Returns the domain that a horizontal `scale` shows under this transform.
    ///
    /// Build the zoomed scale from the two values and the same range. A
    /// clamped scale cannot be zoomed out, because it inverts no position
    /// outside its range.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{scale::Linear, zoom::Transform};
    ///
    /// let x = Linear::new([0.0, 100.0], (0.0, 400.0));
    /// let zoom = Transform::IDENTITY.scaled_about((200.0, 0.0), 2.0);
    /// assert_eq!(zoom.rescale_x(&x), (25.0, 75.0));
    /// ```
    pub fn rescale_x<S: Continuous>(self, scale: &S) -> (S::Value, S::Value) {
        let (start, end) = scale.range();
        let shown = |position| scale.invert(self.invert((position, 0.0)).x);
        (shown(start), shown(end))
    }

    /// Returns the domain that a vertical `scale` shows under this transform.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{scale::Linear, zoom::Transform};
    ///
    /// let y = Linear::new([0.0, 100.0], (400.0, 0.0));
    /// let zoom = Transform { scale: 1.0, x: 0.0, y: 100.0 };
    /// assert_eq!(zoom.rescale_y(&y), (25.0, 125.0));
    /// ```
    pub fn rescale_y<S: Continuous>(self, scale: &S) -> (S::Value, S::Value) {
        let (start, end) = scale.range();
        let shown = |position| scale.invert(self.invert((0.0, position)).y);
        (shown(start), shown(end))
    }
}

/// A zoom and a pan along one axis: `scale` enlarges about the axis' start, then `shift` moves.
///
/// Two of these make a [`PlaneZoom`], where each axis has a scale of its
/// own. A chart needs that when a scroll over its x axis is to zoom x alone.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::zoom::AxisZoom;
///
/// let zoom = AxisZoom { scale: 2.0, shift: 10.0 };
/// assert_eq!(zoom.apply(5.0), 20.0);
/// assert_eq!(zoom.invert(20.0), 5.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisZoom {
    /// The enlargement. One leaves sizes alone.
    pub scale: f64,
    /// The shift along the axis, in pixels, after scaling.
    pub shift: f64,
}

impl Default for AxisZoom {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl AxisZoom {
    /// The zoom that changes nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::AxisZoom;
    ///
    /// assert_eq!(AxisZoom::IDENTITY.apply(7.0), 7.0);
    /// ```
    pub const IDENTITY: Self = Self {
        scale: 1.0,
        shift: 0.0,
    };

    /// Returns where the zoom puts `position`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::AxisZoom;
    ///
    /// assert_eq!(AxisZoom { scale: 3.0, shift: -6.0 }.apply(4.0), 6.0);
    /// ```
    pub fn apply(self, position: f64) -> f64 {
        position * self.scale + self.shift
    }

    /// Returns the position that the zoom puts at `position`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::AxisZoom;
    ///
    /// assert_eq!(AxisZoom { scale: 3.0, shift: -6.0 }.invert(6.0), 4.0);
    /// ```
    pub fn invert(self, position: f64) -> f64 {
        (position - self.shift) / self.scale
    }

    /// Returns this zoom enlarged by `factor`, with the content at `position` on screen held still.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::AxisZoom;
    ///
    /// let before = AxisZoom { scale: 1.5, shift: 20.0 };
    /// let after = before.scaled_about(100.0, 2.0);
    /// assert_eq!(after.scale, 3.0);
    /// assert_eq!(after.invert(100.0), before.invert(100.0));
    /// ```
    #[must_use]
    pub fn scaled_about(self, position: f64, factor: f64) -> Self {
        Self {
            scale: self.scale * factor,
            shift: position - (position - self.shift) * factor,
        }
    }

    /// Returns this zoom, or the nearest one whose scale lies from `least` to `most`.
    ///
    /// `from` is the zoom this one was stepped from. A step past a limit is
    /// cut short about the position the step held still, as in [`Transform::limited`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::AxisZoom;
    ///
    /// let from = AxisZoom { scale: 8.0, shift: -30.0 };
    /// let held = from.scaled_about(100.0, 4.0).limited(from, 0.5, 10.0);
    /// assert_eq!(held.scale, 10.0);
    /// assert!((held.invert(100.0) - from.invert(100.0)).abs() < 1e-9);
    /// ```
    #[must_use]
    pub fn limited(self, from: Self, least: f64, most: f64) -> Self {
        let scale = self.scale.clamp(least, most);
        let grown = self.scale / from.scale;
        if scale == self.scale || grown == 1.0 || !grown.is_finite() {
            return Self { scale, ..self };
        }
        let held = (self.shift - from.shift * grown) / (1.0 - grown);
        from.scaled_about(held, scale / from.scale)
    }

    /// Returns this zoom moved so that an axis of `length` shows nothing from outside its unzoomed span.
    ///
    /// An end of the view that would pass an end of the content stops
    /// there. A scale below 1 becomes 1, where the whole content fills the axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::AxisZoom;
    ///
    /// assert_eq!(AxisZoom { scale: 2.0, shift: 150.0 }.within(800.0).shift, 0.0);
    /// assert_eq!(AxisZoom { scale: 2.0, shift: -5000.0 }.within(800.0).shift, -800.0);
    /// assert_eq!(AxisZoom { scale: 0.4, shift: 300.0 }.within(800.0), AxisZoom::IDENTITY);
    /// ```
    #[must_use]
    pub fn within(self, length: f64) -> Self {
        let scale = self.scale.max(1.0);
        Self {
            scale,
            shift: self.shift.clamp(length * (1.0 - scale), 0.0),
        }
    }

    /// Returns the domain that `scale` shows under this zoom.
    ///
    /// Build the zoomed scale from the two values and the same range.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{scale::Linear, zoom::AxisZoom};
    ///
    /// let x = Linear::new([0.0, 100.0], (0.0, 400.0));
    /// let zoom = AxisZoom::IDENTITY.scaled_about(200.0, 2.0);
    /// assert_eq!(zoom.rescale(&x), (25.0, 75.0));
    /// ```
    pub fn rescale<S: Continuous>(self, scale: &S) -> (S::Value, S::Value) {
        let (start, end) = scale.range();
        (
            scale.invert(self.invert(start)),
            scale.invert(self.invert(end)),
        )
    }
}

/// The axes that a zoom step acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axes {
    /// Both, as a scroll over the plot does.
    Both,
    /// The horizontal axis alone, as a scroll over a bottom axis does.
    X,
    /// The vertical axis alone.
    Y,
}

/// A zoom and a pan with a scale of its own along each axis.
///
/// Where a [`Transform`] enlarges both axes alike, this lets one axis zoom
/// while the other stays, and lets each stop at its own limit.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::{kurbo::Point, zoom::{Axes, PlaneZoom, Transform}};
///
/// let step = Transform::IDENTITY.scaled_about((100.0, 50.0), 2.0);
/// let zoom = PlaneZoom::IDENTITY.then(step, Axes::X);
/// assert_eq!((zoom.x.scale, zoom.y.scale), (2.0, 1.0));
/// assert_eq!(zoom.apply((100.0, 50.0)), Point::new(100.0, 50.0));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneZoom {
    /// The zoom along the horizontal axis.
    pub x: AxisZoom,
    /// The zoom along the vertical axis.
    pub y: AxisZoom,
}

impl PlaneZoom {
    /// The zoom that changes nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::PlaneZoom};
    ///
    /// assert_eq!(PlaneZoom::IDENTITY.apply((3.0, 4.0)), Point::new(3.0, 4.0));
    /// ```
    pub const IDENTITY: Self = Self {
        x: AxisZoom::IDENTITY,
        y: AxisZoom::IDENTITY,
    };

    /// Returns where the zoom puts `point`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::{AxisZoom, PlaneZoom}};
    ///
    /// let zoom = PlaneZoom { x: AxisZoom { scale: 2.0, shift: 1.0 }, y: AxisZoom::IDENTITY };
    /// assert_eq!(zoom.apply((5.0, 5.0)), Point::new(11.0, 5.0));
    /// ```
    pub fn apply(self, point: impl Into<Point>) -> Point {
        let point = point.into();
        Point::new(self.x.apply(point.x), self.y.apply(point.y))
    }

    /// Returns the point that the zoom puts at `point`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{kurbo::Point, zoom::{AxisZoom, PlaneZoom}};
    ///
    /// let zoom = PlaneZoom { x: AxisZoom { scale: 2.0, shift: 1.0 }, y: AxisZoom::IDENTITY };
    /// assert_eq!(zoom.invert((11.0, 5.0)), Point::new(5.0, 5.0));
    /// ```
    pub fn invert(self, point: impl Into<Point>) -> Point {
        let point = point.into();
        Point::new(self.x.invert(point.x), self.y.invert(point.y))
    }

    /// Returns this zoom with `step` applied on top of it, along `axes` only.
    ///
    /// `step` is a change on screen, such as a wheel's zoom about the
    /// pointer or a drag's shift. Along an axis that is left out, the zoom stays.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::zoom::{Axes, PlaneZoom, Transform};
    ///
    /// let drag = Transform { scale: 1.0, x: 30.0, y: -12.0 };
    /// let panned = PlaneZoom::IDENTITY.then(drag, Axes::Y);
    /// assert_eq!((panned.x.shift, panned.y.shift), (0.0, -12.0));
    /// let both = PlaneZoom::IDENTITY.then(drag, Axes::Both);
    /// assert_eq!((both.x.shift, both.y.shift), (30.0, -12.0));
    /// ```
    #[must_use]
    pub fn then(self, step: Transform, axes: Axes) -> Self {
        let stepped = |zoom: AxisZoom, shift: f64| AxisZoom {
            scale: step.scale * zoom.scale,
            shift: step.scale * zoom.shift + shift,
        };
        Self {
            x: if axes == Axes::Y {
                self.x
            } else {
                stepped(self.x, step.x)
            },
            y: if axes == Axes::X {
                self.y
            } else {
                stepped(self.y, step.y)
            },
        }
    }
}

impl From<Transform> for PlaneZoom {
    fn from(transform: Transform) -> Self {
        Self::IDENTITY.then(transform, Axes::Both)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scale::Linear;

    #[test]
    fn scaling_about_a_point_composes_as_visx_does() {
        let before = Transform {
            scale: 2.0,
            x: 30.0,
            y: -10.0,
        };
        let after = before.scaled_about((50.0, 40.0), 1.1);
        assert!((after.scale - 2.2).abs() < 1e-12);
        assert!((after.x - 28.0).abs() < 1e-12);
        assert!((after.y - -15.0).abs() < 1e-12);
    }

    #[test]
    fn rescaling_a_reversed_range_keeps_the_domain_order() {
        let y = Linear::new([0.0, 10.0], (100.0, 0.0));
        let zoom = Transform::IDENTITY.scaled_about((0.0, 100.0), 2.0);
        assert_eq!(zoom.rescale_y(&y), (0.0, 5.0));
    }

    #[test]
    fn a_step_past_a_limit_stops_at_it_about_the_same_point() {
        let from = Transform {
            scale: 2.0,
            x: 40.0,
            y: -15.0,
        };
        let pointer = Point::new(320.0, 180.0);
        for (factor, expected) in [(100.0, 16.0), (0.001, 0.5), (1.5, 3.0), (0.5, 1.0)] {
            let limited = from.scaled_about(pointer, factor).limited(from, 0.5, 16.0);
            assert!((limited.scale - expected).abs() < 1e-12, "factor {factor}");
            assert!((limited.invert(pointer) - from.invert(pointer)).hypot() < 1e-9);
        }
    }

    #[test]
    fn a_pan_is_not_changed_by_the_limits_of_scale() {
        let from = Transform {
            scale: 4.0,
            x: 0.0,
            y: 0.0,
        };
        let panned = Transform {
            x: 250.0,
            y: -80.0,
            ..from
        };
        assert_eq!(panned.limited(from, 0.5, 16.0), panned);
    }

    #[test]
    fn a_zoom_out_near_an_edge_keeps_that_edge_and_opens_the_other_way() {
        let size = (800.0, 400.0);
        // Four times in, looking at the content's left edge and its vertical middle.
        let mut view = Transform {
            scale: 4.0,
            x: 0.0,
            y: -600.0,
        };
        let pointer = Point::new(600.0, 200.0);
        let mut steps = 0;
        while view.scale > 1.0 {
            let next = view
                .scaled_about(pointer, 0.8)
                .limited(view, 1.0, 100.0)
                .within(size);
            // The left edge of the content never leaves the left edge of the frame.
            assert_eq!(next.x, 0.0, "step {steps}");
            assert!(next.y <= 0.0 && next.y >= 400.0 * (1.0 - next.scale));
            assert!(next.scale < view.scale);
            (view, steps) = (next, steps + 1);
        }
        assert_eq!(view, Transform::IDENTITY);
        assert!(steps > 3);
    }

    #[test]
    fn a_view_inside_the_content_is_left_alone() {
        let inside = Transform {
            scale: 3.0,
            x: -700.0,
            y: -250.0,
        };
        assert_eq!(inside.within((800.0, 400.0)), inside);
        assert_eq!(
            Transform::IDENTITY.within((800.0, 400.0)),
            Transform::IDENTITY
        );
    }

    #[test]
    fn a_plane_zoom_made_from_a_transform_puts_points_where_it_does() {
        let transform = Transform {
            scale: 2.5,
            x: -40.0,
            y: 12.0,
        };
        let zoom = PlaneZoom::from(transform);
        for point in [(0.0, 0.0), (100.0, 50.0), (-7.0, 300.0)] {
            assert_eq!(zoom.apply(point), transform.apply(point));
            assert_eq!(zoom.invert(point), transform.invert(point));
        }
    }

    #[test]
    fn a_step_along_one_axis_leaves_the_other_alone() {
        let pointer = Point::new(320.0, 180.0);
        let start = PlaneZoom::from(Transform {
            scale: 2.0,
            x: 10.0,
            y: -30.0,
        });
        let step = Transform::IDENTITY.scaled_about(pointer, 3.0);
        let along_x = start.then(step, Axes::X);
        assert_eq!(along_x.y, start.y);
        assert_eq!(along_x.x.scale, 6.0);
        assert!((along_x.x.invert(pointer.x) - start.x.invert(pointer.x)).abs() < 1e-12);
        let along_y = start.then(step, Axes::Y);
        assert_eq!(along_y.x, start.x);
        assert!((along_y.y.invert(pointer.y) - start.y.invert(pointer.y)).abs() < 1e-12);
        let both = start.then(step, Axes::Both);
        assert_eq!((both.x, both.y), (along_x.x, along_y.y));
    }

    #[test]
    fn each_axis_stops_at_its_own_limit() {
        let (width, height) = (800.0, 400.0);
        // x is zoomed in four times, y only by a quarter more than nothing.
        let mut zoom = PlaneZoom {
            x: AxisZoom {
                scale: 4.0,
                shift: -1200.0,
            },
            y: AxisZoom {
                scale: 1.25,
                shift: -50.0,
            },
        };
        let out = Transform::IDENTITY.scaled_about((400.0, 200.0), 0.7);
        let mut y_stopped_first = false;
        for _ in 0..20 {
            let next = zoom.then(out, Axes::Both);
            zoom = PlaneZoom {
                x: next.x.limited(zoom.x, 1.0, 100.0).within(width),
                y: next.y.limited(zoom.y, 1.0, 100.0).within(height),
            };
            y_stopped_first |= zoom.y == AxisZoom::IDENTITY && zoom.x.scale > 1.0;
        }
        assert!(y_stopped_first);
        assert_eq!(zoom, PlaneZoom::IDENTITY);
    }
}
