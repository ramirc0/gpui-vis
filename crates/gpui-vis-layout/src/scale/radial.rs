//! The radial scale, after d3-scale's `radial.js`.

use super::continuous::{Transform, Transformed};

/// Maps a numeric domain to radii, so that the area between two radii follows the data.
///
/// A bar in a radial chart is a ring segment. With a linear scale, outer bars
/// cover more area than inner bars of the same value. This scale is linear in
/// the square of the radius, which corrects that.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Radial;
///
/// let radius = Radial::new([0.0, 100.0], (0.0, 10.0));
/// assert_eq!(radius.at(25.0), 5.0);
/// assert_eq!(radius.invert(5.0), 25.0);
/// ```
pub type Radial = Transformed<Squared>;

/// The transform of a [`Radial`] scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Squared;

impl Transform for Squared {
    fn interpolant(&self, position: f64) -> f64 {
        position.signum() * position * position
    }

    fn position(&self, interpolant: f64) -> f64 {
        interpolant.signum() * interpolant.abs().sqrt()
    }
}
