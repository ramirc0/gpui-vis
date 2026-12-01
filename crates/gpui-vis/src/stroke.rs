//! Stroke styles.

use gpui::{Background, Hsla, Rgba};

/// How an outline is drawn: its paint, its width and its dashes.
///
/// A color converts to a solid stroke one pixel wide, so `frame.stroke(shape, color)` works.
///
/// # Examples
///
/// ```
/// use gpui_vis::Stroke;
///
/// let rule = Stroke::new(gpui::black()).width(2.0).dashed(4.0, 2.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub(crate) paint: Background,
    pub(crate) width: f64,
    /// The lengths of a dash and of the gap after it.
    pub(crate) dash: Option<(f64, f64)>,
}

impl Stroke {
    /// Creates a solid stroke one pixel wide.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Stroke;
    ///
    /// let hairline = Stroke::new(gpui::rgb(0x9ca3af));
    /// ```
    pub fn new(paint: impl Into<Background>) -> Self {
        Self {
            paint: paint.into(),
            width: 1.0,
            dash: None,
        }
    }

    /// Sets the width in pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Stroke;
    ///
    /// let bold = Stroke::new(gpui::blue()).width(2.5);
    /// ```
    pub fn width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }

    /// Breaks the stroke into dashes `dash` pixels long, `gap` pixels apart.
    ///
    /// The stroke stays solid unless `dash` is positive and `gap` is not negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Stroke;
    ///
    /// let dotted = Stroke::new(gpui::black()).dashed(1.0, 3.0);
    /// ```
    pub fn dashed(mut self, dash: f64, gap: f64) -> Self {
        self.dash = (dash > 0.0 && gap >= 0.0 && (dash + gap).is_finite()).then_some((dash, gap));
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
