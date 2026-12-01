//! Text placed at a point.

use gpui::{Hsla, SharedString};
use kurbo::Point;

use crate::{Draw, Frame};

/// A single line of text placed relative to a point.
///
/// The font family comes from the surrounding GPUI text style. The size and
/// color come from the chart's theme unless set here.
///
/// ```
/// use gpui_vis::Label;
///
/// let label = Label::new("Peak").at((120.0, 40.0)).above();
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    text: SharedString,
    at: Point,
    placement: Placement,
    color: Option<Hsla>,
    size: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Placement {
    RightOf,
    LeftOf,
    Above,
    Below,
    Centered,
}

impl Label {
    /// Creates a label that starts at the frame's origin. Newlines become spaces.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            at: Point::ZERO,
            placement: Placement::RightOf,
            color: None,
            size: None,
        }
    }

    /// Sets the point the label is placed against.
    pub fn at(mut self, point: impl Into<Point>) -> Self {
        self.at = point.into();
        self
    }

    /// Starts the text at the point, centered on it vertically. This is the default.
    pub fn right_of(mut self) -> Self {
        self.placement = Placement::RightOf;
        self
    }

    /// Ends the text at the point, centered on it vertically.
    pub fn left_of(mut self) -> Self {
        self.placement = Placement::LeftOf;
        self
    }

    /// Rests the text's baseline on the point, centered on it horizontally.
    pub fn above(mut self) -> Self {
        self.placement = Placement::Above;
        self
    }

    /// Hangs the text from the point by the top of its capital letters, centered on it horizontally.
    pub fn below(mut self) -> Self {
        self.placement = Placement::Below;
        self
    }

    /// Centers the text on the point in both directions.
    pub fn centered(mut self) -> Self {
        self.placement = Placement::Centered;
        self
    }

    /// Sets the text color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the font size in pixels.
    pub fn size(mut self, size: f64) -> Self {
        self.size = Some(size);
        self
    }
}

impl Draw for Label {
    fn draw(self, frame: &mut Frame<'_>) {
        let size = self.size.unwrap_or(frame.theme().font_size);
        let color = self.color.unwrap_or(frame.theme().text);
        let (at, placement) = (self.at, self.placement);
        frame.text(self.text, size, color, |width, ascent, cap_height| {
            let x = match placement {
                Placement::RightOf => at.x,
                Placement::LeftOf => at.x - width,
                Placement::Above | Placement::Below | Placement::Centered => at.x - width / 2.0,
            };
            let baseline = match placement {
                Placement::Above => at.y,
                Placement::Below => at.y + cap_height,
                Placement::RightOf | Placement::LeftOf | Placement::Centered => {
                    at.y + cap_height / 2.0
                }
            };
            Point::new(x, baseline - ascent)
        });
    }
}
