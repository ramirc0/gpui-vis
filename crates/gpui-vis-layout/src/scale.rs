//! Scales map data values to positions, and positions back to values.

mod band;
mod continuous;
mod linear;
mod log;
mod ordinal;
mod pow;
mod radial;
mod sequential;
mod symlog;
mod threshold;
mod tick_format;
mod ticks;
mod time;
mod time_ticks;

pub use band::Band;
pub use continuous::Transformed;
pub use linear::Linear;
pub use log::Log;
pub use ordinal::Ordinal;
pub use pow::Pow;
pub use radial::Radial;
pub use sequential::{Diverging, Sequential};
pub use symlog::Symlog;
pub use threshold::Threshold;
pub use tick_format::tick_format;
pub use ticks::{nice, tick_increment, tick_step, ticks};
pub use time::Time;

/// A labeled value on a scale, such as one axis tick or one grid line.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::{Linear, Positional};
///
/// let ticks = Positional::ticks(&Linear::new([0.0, 10.0], (0.0, 100.0)), 2);
/// let middle = &ticks[1];
/// assert_eq!((middle.value, middle.position, middle.label.as_str()), (5.0, 50.0, "5"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Tick<V> {
    /// The data value.
    pub value: V,
    /// Where the scale places the value.
    pub position: f64,
    /// The value as text, at a precision that tells adjacent ticks apart.
    pub label: String,
}

/// A scale whose output is a position. Axes and grids are drawn from it.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::{Band, Linear, Positional};
///
/// fn positions(scale: &impl Positional) -> Vec<f64> {
///     scale.ticks(2).iter().map(|tick| tick.position).collect()
/// }
///
/// assert_eq!(positions(&Linear::new([0.0, 10.0], (0.0, 100.0))), [0.0, 50.0, 100.0]);
/// assert_eq!(positions(&Band::new(["a", "b"], (0.0, 100.0))), [25.0, 75.0]);
/// ```
pub trait Positional {
    /// The data type the scale places.
    type Value;

    /// Returns the positions of the first and last domain values, in that order.
    ///
    /// The first exceeds the second on a vertical axis that grows upward.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::{Linear, Positional};
    ///
    /// let y = Linear::new([0.0, 10.0], (200.0, 0.0));
    /// assert_eq!(Positional::range(&y), (200.0, 0.0));
    /// ```
    fn range(&self) -> (f64, f64);

    /// Returns about `count` round values across the domain, with positions and labels.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::{Band, Positional};
    ///
    /// let ticks = Positional::ticks(&Band::new(["a", "b"], (0.0, 100.0)), 10);
    /// let labels: Vec<&str> = ticks.iter().map(|tick| tick.label.as_str()).collect();
    /// assert_eq!(labels, ["a", "b"]);
    /// ```
    fn ticks(&self, count: usize) -> Vec<Tick<Self::Value>>;
}

/// A positional scale that also maps positions back to values. Zoom and brush need it.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::{Continuous, Linear, Log};
///
/// fn middle<S: Continuous>(scale: &S) -> S::Value {
///     let (start, end) = scale.range();
///     scale.invert((start + end) / 2.0)
/// }
///
/// assert_eq!(middle(&Linear::new([0.0, 100.0], (0.0, 300.0))), 50.0);
/// assert_eq!(middle(&Log::new([1.0, 100.0], (0.0, 300.0))).round(), 10.0);
/// ```
pub trait Continuous: Positional + Clone + 'static {
    /// Returns the position of `value`, or NaN when the value cannot be placed.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::{Continuous, Linear};
    ///
    /// let x = Linear::new([0.0, 10.0], (0.0, 100.0));
    /// assert_eq!(Continuous::at(&x, &2.5), 25.0);
    /// ```
    fn at(&self, value: &Self::Value) -> f64;

    /// Returns the value at `position`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::{Continuous, Linear};
    ///
    /// let x = Linear::new([0.0, 10.0], (0.0, 100.0));
    /// assert_eq!(Continuous::invert(&x, 25.0), 2.5);
    /// ```
    fn invert(&self, position: f64) -> Self::Value;
}
