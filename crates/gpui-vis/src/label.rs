//! Text placed at a point.

use gpui::{Hsla, SharedString};
use kurbo::{Point, Vec2};

use crate::{Draw, Frame};

/// A single line of text placed relative to a point.
///
/// The font family comes from the surrounding GPUI text style. The size and
/// color come from the chart's theme unless set here.
///
/// # Examples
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
    degrees: f64,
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
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let label = Label::new("Revenue");
    /// assert_eq!(label, Label::new("Revenue").at((0.0, 0.0)).right_of());
    /// ```
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            at: Point::ZERO,
            placement: Placement::RightOf,
            color: None,
            size: None,
            degrees: 0.0,
        }
    }

    /// Sets the point the label is placed against.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Label, Point};
    ///
    /// let label = Label::new("Peak").at((120.0, 40.0));
    /// assert_eq!(label, Label::new("Peak").at(Point::new(120.0, 40.0)));
    /// ```
    pub fn at(mut self, point: impl Into<Point>) -> Self {
        self.at = point.into();
        self
    }

    /// Starts the text at the point, centered on it vertically. This is the default.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let name = Label::new("Austin").at((208.0, 40.0)).right_of();
    /// ```
    pub fn right_of(mut self) -> Self {
        self.placement = Placement::RightOf;
        self
    }

    /// Ends the text at the point, centered on it vertically.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let tick = Label::new("100").at((-8.0, 40.0)).left_of();
    /// ```
    pub fn left_of(mut self) -> Self {
        self.placement = Placement::LeftOf;
        self
    }

    /// Rests the text's baseline on the point, centered on it horizontally.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let value = Label::new("42").at((60.0, 118.0)).above();
    /// ```
    pub fn above(mut self) -> Self {
        self.placement = Placement::Above;
        self
    }

    /// Hangs the text from the point by the top of its capital letters, centered on it horizontally.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let tick = Label::new("Jan").at((60.0, 208.0)).below();
    /// ```
    pub fn below(mut self) -> Self {
        self.placement = Placement::Below;
        self
    }

    /// Centers the text on the point in both directions.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let share = Label::new("38%").at((150.0, 150.0)).centered();
    /// ```
    pub fn centered(mut self) -> Self {
        self.placement = Placement::Centered;
        self
    }

    /// Sets the text color.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let warning = Label::new("Over budget").color(gpui::red());
    /// ```
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets the font size in pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let title = Label::new("Daily closes").size(18.0);
    /// ```
    pub fn size(mut self, size: f64) -> Self {
        self.size = Some(size);
        self
    }

    /// Turns the label clockwise by `degrees` about its point.
    ///
    /// The placement applies before the turn. `above().rotated(-90.0)` gives text
    /// that reads upward, with its baseline on the point.
    ///
    /// GPUI draws glyphs upright only, so a turned label goes through its SVG
    /// renderer. That has three effects:
    ///
    /// - The renderer loads the system fonts on first use, in the background.
    ///   Turned labels appear once that ends.
    /// - The renderer does not see fonts that the application added at run time.
    ///   It falls back to a sans-serif font for them.
    /// - Each distinct label is cached as an image until the window closes. Turn
    ///   static text such as titles, not text that changes every frame.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Label;
    ///
    /// let title = Label::new("Temperature (°C)").at((12.0, 150.0)).above().rotated(-90.0);
    /// ```
    pub fn rotated(mut self, degrees: f64) -> Self {
        self.degrees = degrees;
        self
    }
}

impl Draw for Label {
    fn draw(self, frame: &mut Frame<'_>) {
        let size = self.size.unwrap_or(frame.theme().font_size);
        let color = self.color.unwrap_or(frame.theme().text);
        let placement = self.placement;
        let offset = move |width: f64, ascent: f64, cap_height: f64| {
            let x = match placement {
                Placement::RightOf => 0.0,
                Placement::LeftOf => -width,
                Placement::Above | Placement::Below | Placement::Centered => -width / 2.0,
            };
            let baseline = match placement {
                Placement::Above => 0.0,
                Placement::Below => cap_height,
                Placement::RightOf | Placement::LeftOf | Placement::Centered => cap_height / 2.0,
            };
            Vec2::new(x, baseline - ascent)
        };
        frame.text(self.text, size, color, self.at, self.degrees, offset);
    }
}
