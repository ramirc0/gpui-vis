//! The zoom transform: a scale about the origin, then a shift.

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
}
