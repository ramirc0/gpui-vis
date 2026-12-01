//! The symmetric log scale, after d3-scale's `symlog.js`.

use super::continuous::{Transform, Transformed};

/// Maps a numeric domain to positions with a logarithm that passes through zero.
///
/// The scale is close to linear within the constant of zero, and logarithmic
/// beyond it. It suits data that spans orders of magnitude on both sides of
/// zero. Ticks and [`nice`](Symlog::nice) follow the domain, as on a linear scale.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Symlog;
///
/// let x = Symlog::new([-1000.0, 1000.0], (0.0, 200.0));
/// assert_eq!(x.at(0.0), 100.0);
/// assert!(x.at(10.0) > 130.0);
/// ```
pub type Symlog = Transformed<SymmetricLog>;

/// The transform of a [`Symlog`] scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymmetricLog {
    constant: f64,
}

impl Default for SymmetricLog {
    fn default() -> Self {
        Self { constant: 1.0 }
    }
}

impl Transform for SymmetricLog {
    fn transformed(&self, value: f64, _domain: (f64, f64)) -> f64 {
        value.signum() * (value / self.constant).abs().ln_1p()
    }

    fn untransformed(&self, transformed: f64, _domain: (f64, f64)) -> f64 {
        transformed.signum() * transformed.abs().exp_m1() * self.constant
    }
}

impl Symlog {
    /// Sets the constant: the magnitude around which the scale turns from linear to logarithmic.
    ///
    /// The default is one.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Symlog;
    ///
    /// let tight = Symlog::new([0.0, 100.0], (0.0, 1.0));
    /// let loose = tight.constant(50.0);
    /// assert!(loose.at(10.0) < tight.at(10.0));
    /// ```
    pub fn constant(mut self, constant: f64) -> Self {
        self.transform.constant = constant;
        self
    }
}
