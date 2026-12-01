//! Ported from d3-scale v4.0.3 `test/radial-test.js`.
//!
//! Skipped: piecewise domains and ranges, and `unknown`. NaN has no position here.

use gpui_vis_layout::scale::Radial;

#[test]
fn a_range_from_a_hundred_to_two_hundred_maps_as_expected() {
    let s = Radial::new([0.0, 1.0], (100.0, 200.0));
    assert_eq!(s.domain(), (0.0, 1.0));
    assert_eq!(s.range(), (100.0, 200.0));
    assert_eq!(s.at(0.5), 158.11388300841898);
}

#[test]
fn new_sets_the_domain_and_the_range() {
    let s = Radial::new([1.0, 2.0], (10.0, 20.0));
    assert_eq!(s.domain(), (1.0, 2.0));
    assert_eq!(s.range(), (10.0, 20.0));
    assert_eq!(s.at(1.5), 15.811388300841896);
}

#[test]
fn maps_a_domain_value_x_to_a_range_value_y() {
    assert_eq!(
        Radial::new([0.0, 1.0], (1.0, 2.0)).at(0.5),
        1.5811388300841898
    );
}

#[test]
fn clamped_restricts_output_values_to_the_range() {
    let s = Radial::new([-10.0, 0.0], (2.0, 3.0)).clamped();
    assert_eq!(s.at(-5.0), 2.5495097567963922);
    assert_eq!(s.at(50.0), 3.0);
}

#[test]
fn maps_an_empty_domain_to_the_middle_of_the_range() {
    assert_eq!(
        Radial::new([0.0, 0.0], (1.0, 2.0)).at(0.0),
        1.5811388300841898
    );
    assert_eq!(
        Radial::new([0.0, 0.0], (2.0, 1.0)).at(1.0),
        1.5811388300841898
    );
}

#[test]
fn can_map_a_domain_with_two_values_to_the_corresponding_range() {
    let s = Radial::new([1.0, 2.0], (0.0, 1.0));
    assert_eq!(s.domain(), (1.0, 2.0));
    assert_eq!(s.at(0.5), -0.7071067811865476);
    assert_eq!(s.at(1.0), 0.0);
    assert_eq!(s.at(1.5), 0.7071067811865476);
    assert_eq!(s.at(2.0), 1.0);
    assert_eq!(s.at(2.5), 1.224744871391589);
    assert_eq!(s.invert(-0.5), 0.75);
    assert_eq!(s.invert(0.0), 1.0);
    assert_eq!(s.invert(0.5), 1.25);
    assert_eq!(s.invert(1.0), 2.0);
    assert_eq!(s.invert(1.5), 3.25);
}

#[test]
fn nan_has_no_position() {
    assert!(Radial::new([0.0, 1.0], (0.0, 1.0)).at(f64::NAN).is_nan());
}

#[test]
fn can_handle_a_negative_range() {
    assert_eq!(
        Radial::new([0.0, 1.0], (-1.0, -2.0)).at(0.5),
        -1.5811388300841898
    );
}

#[test]
fn can_clamp_negative_values() {
    assert_eq!(
        Radial::new([0.0, 1.0], (-1.0, -2.0)).clamped().at(-0.5),
        -1.0
    );
    assert_eq!(Radial::new([0.0, 1.0], (0.0, 1.0)).clamped().at(-0.5), 0.0);
    assert_eq!(
        Radial::new([-0.25, 0.0], (1.0, 2.0)).clamped().at(-0.5),
        1.0
    );
}

#[test]
fn rounded_positions_are_whole() {
    assert_eq!(
        Radial::new([0.0, 1.0], (100.0, 200.0)).rounded().at(0.5),
        158.0
    );
}
