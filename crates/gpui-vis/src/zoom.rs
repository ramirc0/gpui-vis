//! Zooming and panning with the wheel, a pinch or a drag.
//!
//! The view owns what is zoomed: a domain or a [`Transform`]. A frame reports
//! the next value to a listener, and the view stores it and redraws.

use std::rc::Rc;

use gpui::{App, Window};
pub use gpui_vis_layout::zoom::Transform;

use crate::{Frame, scale::Continuous};

impl Frame<'_> {
    /// Calls `listener` with the domain `scale` should show after each wheel or pinch step over this frame.
    ///
    /// Scrolling up or pinching outward zooms in about the pointer. Scrolling
    /// sideways pans. The domain comes in the order of the scale's range, so
    /// build the next scale from it. The listener may limit the domain before
    /// storing it. A listener from `cx.listener` fits.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::Cell, rc::Rc};
    ///
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let visible = Rc::new(Cell::new((0.0, 100.0)));
    /// let element = chart(move |frame| {
    ///     let (from, to) = visible.get();
    ///     let x = scale::Linear::new([from, to], frame.x_range());
    ///     frame.draw(axis::bottom(&x));
    ///     let visible = visible.clone();
    ///     frame.on_zoom_x(&x, move |domain, window, _| {
    ///         visible.set(*domain);
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_zoom_x<S: Continuous>(
        &mut self,
        scale: &S,
        listener: impl Fn(&(S::Value, S::Value), &mut Window, &mut App) + 'static,
    ) {
        let scale = scale.clone();
        self.on_wheel(move |wheel, window, cx| {
            listener(&wheel.zoomed.rescale_x(&scale), window, cx);
        });
    }

    /// Calls `listener` with the domain a vertical `scale` should show after each wheel or pinch step over this frame.
    ///
    /// Scrolling up or pinching outward zooms in about the pointer. The
    /// domain comes in the order of the scale's range.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::Cell, rc::Rc};
    ///
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let visible = Rc::new(Cell::new((0.0, 100.0)));
    /// let element = chart(move |frame| {
    ///     let (from, to) = visible.get();
    ///     let y = scale::Linear::new([from, to], frame.y_range());
    ///     frame.draw(axis::left(&y));
    ///     let visible = visible.clone();
    ///     frame.on_zoom_y(&y, move |domain, window, _| {
    ///         visible.set(*domain);
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_zoom_y<S: Continuous>(
        &mut self,
        scale: &S,
        listener: impl Fn(&(S::Value, S::Value), &mut Window, &mut App) + 'static,
    ) {
        let scale = scale.clone();
        self.on_wheel(move |wheel, window, cx| {
            listener(&wheel.zoomed.rescale_y(&scale), window, cx);
        });
    }

    /// Calls `listener` with the transform that follows `transform` after each zoom or pan step over this frame.
    ///
    /// The wheel and a pinch zoom about the pointer. A drag pans, and so does
    /// scrolling sideways. The transform maps the content's coordinates to
    /// this frame's. Draw each point through [`Transform::apply`], or zoom two
    /// scales with [`Transform::rescale_x`] and [`Transform::rescale_y`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::Cell, rc::Rc};
    ///
    /// use gpui_vis::{Circle, chart, zoom::Transform};
    ///
    /// let zoom = Rc::new(Cell::new(Transform::IDENTITY));
    /// let element = chart(move |frame| {
    ///     let transform = zoom.get();
    ///     for center in [(40.0, 40.0), (90.0, 60.0)] {
    ///         frame.fill(Circle::new(transform.apply(center), 4.0 * transform.scale), gpui::blue());
    ///     }
    ///     let zoom = zoom.clone();
    ///     frame.on_zoom(transform, move |next, window, _| {
    ///         zoom.set(*next);
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_zoom(
        &mut self,
        transform: Transform,
        listener: impl Fn(&Transform, &mut Window, &mut App) + 'static,
    ) {
        let listener = Rc::new(listener);
        self.on_wheel({
            let listener = listener.clone();
            move |wheel, window, cx| {
                // The wheel's change applies on top of the transform the frame was drawn with.
                let Transform { scale, x, y } = wheel.zoomed;
                let next = Transform {
                    scale: scale * transform.scale,
                    x: scale * transform.x + x,
                    y: scale * transform.y + y,
                };
                listener(&next, window, cx);
            }
        });
        self.on_drag(move |drag, window, cx| {
            let travel = drag.current - drag.start;
            let next = Transform {
                x: transform.x + travel.x,
                y: transform.y + travel.y,
                ..transform
            };
            listener(&next, window, cx);
        });
    }
}
