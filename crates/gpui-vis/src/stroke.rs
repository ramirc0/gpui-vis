//! Stroke styles.

use gpui::{Background, Hsla, Rgba};

/// How an outline is drawn: its paint and its width.
///
/// A color converts to a stroke one pixel wide, so `frame.stroke(shape, color)` works.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub(crate) paint: Background,
    pub(crate) width: f64,
}

impl Stroke {
    /// Creates a stroke one pixel wide.
    pub fn new(paint: impl Into<Background>) -> Self {
        Self {
            paint: paint.into(),
            width: 1.0,
        }
    }

    /// Sets the width in pixels.
    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }
}

impl From<Hsla> for Stroke {
    fn from(color: Hsla) -> Self {
        Self::new(color)
    }
}

impl From<Rgba> for Stroke {
    fn from(color: Rgba) -> Self {
        Self::new(color)
    }
}

impl From<Background> for Stroke {
    fn from(paint: Background) -> Self {
        Self::new(paint)
    }
}
