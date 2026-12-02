//! Zooming and panning with the wheel, a pinch or a drag.
//!
//! The view owns what is zoomed: a domain or a [`Transform`]. A frame reports
//! the next value to a listener, and the view stores it and redraws.

use std::rc::Rc;

use gpui::{App, Window};
pub use gpui_vis_layout::zoom::{Axes, AxisZoom, PlaneZoom, Transform};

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
    /// scrolling sideways. A drag pressed with shift does not pan, so that
    /// [`Frame::on_lasso`] can take it on the same frame. The transform maps the content's coordinates to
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
            if drag.pressed_with.shift {
                return;
            }
            let travel = drag.current - drag.start;
            let next = Transform {
                x: transform.x + travel.x,
                y: transform.y + travel.y,
                ..transform
            };
            listener(&next, window, cx);
        });
    }

    /// Reports the next [`PlaneZoom`] as the wheel turns, a pinch moves or a drag pulls over this frame, along `axes`.
    ///
    /// A plot registers itself with [`Axes::Both`]. A frame laid over the
    /// bottom axis, as wide as the plot, registers with [`Axes::X`], and one
    /// over the left axis, as high as the plot, with [`Axes::Y`]. A scroll
    /// over an axis then zooms that axis alone, and a drag there pans it
    /// alone. A drag pressed with shift does not pan. The listener limits
    /// the value, with [`AxisZoom::limited`] and [`AxisZoom::within`],
    /// before it stores it.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Margin, chart, scale, zoom::{Axes, PlaneZoom}};
    ///
    /// let zoom = PlaneZoom::IDENTITY;
    /// let element = chart(move |frame| {
    ///     let height = frame.height();
    ///     let under = Margin { top: height - 40.0, right: 0.0, bottom: 0.0, left: 50.0 };
    ///     frame.inset(under).on_zoom_along(zoom, Axes::X, |next, _, _| println!("{next:?}"));
    ///     let mut plot = frame.inset(Margin { top: 0.0, right: 0.0, bottom: 40.0, left: 50.0 });
    ///     let whole = scale::Linear::new([0.0, 100.0], plot.x_range());
    ///     let (low, high) = zoom.x.rescale(&whole);
    ///     let x = scale::Linear::new([low, high], plot.x_range());
    ///     plot.on_zoom_along(zoom, Axes::Both, |next, _, _| println!("{next:?}"));
    /// });
    /// ```
    pub fn on_zoom_along(
        &mut self,
        zoom: PlaneZoom,
        axes: Axes,
        listener: impl Fn(&PlaneZoom, &mut Window, &mut App) + 'static,
    ) {
        let listener = Rc::new(listener);
        self.on_wheel({
            let listener = listener.clone();
            move |wheel, window, cx| listener(&zoom.then(wheel.zoomed, axes), window, cx)
        });
        self.on_drag(move |drag, window, cx| {
            if drag.pressed_with.shift {
                return;
            }
            let travel = drag.current - drag.start;
            let pull = Transform {
                scale: 1.0,
                x: travel.x,
                y: travel.y,
            };
            listener(&zoom.then(pull, axes), window, cx);
        });
    }
}
