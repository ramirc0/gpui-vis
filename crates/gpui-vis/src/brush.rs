//! Selecting an interval along an axis by dragging.

use gpui::{App, CursorStyle, Window};
pub use gpui_vis_layout::brush::{Brush, Grip};
use kurbo::{Point, Rect, RoundedRect};

use crate::{Frame, scale::Continuous};

/// How far a handle extends along the brushed axis and across it, in pixels.
const HANDLE: (f64, f64) = (6.0, 28.0);

/// The axis a brush selects along.
#[derive(Clone, Copy)]
enum Along {
    X,
    Y,
}

impl Along {
    fn position(self, point: Point) -> f64 {
        match self {
            Self::X => point.x,
            Self::Y => point.y,
        }
    }

    /// Returns the rectangle from `lower` to `upper` along the axis and over `across` on the other one.
    fn span(self, (lower, upper): (f64, f64), across: (f64, f64)) -> Rect {
        match self {
            Self::X => Rect::new(lower, across.0, upper, across.1),
            Self::Y => Rect::new(across.0, lower, across.1, upper),
        }
    }
}

impl Frame<'_> {
    /// Draws `selection` as a band across this frame and calls `listener` with the next selection as a drag changes it.
    ///
    /// A drag outside the band selects a new interval. A drag on the band
    /// moves it, and a drag on one of its ends resizes it. A click outside
    /// clears the selection. The selection is a pair of the scale's values in
    /// the order of its range, so it stays with the data when the scale
    /// changes. Call this after drawing the marks, so the band lies over them.
    /// A listener from `cx.listener` fits.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::Cell, rc::Rc};
    ///
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let picked = Rc::new(Cell::new(Some((20.0, 40.0))));
    /// let element = chart(move |frame| {
    ///     let x = scale::Linear::new([0.0, 100.0], frame.x_range());
    ///     frame.draw(axis::bottom(&x));
    ///     let next = picked.clone();
    ///     frame.on_brush_x(&x, picked.get(), move |selection, window, _| {
    ///         next.set(*selection);
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_brush_x<S: Continuous>(
        &mut self,
        scale: &S,
        selection: Option<(S::Value, S::Value)>,
        listener: impl Fn(&Option<(S::Value, S::Value)>, &mut Window, &mut App) + 'static,
    ) {
        self.brush(Along::X, scale, selection, listener);
    }

    /// Draws `selection` as a band across this frame and calls `listener` with the next selection as a drag changes it.
    ///
    /// This is [`Frame::on_brush_x`] for a vertical scale.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::Cell, rc::Rc};
    ///
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let picked = Rc::new(Cell::new(None));
    /// let element = chart(move |frame| {
    ///     let y = scale::Linear::new([0.0, 100.0], frame.y_range());
    ///     frame.draw(axis::left(&y));
    ///     let next = picked.clone();
    ///     frame.on_brush_y(&y, picked.get(), move |selection, window, _| {
    ///         next.set(*selection);
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_brush_y<S: Continuous>(
        &mut self,
        scale: &S,
        selection: Option<(S::Value, S::Value)>,
        listener: impl Fn(&Option<(S::Value, S::Value)>, &mut Window, &mut App) + 'static,
    ) {
        self.brush(Along::Y, scale, selection, listener);
    }

    fn brush<S: Continuous>(
        &mut self,
        along: Along,
        scale: &S,
        selection: Option<(S::Value, S::Value)>,
        listener: impl Fn(&Option<(S::Value, S::Value)>, &mut Window, &mut App) + 'static,
    ) {
        let (x, y) = (self.x_range(), (self.y_range().1, self.y_range().0));
        let ((start, end), across, resize) = match along {
            Along::X => (x, y, CursorStyle::ResizeLeftRight),
            Along::Y => (y, x, CursorStyle::ResizeUpDown),
        };
        let pixels = selection.map(|(from, to)| (scale.at(&from), scale.at(&to)));
        let brush = Brush::new((start, end), pixels);

        self.cursor(along.span((start, end), across), CursorStyle::Crosshair);
        if let Some((lower, upper)) = brush.selection() {
            let (text, surface, border) = {
                let theme = self.theme();
                (theme.text, theme.surface, theme.axis)
            };
            let shown = (lower.max(start), upper.min(end));
            if shown.0 < shown.1 {
                self.fill(along.span(shown, across), text.opacity(0.12));
                self.cursor(along.span(shown, across), CursorStyle::OpenHand);
            }
            let middle = (across.0 + across.1) / 2.0;
            let half = (
                HANDLE.0 / 2.0,
                HANDLE.1.min((across.1 - across.0) / 2.0) / 2.0,
            );
            for edge in [lower, upper] {
                if edge < start || edge > end {
                    continue;
                }
                self.fill(along.span((edge - 0.5, edge + 0.5), across), border);
                let handle = along.span(
                    (edge - half.0, edge + half.0),
                    (middle - half.1, middle + half.1),
                );
                self.fill(RoundedRect::from_rect(handle, 2.0), border);
                self.fill(RoundedRect::from_rect(handle.inset(-1.0), 1.0), surface);
                self.cursor(along.span((edge - 4.0, edge + 4.0), across), resize);
            }
        }

        let scale = scale.clone();
        let reversed = scale.range().0 > scale.range().1;
        self.on_drag(move |drag, window, cx| {
            let picked = brush
                .dragged(along.position(drag.start), along.position(drag.current))
                .map(|(lower, upper)| {
                    let (first, last) = if reversed {
                        (upper, lower)
                    } else {
                        (lower, upper)
                    };
                    (scale.invert(first), scale.invert(last))
                });
            listener(&picked, window, cx);
        });
    }
}
