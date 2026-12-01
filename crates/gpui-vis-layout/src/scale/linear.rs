//! The linear scale.

use super::continuous::{Transform, Transformed};

/// Maps a numeric domain to positions with a straight line.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Linear;
///
/// let y = Linear::new([12.0, 87.0], (300.0, 0.0)).including(0.0).nice();
/// assert_eq!(y.domain(), (0.0, 90.0));
/// assert_eq!(y.at(45.0), 150.0);
/// assert_eq!(y.invert(150.0), 45.0);
/// ```
pub type Linear = Transformed<Identity>;

/// The transform of a [`Linear`] scale, which changes nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Identity;

impl Transform for Identity {}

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
}
