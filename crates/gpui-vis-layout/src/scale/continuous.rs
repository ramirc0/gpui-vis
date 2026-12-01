//! The machinery shared by the numeric scales, after d3-scale's `continuous.js` and `linear.js`.

use std::fmt;

use super::{Continuous, Positional, Tick, tick_format, tick_increment, ticks};
use crate::{
    format::{Notation, Specifier},
    javascript,
};

/// What tells one numeric scale from another: how it bends the domain or the range.
///
/// The defaults describe a linear scale.
pub trait Transform: Copy + fmt::Debug + Default + PartialEq + 'static {
    /// Maps a domain value to the space where the scale is a straight line.
    fn transformed(&self, value: f64, _domain: (f64, f64)) -> f64 {
        value
    }

    /// Reverses [`Transform::transformed`].
    fn untransformed(&self, transformed: f64, _domain: (f64, f64)) -> f64 {
        transformed
    }

    /// Maps a position to the space where positions are interpolated.
    fn interpolant(&self, position: f64) -> f64 {
        position
    }

    /// Reverses [`Transform::interpolant`].
    fn position(&self, interpolant: f64) -> f64 {
        interpolant
    }

    /// Widens `domain` to round values, for about `count` ticks.
    fn nice(&self, domain: (f64, f64), count: usize) -> (f64, f64) {
        let (mut start, mut stop) = domain;
        let mut previous = None;
        for _ in 0..10 {
            let step = tick_increment(start, stop, count as f64);
            if Some(step) == previous {
                return (start, stop);
            } else if step > 0.0 {
                start = (start / step).floor() * step;
                stop = (stop / step).ceil() * step;
            } else if step < 0.0 {
                start = (start * step).ceil() / step;
                stop = (stop * step).floor() / step;
            } else {
                break;
            }
            previous = Some(step);
        }
        domain
    }

    /// Returns about `count` round values across `domain`, each with its label.
    fn ticks(&self, domain: (f64, f64), count: usize) -> Vec<(f64, String)> {
        let grouped_fixed = Specifier {
            comma: true,
            notation: Notation::Fixed,
            ..Specifier::default()
        };
        let format = tick_format(domain.0, domain.1, count as f64, grouped_fixed);
        ticks(domain.0, domain.1, count as f64)
            .into_iter()
            .map(|value| (value, format.text(value)))
            .collect()
    }
}

/// A scale from a numeric domain to positions.
///
/// [`Linear`](super::Linear), [`Log`](super::Log), [`Pow`](super::Pow),
/// [`Symlog`](super::Symlog) and [`Radial`](super::Radial) are this type with
/// different transforms. They share the methods below.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::{Linear, Pow};
///
/// let straight = Linear::new([0.0, 100.0], (0.0, 10.0));
/// let curved = Pow::sqrt([0.0, 100.0], (0.0, 10.0));
/// assert_eq!(straight.at(25.0), 2.5);
/// assert_eq!(curved.at(25.0), 5.0);
/// assert_eq!(straight.domain(), curved.domain());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transformed<T> {
    domain: (f64, f64),
    range: (f64, f64),
    clamped: bool,
    rounded: bool,
    pub(super) transform: T,
}

impl<T: Transform> Transformed<T> {
    /// Creates a scale from the extent of `values` to `range`.
    ///
    /// The smallest value maps to `range.0` and the largest to `range.1`.
    /// Non-finite values are ignored. Without any finite value the domain is `(0, 1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// let x = Linear::new([3.0, 9.0, f64::NAN, 5.0], (0.0, 600.0));
    /// assert_eq!(x.domain(), (3.0, 9.0));
    /// assert_eq!(x.at(6.0), 300.0);
    /// ```
    pub fn new(values: impl IntoIterator<Item = f64>, range: (f64, f64)) -> Self {
        let mut extent: Option<(f64, f64)> = None;
        for value in values.into_iter().filter(|value| value.is_finite()) {
            extent = Some(match extent {
                Some((low, high)) => (low.min(value), high.max(value)),
                None => (value, value),
            });
        }
        Self {
            domain: extent.unwrap_or((0.0, 1.0)),
            range,
            clamped: false,
            rounded: false,
            transform: T::default(),
        }
    }

    /// Widens the domain to contain `value`. A non-finite value is ignored.
    ///
    /// `including(0.0)` anchors bars and areas at zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// let y = Linear::new([12.0, 87.0], (300.0, 0.0)).including(0.0);
    /// assert_eq!(y.domain(), (0.0, 87.0));
    /// ```
    pub fn including(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.domain = (self.domain.0.min(value), self.domain.1.max(value));
        }
        self
    }

    /// Widens the domain to round values, for about ten ticks.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::{Linear, Log};
    ///
    /// assert_eq!(Linear::new([12.0, 87.0], (0.0, 1.0)).nice().domain(), (10.0, 90.0));
    /// assert_eq!(Log::new([12.0, 87.0], (0.0, 1.0)).nice().domain(), (10.0, 100.0));
    /// ```
    pub fn nice(self) -> Self {
        self.nice_for(10)
    }

    /// Widens the domain to round values, for about `count` ticks.
    ///
    /// The first and last ticks for the same count then sit on the domain's
    /// ends. A [`Log`](super::Log) scale widens to powers of its base, whatever the count.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// assert_eq!(Linear::new([12.0, 87.0], (0.0, 1.0)).nice_for(5).domain(), (0.0, 100.0));
    /// ```
    pub fn nice_for(mut self, count: usize) -> Self {
        self.domain = self.transform.nice(self.domain, count);
        self
    }

    /// Confines positions to the range and inverted values to the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// let x = Linear::new([0.0, 10.0], (0.0, 100.0)).clamped();
    /// assert_eq!(x.at(25.0), 100.0);
    /// assert_eq!(x.invert(-40.0), 0.0);
    /// ```
    pub fn clamped(mut self) -> Self {
        self.clamped = true;
        self
    }

    /// Rounds positions to whole numbers.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// let x = Linear::new([0.0, 3.0], (0.0, 100.0)).rounded();
    /// assert_eq!(x.at(1.0), 33.0);
    /// ```
    pub fn rounded(mut self) -> Self {
        self.rounded = true;
        self
    }

    /// Returns the smallest and largest domain values.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// assert_eq!(Linear::new([4.0, 1.0, 2.0], (0.0, 1.0)).domain(), (1.0, 4.0));
    /// ```
    pub fn domain(&self) -> (f64, f64) {
        self.domain
    }

    /// Returns the positions of the smallest and largest domain values.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// assert_eq!(Linear::new([1.0, 4.0], (300.0, 0.0)).range(), (300.0, 0.0));
    /// ```
    pub fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Returns the position of `value`.
    ///
    /// The position is NaN for NaN, and for a value the scale cannot place,
    /// such as zero on a [`Log`](super::Log) scale. A domain of zero width
    /// maps every value to the middle of the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::{Linear, Log};
    ///
    /// assert_eq!(Linear::new([0.0, 10.0], (0.0, 200.0)).at(2.5), 50.0);
    /// assert_eq!(Log::new([1.0, 100.0], (0.0, 200.0)).at(10.0), 100.0);
    /// ```
    pub fn at(&self, value: f64) -> f64 {
        let value = if self.clamped {
            self.clamp(value)
        } else {
            value
        };
        let transformed = |value| self.transform.transformed(value, self.domain);
        let fraction = normalize(
            (transformed(self.domain.0), transformed(self.domain.1)),
            transformed(value),
        );
        let position = self
            .transform
            .position(interpolate(self.interpolants(), fraction));
        if self.rounded {
            javascript::round(position)
        } else {
            position
        }
    }

    /// Returns the value at `position`.
    ///
    /// A range of zero width maps every position to the middle of the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// let y = Linear::new([0.0, 10.0], (200.0, 0.0));
    /// assert_eq!(y.invert(150.0), 2.5);
    /// ```
    pub fn invert(&self, position: f64) -> f64 {
        let transformed = |value| self.transform.transformed(value, self.domain);
        let mut domain = (transformed(self.domain.0), transformed(self.domain.1));
        let mut range = self.interpolants();
        if range.1 < range.0 {
            domain = (domain.1, domain.0);
            range = (range.1, range.0);
        }
        let fraction = normalize(range, self.transform.interpolant(position));
        let value = self
            .transform
            .untransformed(interpolate(domain, fraction), self.domain);
        if self.clamped {
            self.clamp(value)
        } else {
            value
        }
    }

    /// Returns about `count` round values across the domain, with positions and labels.
    ///
    /// Labels carry enough digits to tell adjacent ticks apart. A
    /// [`Log`](super::Log) scale leaves some labels empty, so a crowded axis
    /// keeps its tick marks and stays readable.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Linear;
    ///
    /// let ticks = Linear::new([0.0, 1.0], (0.0, 100.0)).ticks(2);
    /// let labels: Vec<&str> = ticks.iter().map(|tick| tick.label.as_str()).collect();
    /// assert_eq!(labels, ["0.0", "0.5", "1.0"]);
    /// assert_eq!(ticks[1].position, 50.0);
    /// ```
    pub fn ticks(&self, count: usize) -> Vec<Tick<f64>> {
        self.transform
            .ticks(self.domain, count)
            .into_iter()
            .map(|(value, label)| Tick {
                value,
                position: self.at(value),
                label,
            })
            .collect()
    }

    fn clamp(&self, value: f64) -> f64 {
        value.clamp(self.domain.0, self.domain.1)
    }

    fn interpolants(&self) -> (f64, f64) {
        (
            self.transform.interpolant(self.range.0),
            self.transform.interpolant(self.range.1),
        )
    }
}

impl<T: Transform> Positional for Transformed<T> {
    type Value = f64;

    fn range(&self) -> (f64, f64) {
        self.range
    }

    fn ticks(&self, count: usize) -> Vec<Tick<f64>> {
        Transformed::ticks(self, count)
    }
}

impl<T: Transform> Continuous for Transformed<T> {
    fn at(&self, value: &f64) -> f64 {
        Transformed::at(self, *value)
    }

    fn invert(&self, position: f64) -> f64 {
        Transformed::invert(self, position)
    }
}

/// Returns where `value` sits within `span`, as a fraction. A span of zero width gives one half.
fn normalize(span: (f64, f64), value: f64) -> f64 {
    let width = span.1 - span.0;
    if width.is_nan() {
        f64::NAN
    } else if width == 0.0 {
        0.5
    } else {
        (value - span.0) / width
    }
}

fn interpolate(span: (f64, f64), fraction: f64) -> f64 {
    span.0 * (1.0 - fraction) + span.1 * fraction
}
