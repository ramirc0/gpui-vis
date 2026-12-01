//! The linear scale, after d3-scale's `continuous.js` and `linear.js`.

use super::{Continuous, Positional, Tick, tick_increment, tick_step, ticks};
use crate::javascript;

/// Maps a numeric domain to positions with a straight line.
///
/// ```
/// use gpui_vis_layout::scale::Linear;
///
/// let y = Linear::new([12.0, 87.0], (300.0, 0.0)).including(0.0).nice();
/// assert_eq!(y.domain(), (0.0, 90.0));
/// assert_eq!(y.at(45.0), 150.0);
/// assert_eq!(y.invert(150.0), 45.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linear {
    domain: (f64, f64),
    range: (f64, f64),
    clamped: bool,
    rounded: bool,
}

impl Linear {
    /// Creates a scale from the extent of `values` to `range`.
    ///
    /// The smallest value maps to `range.0` and the largest to `range.1`.
    /// Non-finite values are ignored. Without any finite value the domain is `(0, 1)`.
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
        }
    }

    /// Widens the domain to contain `value`. A non-finite value is ignored.
    ///
    /// `including(0.0)` anchors bars and areas at zero.
    pub fn including(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.domain = (self.domain.0.min(value), self.domain.1.max(value));
        }
        self
    }

    /// Widens the domain to round values, for about ten ticks.
    pub fn nice(self) -> Self {
        self.nice_for(10)
    }

    /// Widens the domain to round values, for about `count` ticks.
    ///
    /// The first and last of [`Linear::ticks`] for the same count then sit on the domain's ends.
    pub fn nice_for(mut self, count: usize) -> Self {
        let (mut start, mut stop) = self.domain;
        let mut previous = None;
        for _ in 0..10 {
            let step = tick_increment(start, stop, count as f64);
            if Some(step) == previous {
                self.domain = (start, stop);
                return self;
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
        self
    }

    /// Confines [`Linear::at`] to the range and [`Linear::invert`] to the domain.
    pub fn clamped(mut self) -> Self {
        self.clamped = true;
        self
    }

    /// Rounds positions to whole numbers.
    pub fn rounded(mut self) -> Self {
        self.rounded = true;
        self
    }

    /// Returns the smallest and largest domain values.
    pub fn domain(&self) -> (f64, f64) {
        self.domain
    }

    /// Returns the positions of the smallest and largest domain values.
    pub fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Returns the position of `value`.
    ///
    /// NaN gives NaN. A domain of zero width maps every value to the middle of the range.
    pub fn at(&self, value: f64) -> f64 {
        let value = if self.clamped {
            self.clamp(value)
        } else {
            value
        };
        let position = interpolate(self.range, normalize(self.domain, value));
        if self.rounded {
            javascript::round(position)
        } else {
            position
        }
    }

    /// Returns the value at `position`.
    ///
    /// A range of zero width maps every position to the middle of the domain.
    pub fn invert(&self, position: f64) -> f64 {
        let (domain, range) = if self.range.1 < self.range.0 {
            ((self.domain.1, self.domain.0), (self.range.1, self.range.0))
        } else {
            (self.domain, self.range)
        };
        let value = interpolate(domain, normalize(range, position));
        if self.clamped {
            self.clamp(value)
        } else {
            value
        }
    }

    /// Returns about `count` round values across the domain, with positions and labels.
    ///
    /// Labels carry enough decimals to tell adjacent ticks apart.
    pub fn ticks(&self, count: usize) -> Vec<Tick<f64>> {
        let (start, stop) = self.domain;
        let decimals = decimals_for(tick_step(start, stop, count as f64));
        ticks(start, stop, count as f64)
            .into_iter()
            .map(|value| Tick {
                value,
                position: self.at(value),
                label: fixed(value, decimals),
            })
            .collect()
    }

    fn clamp(&self, value: f64) -> f64 {
        value.clamp(self.domain.0, self.domain.1)
    }
}

impl Positional for Linear {
    type Value = f64;

    fn range(&self) -> (f64, f64) {
        self.range
    }

    fn ticks(&self, count: usize) -> Vec<Tick<f64>> {
        Linear::ticks(self, count)
    }
}

impl Continuous for Linear {
    fn at(&self, value: &f64) -> f64 {
        Linear::at(self, *value)
    }

    fn invert(&self, position: f64) -> f64 {
        Linear::invert(self, position)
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

/// Returns the decimals that tell ticks `step` apart, after d3-format's `precisionFixed`.
fn decimals_for(step: f64) -> usize {
    if !step.is_finite() {
        return 6;
    }
    let scientific = format!("{:e}", step.abs());
    let exponent: i32 = scientific
        .split_once('e')
        .and_then(|(_, exponent)| exponent.parse().ok())
        .unwrap_or(0);
    (-exponent).max(0) as usize
}

/// Formats with a fixed number of decimals, grouped thousands and a typographic minus.
fn fixed(value: f64, decimals: usize) -> String {
    let digits = format!("{:.*}", decimals, value.abs());
    let (integer, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
    let rounds_to_zero = digits.bytes().all(|byte| byte == b'0' || byte == b'.');
    let mut label = String::with_capacity(digits.len() + digits.len() / 3 + 3);
    if value < 0.0 && !rounds_to_zero {
        label.push('\u{2212}');
    }
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            label.push(',');
        }
        label.push(digit);
    }
    if !fraction.is_empty() {
        label.push('.');
        label.push_str(fraction);
    }
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_is_the_extent_of_finite_values() {
        let scale = Linear::new([3.0, f64::NAN, -2.0, f64::INFINITY, 7.5], (0.0, 1.0));
        assert_eq!(scale.domain(), (-2.0, 7.5));
    }

    #[test]
    fn domain_without_finite_values_is_the_unit_interval() {
        assert_eq!(Linear::new([], (0.0, 1.0)).domain(), (0.0, 1.0));
        assert_eq!(Linear::new([f64::NAN], (0.0, 1.0)).domain(), (0.0, 1.0));
    }

    #[test]
    fn including_widens_the_domain() {
        let scale = Linear::new([2.0, 5.0], (0.0, 1.0));
        assert_eq!(scale.including(0.0).domain(), (0.0, 5.0));
        assert_eq!(scale.including(9.0).domain(), (2.0, 9.0));
        assert_eq!(scale.including(3.0).domain(), (2.0, 5.0));
        assert_eq!(scale.including(f64::NAN).domain(), (2.0, 5.0));
    }

    #[test]
    fn nan_has_no_position() {
        assert!(Linear::new([0.0, 1.0], (0.0, 100.0)).at(f64::NAN).is_nan());
        assert!(
            Linear::new([0.0, 1.0], (0.0, 100.0))
                .clamped()
                .at(f64::NAN)
                .is_nan()
        );
    }

    #[test]
    fn a_reversed_range_places_larger_values_first() {
        let y = Linear::new([0.0, 10.0], (200.0, 0.0));
        assert_eq!(y.at(0.0), 200.0);
        assert_eq!(y.at(10.0), 0.0);
        assert_eq!(y.at(2.5), 150.0);
        assert_eq!(y.invert(150.0), 2.5);
    }

    #[test]
    fn rounded_positions_are_whole() {
        let scale = Linear::new([0.0, 3.0], (0.0, 100.0)).rounded();
        assert_eq!(scale.at(1.0), 33.0);
        assert_eq!(scale.at(2.0), 67.0);
    }

    #[test]
    fn ticks_carry_positions() {
        let scale = Linear::new([0.0, 10.0], (0.0, 200.0));
        let positions: Vec<f64> = scale.ticks(5).iter().map(|tick| tick.position).collect();
        assert_eq!(positions, [0.0, 40.0, 80.0, 120.0, 160.0, 200.0]);
    }

    #[test]
    fn labels_group_thousands_and_hide_a_negative_zero() {
        assert_eq!(fixed(1234567.0, 0), "1,234,567");
        assert_eq!(fixed(-1234.5, 1), "\u{2212}1,234.5");
        assert_eq!(fixed(-0.001, 2), "0.00");
        assert_eq!(fixed(999.0, 0), "999");
    }
}
