//! What the pointer does over a frame, and who is told.

use gpui_vis_layout::zoom::Transform;
use std::rc::Rc;

use gpui::{App, Window};
use kurbo::{Point, Rect, Vec2};

/// A press of the left button inside a frame and where the pointer has gone since.
///
/// Both points are in the listening frame's coordinates. The pointer may leave
/// the frame during a drag, so `current` can lie outside it.
///
/// # Examples
///
/// ```
/// use gpui_vis::{Drag, Point};
///
/// let drag = Drag { start: Point::new(10.0, 20.0), current: Point::new(40.0, 20.0), ended: false };
/// assert_eq!((drag.current - drag.start).x, 30.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    /// Where the button went down.
    pub start: Point,
    /// Where the pointer is now.
    pub current: Point,
    /// Whether the button was released. A press without movement reports one ended drag.
    pub ended: bool,
}

/// The zoom of a wheel or a pinch.
pub(crate) struct Wheel {
    /// Every step since the frame was drawn, as one change, in the listening
    /// frame's coordinates. A fast wheel sends several steps before the next
    /// frame, and a listener that started each from the frame's state would
    /// keep only the last.
    pub(crate) zoomed: Transform,
}

/// A frame's interest in one kind of event.
pub(crate) struct Listener<E> {
    /// The listening frame, in the chart's coordinates.
    pub(crate) area: Rect,
    /// From the listening frame's coordinates to the chart's.
    pub(crate) offset: Vec2,
    pub(crate) handler: Rc<Handler<E>>,
}

pub(crate) type Handler<E> = dyn Fn(&E, &mut Window, &mut App);

impl<E> Clone for Listener<E> {
    fn clone(&self) -> Self {
        Self {
            area: self.area,
            offset: self.offset,
            handler: self.handler.clone(),
        }
    }
}

/// Every listener a chart's closure registered in one frame.
#[derive(Default)]
pub(crate) struct Listeners {
    pub(crate) clicks: Vec<Listener<Point>>,
    pub(crate) drags: Vec<Listener<Drag>>,
    pub(crate) wheels: Vec<Listener<Wheel>>,
}
