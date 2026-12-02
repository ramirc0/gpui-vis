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
pub trait Positional {
    /// The data type the scale places.
    type Value;

    /// Returns the positions of the first and last domain values, in that order.
    ///
    /// The first exceeds the second on a vertical axis that grows upward.
    fn range(&self) -> (f64, f64);

    /// Returns about `count` round values across the domain, with positions and labels.
    fn ticks(&self, count: usize) -> Vec<Tick<Self::Value>>;
}

/// A positional scale that also maps positions back to values. Zoom and brush need it.
pub trait Continuous: Positional + Clone + 'static {
    /// Returns the position of `value`, or NaN when the value cannot be placed.
    fn at(&self, value: &Self::Value) -> f64;

    /// Returns the value at `position`.
    fn invert(&self, position: f64) -> Self::Value;
}
