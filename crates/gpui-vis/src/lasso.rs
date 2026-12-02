//! Selecting marks by drawing around them.

use std::{cell::RefCell, rc::Rc};

use gpui::{App, CursorStyle, Modifiers, Window};
pub use gpui_vis_layout::lasso::Lasso;
use kurbo::{Line, Point, Rect};

use crate::{Curve, Frame, Stroke, shape};

/// The least distance, in pixels, between two corners of a lasso as it is drawn.
const LEAST_STEP: f64 = 2.0;

/// A lasso as a drag has drawn it so far.
///
/// # Examples
///
/// ```
/// use gpui::Modifiers;
/// use gpui_vis::lasso::{Lasso, LassoDrag};
///
/// let drag = LassoDrag {
///     lasso: Lasso::new([(0.0, 0.0), (9.0, 0.0), (0.0, 9.0)]),
///     ended: true,
///     pressed_with: Modifiers::shift(),
/// };
/// assert!(drag.ended && drag.lasso.contains((2.0, 2.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct LassoDrag {
    /// The pointer's path since the press, in the listening frame's coordinates.
    pub lasso: Lasso,
    /// Whether the button was released.
    pub ended: bool,
    /// The modifier keys that were held when the button went down.
    pub pressed_with: Modifiers,
}

impl Frame<'_> {
    /// Calls `listener` with the lasso that a drag over this frame draws, and draws `drawn`.
    ///
    /// The lasso follows the pointer from the press on, and its end joins
    /// its start. A pointer that leaves this frame draws along the frame's
    /// edge, as a brush stops there. The listener is told at each move, and a last time with
    /// `ended` set. Keep the lasso and pass it back as `drawn` to show its
    /// outline, in this frame's coordinates. Drop it when the drag has
    /// ended, or keep it to leave the outline on the chart.
    ///
    /// A press without movement reports a lasso of one corner, which holds
    /// nothing. That clears a selection, as a click outside a brush does.
    /// [`Lasso::mapped`] turns the lasso into one over the data, and
    /// [`Lasso::indices_inside`] finds the points it holds. Call this after
    /// drawing the marks, so the outline lies over them. A listener from
    /// `cx.listener` fits.
    ///
    /// A frame that also pans with [`Frame::on_zoom`] gives the plain drag to
    /// the pan. Its listener here acts only on a drag whose `pressed_with`
    /// has shift, which a pan ignores.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::RefCell, rc::Rc};
    ///
    /// use gpui_vis::{Circle, chart, lasso::Lasso};
    ///
    /// let points: Vec<(f64, f64)> = (0..400).map(|step| (f64::from(step % 20) * 16.0, f64::from(step / 20) * 16.0)).collect();
    /// let lasso: Rc<RefCell<Option<Lasso>>> = Rc::default();
    /// let element = chart(move |frame| {
    ///     for point in &points {
    ///         let picked = lasso.borrow().as_ref().is_some_and(|lasso| lasso.contains(*point));
    ///         frame.fill(Circle::new(*point, 3.0), if picked { gpui::red() } else { gpui::blue() });
    ///     }
    ///     let next = lasso.clone();
    ///     frame.on_lasso(lasso.borrow().as_ref(), move |drag, window, _| {
    ///         next.replace(Some(drag.lasso.clone()));
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_lasso(
        &mut self,
        drawn: Option<&Lasso>,
        listener: impl Fn(&LassoDrag, &mut Window, &mut App) + 'static,
    ) {
        let (x, y) = (self.x_range(), self.y_range());
        let area = Rect::new(x.0, y.1, x.1, y.0);
        self.cursor(area, CursorStyle::Crosshair);
        if let Some(lasso) = drawn
            && let [first, .., last] = lasso.corners()
        {
            let ink = self.theme().text;
            self.fill(lasso.path(), ink.opacity(0.08));
            self.stroke(
                shape::line(lasso.corners().iter().copied(), Curve::Linear),
                ink,
            );
            // The way back to the start, which a release would close.
            self.stroke(
                Line::new(*last, *first),
                Stroke::new(ink.opacity(0.6)).dashed(4.0, 3.0),
            );
        }

        // The listener under a press takes the whole drag, and so does its path.
        let path: Rc<RefCell<Vec<Point>>> = Rc::default();
        self.on_drag(move |drag, window, cx| {
            let mut corners = path.borrow_mut();
            if corners.is_empty() {
                corners.push(drag.start);
            }
            let last = corners[corners.len() - 1];
            // A drag goes on outside the frame.
            let current = Point::new(
                drag.current.x.clamp(area.x0, area.x1),
                drag.current.y.clamp(area.y0, area.y1),
            );
            if (current - last).hypot() >= LEAST_STEP {
                corners.push(current);
            }
            let lasso_drag = LassoDrag {
                lasso: Lasso::new(corners.iter().copied()),
                ended: drag.ended,
                pressed_with: drag.pressed_with,
            };
            if drag.ended {
                corners.clear();
            }
            drop(corners);
            listener(&lasso_drag, window, cx);
        });
    }
}
