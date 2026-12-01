//! Ported from d3-scale v4.0.3 `test/symlog-test.js`.
//!
//! Skipped: descending and piecewise domains, non-numeric ranges, type
//! coercion and `copy`.

use gpui_vis_layout::scale::Symlog;

use crate::support::assert_close;

const UNIT: (f64, f64) = (0.0, 1.0);

#[test]
fn maps_a_domain_value_x_to_a_range_value_y() {
    let s = Symlog::new([-100.0, 100.0], UNIT);
    assert_eq!(s.at(-100.0), 0.0);
    assert_eq!(s.at(100.0), 1.0);
    assert_eq!(s.at(0.0), 0.5);
}

#[test]
fn invert_maps_a_range_value_y_to_a_domain_value_x() {
    assert_close(Symlog::new([-100.0, 100.0], UNIT).invert(1.0), 100.0);
    assert_eq!(Symlog::new([0.0, 1.0], (-3.0, 3.0)).invert(3.0), 1.0);
}

#[test]
fn constant_does_not_change_the_domain_or_range() {
    let s = Symlog::new([0.0, 1.0], UNIT).constant(2.0);
    assert_eq!(s.domain(), (0.0, 1.0));
    assert_eq!(s.range(), (0.0, 1.0));
}

#[test]
fn constant_sets_where_the_scale_turns_from_linear_to_logarithmic() {
    let narrow = Symlog::new([0.0, 100.0], UNIT).constant(1.0);
    let wide = Symlog::new([0.0, 100.0], UNIT).constant(50.0);
    assert!(narrow.at(10.0) > wide.at(10.0));
    assert_close(wide.invert(wide.at(10.0)), 10.0);
}

#[test]
fn clamp_is_false_by_default() {
    let s = Symlog::new([0.0, 1.0], (10.0, 20.0));
    assert_eq!(s.at(3.0), 30.0);
    assert_eq!(s.at(-1.0), 0.0);
    assert_eq!(s.invert(30.0), 3.0);
    assert_eq!(s.invert(0.0), -1.0);
}

#[test]
fn clamped_restricts_output_values_to_the_range() {
    let s = Symlog::new([0.0, 1.0], (10.0, 20.0)).clamped();
    assert_eq!(s.at(2.0), 20.0);
    assert_eq!(s.at(-1.0), 10.0);
}

#[test]
fn clamped_restricts_input_values_to_the_domain() {
    let s = Symlog::new([0.0, 1.0], (10.0, 20.0)).clamped();
    assert_eq!(s.invert(30.0), 1.0);
    assert_eq!(s.invert(0.0), 0.0);
}

#[test]
fn nice_widens_the_domain_as_a_linear_scale_does() {
    assert_eq!(
        Symlog::new([1.0, 1.9], UNIT).nice_for(5).domain(),
        (1.0, 2.0)
    );
}

#[test]
fn clamped_invert_cannot_return_a_value_outside_the_domain() {
    let x = Symlog::new([1.0, 20.0], UNIT).clamped();
    assert_eq!(x.invert(0.0), 1.0);
    assert_eq!(x.invert(1.0), 20.0);
}
