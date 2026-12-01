//! Legends: a swatch and a label for each entry of a scale.

use gpui::{
    App, Background, IntoElement, ParentElement as _, Refineable as _, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, px,
};

/// The mark drawn beside each legend label.
///
/// # Examples
///
/// ```
/// use gpui_vis::{Legend, Swatch};
///
/// let series = [("2023", gpui::blue()), ("2024", gpui::red())];
/// let legend = Legend::new(series).swatch(Swatch::Line);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Swatch {
    /// A filled square, for bars and areas.
    #[default]
    Square,
    /// A filled circle, for dots.
    Circle,
    /// A short rule, for lines.
    Line,
}

/// A GPUI element that lists labels, each beside a swatch of its color.
///
/// The legend is laid out by GPUI, outside any chart, so it can sit above,
/// below or beside one. Its text follows the surrounding text style at 12
/// pixels. GPUI's style methods apply to the legend's outer box.
///
/// # Examples
///
/// ```
/// use gpui::{ParentElement, Styled, div, px};
/// use gpui_vis::{Legend, chart, scale};
///
/// let color = scale::Ordinal::new(["Apples", "Pears"], [gpui::red(), gpui::green()]);
/// let legend = Legend::new(color.entries()).text_size(px(11.));
/// let bars = chart(move |frame| {
///     // Fill each bar with `color[name]`.
/// });
/// let element = div().flex().flex_col().size_full().child(legend).child(bars.flex_1());
/// ```
#[derive(IntoElement)]
pub struct Legend {
    entries: Vec<(SharedString, Background)>,
    swatch: Swatch,
    vertical: bool,
    style: StyleRefinement,
}

impl Legend {
    /// Creates a legend with one entry per label and paint, in a row that wraps.
    ///
    /// `Ordinal::entries` yields such pairs. For a `Threshold` scale, turn each extent into a label first.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Legend, scale};
    ///
    /// let heat = scale::Threshold::new([0.0, 25.0], [gpui::blue(), gpui::green(), gpui::red()]);
    /// let legend = Legend::new(heat.entries().map(|((from, to), color)| {
    ///     let label = match (from.is_finite(), to.is_finite()) {
    ///         (false, _) => format!("below {to}"),
    ///         (_, false) => format!("{from} and above"),
    ///         _ => format!("{from} to {to}"),
    ///     };
    ///     (label, color)
    /// }));
    /// ```
    pub fn new<L, P>(entries: impl IntoIterator<Item = (L, P)>) -> Self
    where
        L: Into<SharedString>,
        P: Into<Background>,
    {
        let entry = |(label, paint): (L, P)| (label.into(), paint.into());
        Self {
            entries: entries.into_iter().map(entry).collect(),
            swatch: Swatch::default(),
            vertical: false,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the mark drawn beside each label. The default is a square.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Legend, Swatch};
    ///
    /// let legend = Legend::new([("Observed", gpui::black())]).swatch(Swatch::Circle);
    /// ```
    pub fn swatch(mut self, swatch: Swatch) -> Self {
        self.swatch = swatch;
        self
    }

    /// Stacks the entries in a column instead of a row.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Legend;
    ///
    /// let legend = Legend::new([("North", gpui::blue()), ("South", gpui::red())]).vertical();
    /// ```
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

impl Styled for Legend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Legend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let swatch = self.swatch;
        let entries = self.entries.into_iter().map(move |(label, paint)| {
            let mark = match swatch {
                Swatch::Square => div().size(px(10.)).rounded(px(2.)),
                Swatch::Circle => div().size(px(10.)).rounded_full(),
                Swatch::Line => div().w(px(16.)).h(px(2.)),
            };
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(6.))
                .child(mark.flex_none().bg(paint))
                .child(label)
        });
        let mut list = div().flex().gap_x(px(16.)).gap_y(px(4.)).text_size(px(12.));
        list = if self.vertical {
            list.flex_col()
        } else {
            list.flex_wrap()
        };
        list.style().refine(&self.style);
        list.children(entries)
    }
}
