//! The power scale, after d3-scale's `pow.js`.

use super::continuous::{Transform, Transformed};

/// Maps a numeric domain to positions along a power curve.
///
/// The exponent is one until [`Pow::exponent`] sets it, which makes the scale
/// linear. Negative values mirror positive ones. Ticks and
/// [`nice`](Pow::nice) follow the domain, as on a linear scale.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Pow;
///
/// let x = Pow::new([0.0, 10.0], (0.0, 100.0)).exponent(2.0);
/// assert_eq!(x.at(5.0), 25.0);
/// assert_eq!(x.invert(25.0), 5.0);
/// ```
pub type Pow = Transformed<Power>;

/// The transform of a [`Pow`] scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Power {
    exponent: f64,
}

impl Default for Power {
    fn default() -> Self {
        Self { exponent: 1.0 }
    }
}

/// Raises the magnitude of `value` to `exponent` and keeps its sign.
fn signed_power(value: f64, exponent: f64) -> f64 {
    let magnitude = if exponent == 1.0 {
        value.abs()
    } else if exponent == 0.5 {
        value.abs().sqrt()
    } else if exponent == 2.0 {
        value * value
    } else {
        value.abs().powf(exponent)
    };
    if value < 0.0 { -magnitude } else { magnitude }
}

impl Transform for Power {
    fn transformed(&self, value: f64, _domain: (f64, f64)) -> f64 {
        signed_power(value, self.exponent)
    }

    fn untransformed(&self, transformed: f64, _domain: (f64, f64)) -> f64 {
        signed_power(transformed, 1.0 / self.exponent)
    }
}

impl Pow {
    /// Creates a square-root scale: a power scale with an exponent of one half.
    ///
    /// It sizes a circle's radius so that the circle's area follows the data.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Pow;
    ///
    /// let radius = Pow::sqrt([0.0, 100.0], (0.0, 20.0));
    /// assert_eq!(radius.at(25.0), 10.0);
    /// ```
    pub fn sqrt(values: impl IntoIterator<Item = f64>, range: (f64, f64)) -> Self {
        Self::new(values, range).exponent(0.5)
    }

    /// Sets the exponent.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Pow;
    ///
    /// let x = Pow::new([0.0, 2.0], (0.0, 8.0)).exponent(3.0);
    /// assert_eq!(x.at(1.0), 1.0);
    /// ```
    pub fn exponent(mut self, exponent: f64) -> Self {
        self.transform.exponent = exponent;
        self
    }
}
