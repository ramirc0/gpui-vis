//! Named data for an [`XyChart`](crate::XyChart).

use gpui::{Hsla, SharedString};
use gpui_vis_layout::{jiff::Timestamp, shape::Curve};

/// Where a point of a [`Series`] sits along the x axis.
///
/// Its variant picks the x scale of an [`XyChart`](crate::XyChart): time,
/// linear or band. Timestamps, numbers and strings convert into it.
///
/// # Examples
///
/// ```
/// use gpui_vis::XValue;
///
/// assert_eq!(XValue::from(2.5), XValue::Number(2.5));
/// assert_eq!(XValue::from("Mon"), XValue::Category("Mon".into()));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum XValue {
    /// An instant, placed by a time scale.
    Time(Timestamp),
    /// A number, placed by a linear scale.
    Number(f64),
    /// A name, placed by a band scale in order of first appearance.
    Category(SharedString),
}

impl XValue {
    /// Returns the value as a number: milliseconds since the Unix epoch for an instant, NaN for a name.
    pub(crate) fn number(&self) -> f64 {
        match self {
            Self::Time(instant) => instant.as_millisecond() as f64,
            Self::Number(number) => *number,
            Self::Category(_) => f64::NAN,
        }
    }
}

impl From<Timestamp> for XValue {
    fn from(instant: Timestamp) -> Self {
        Self::Time(instant)
    }
}

impl From<f64> for XValue {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<&'static str> for XValue {
    fn from(name: &'static str) -> Self {
        Self::Category(name.into())
    }
}

impl From<String> for XValue {
    fn from(name: String) -> Self {
        Self::Category(name.into())
    }
}

impl From<SharedString> for XValue {
    fn from(name: SharedString) -> Self {
        Self::Category(name)
    }
}

/// How an [`XyChart`](crate::XyChart) draws a series.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    Line,
    Area,
    Dots,
    Bars,
}

/// One named set of points for an [`XyChart`](crate::XyChart), and the mark that draws it.
///
/// The name shows in the chart's tooltip. A point with a non-finite y is a gap.
///
/// # Examples
///
/// ```
/// use gpui_vis::{Curve, Series, XyChart};
///
/// let rainfall = [("Mon", 2.0), ("Tue", 0.0), ("Wed", 7.5)];
/// let forecast = [("Mon", 1.0), ("Tue", 1.5), ("Wed", 6.0)];
/// let chart = XyChart::new()
///     .series(Series::bars("Rainfall", rainfall))
///     .series(Series::line("Forecast", forecast).curve(Curve::MonotoneX));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub(crate) name: SharedString,
    pub(crate) mark: Mark,
    pub(crate) points: Vec<(XValue, f64)>,
    pub(crate) curve: Curve,
    pub(crate) color: Option<Hsla>,
}

impl Series {
    fn new<X: Into<XValue>>(
        name: impl Into<SharedString>,
        mark: Mark,
        points: impl IntoIterator<Item = (X, f64)>,
    ) -> Self {
        Self {
            name: name.into(),
            mark,
            points: points.into_iter().map(|(x, y)| (x.into(), y)).collect(),
            curve: Curve::Linear,
            color: None,
        }
    }

    /// Creates a series drawn as a line through its points, in the order given.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Series;
    ///
    /// let squares = Series::line("Squares", (0..10).map(|n| (f64::from(n), f64::from(n * n))));
    /// ```
    pub fn line<X: Into<XValue>>(
        name: impl Into<SharedString>,
        points: impl IntoIterator<Item = (X, f64)>,
    ) -> Self {
        Self::new(name, Mark::Line, points)
    }

    /// Creates a series drawn as a line with the area down to zero filled.
    ///
    /// The y axis then includes zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{
    ///     Series,
    ///     jiff::{Timestamp, ToSpan},
    /// };
    ///
    /// let start: Timestamp = "2024-03-01T00:00:00Z".parse()?;
    /// let closes = [93.2, 95.4, 98.8];
    /// let days = closes.iter().zip(0..).map(|(close, day)| (start + (24 * day).hours(), *close));
    /// let series = Series::area("Close", days);
    /// # Ok::<(), gpui_vis::jiff::Error>(())
    /// ```
    pub fn area<X: Into<XValue>>(
        name: impl Into<SharedString>,
        points: impl IntoIterator<Item = (X, f64)>,
    ) -> Self {
        Self::new(name, Mark::Area, points)
    }

    /// Creates a series drawn as one dot per point.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Series;
    ///
    /// let series = Series::dots("Trials", [(0.3, 1.2), (0.8, 0.4), (0.5, 2.0)]);
    /// ```
    pub fn dots<X: Into<XValue>>(
        name: impl Into<SharedString>,
        points: impl IntoIterator<Item = (X, f64)>,
    ) -> Self {
        Self::new(name, Mark::Dots, points)
    }

    /// Creates a series drawn as one bar per point, from zero to the point.
    ///
    /// The y axis then includes zero. Several bar series sit side by side at
    /// each x, or on top of each other in a chart that is
    /// [`stacked`](crate::XyChart::stacked).
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Series;
    ///
    /// let series = Series::bars("Visitors", [("Mon", 120.0), ("Tue", 95.0)]);
    /// ```
    pub fn bars<X: Into<XValue>>(
        name: impl Into<SharedString>,
        points: impl IntoIterator<Item = (X, f64)>,
    ) -> Self {
        Self::new(name, Mark::Bars, points)
    }

    /// Sets the curve of a line or an area. The default is [`Curve::Linear`]. Dots and bars ignore it.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Curve, Series};
    ///
    /// let series = Series::line("Level", [(0.0, 1.0), (1.0, 3.0), (2.0, 2.0)]).curve(Curve::Step);
    /// ```
    pub fn curve(mut self, curve: Curve) -> Self {
        self.curve = curve;
        self
    }

    /// Sets the color. By default each series takes the next color of the theme's palette.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Series;
    ///
    /// let series = Series::dots("Outliers", [(0.3, 9.0)]).color(gpui::red());
    /// ```
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}
