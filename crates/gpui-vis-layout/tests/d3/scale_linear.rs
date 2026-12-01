//! Ported from d3-scale v4.0.3 `test/linear-test.js`.
//!
//! Skipped: descending and piecewise domains, non-numeric ranges, `unknown`,
//! custom interpolators and tick format specifiers. `Linear` builds its domain
//! from the extent of its values, so a domain is always ascending.

use gpui_vis_layout::scale::Linear;

const UNIT: (f64, f64) = (0.0, 1.0);

fn label_of(scale: Linear, count: usize, value: f64) -> String {
    let tick = scale
        .ticks(count)
        .into_iter()
        .find(|tick| tick.value == value);
    tick.expect("a tick at the value").label
}

#[test]
fn maps_a_domain_value_x_to_a_range_value_y() {
    assert_eq!(Linear::new([0.0, 1.0], (1.0, 2.0)).at(0.5), 1.5);
}

#[test]
fn maps_an_empty_domain_to_the_middle_of_the_range() {
    assert_eq!(Linear::new([0.0, 0.0], (1.0, 2.0)).at(0.0), 1.5);
    assert_eq!(Linear::new([0.0, 0.0], (2.0, 1.0)).at(1.0), 1.5);
}

#[test]
fn invert_maps_a_range_value_y_to_a_domain_value_x() {
    assert_eq!(Linear::new([0.0, 1.0], (1.0, 2.0)).invert(1.5), 0.5);
}

#[test]
fn invert_maps_an_empty_range_to_the_middle_of_the_domain() {
    assert_eq!(Linear::new([1.0, 2.0], (0.0, 0.0)).invert(0.0), 1.5);
    assert_eq!(Linear::new([2.0, 1.0], (0.0, 0.0)).invert(1.0), 1.5);
}

#[test]
fn clamp_is_false_by_default() {
    let scale = Linear::new([0.0, 1.0], (10.0, 20.0));
    assert_eq!(scale.at(2.0), 30.0);
    assert_eq!(scale.at(-1.0), 0.0);
    assert_eq!(scale.invert(30.0), 2.0);
    assert_eq!(scale.invert(0.0), -1.0);
}

#[test]
fn clamped_restricts_output_values_to_the_range() {
    let scale = Linear::new([0.0, 1.0], (10.0, 20.0)).clamped();
    assert_eq!(scale.at(2.0), 20.0);
    assert_eq!(scale.at(-1.0), 10.0);
}

#[test]
fn clamped_restricts_input_values_to_the_domain() {
    let scale = Linear::new([0.0, 1.0], (10.0, 20.0)).clamped();
    assert_eq!(scale.invert(30.0), 1.0);
    assert_eq!(scale.invert(0.0), 0.0);
}

#[test]
fn nice_is_an_alias_for_nice_for_10() {
    assert_eq!(Linear::new([0.0, 0.96], UNIT).nice().domain(), (0.0, 1.0));
    assert_eq!(Linear::new([0.0, 96.0], UNIT).nice().domain(), (0.0, 100.0));
}

#[test]
fn nice_for_extends_the_domain_to_match_the_desired_ticks() {
    assert_eq!(
        Linear::new([0.0, 0.96], UNIT).nice_for(10).domain(),
        (0.0, 1.0)
    );
    assert_eq!(
        Linear::new([0.0, 96.0], UNIT).nice_for(10).domain(),
        (0.0, 100.0)
    );
    assert_eq!(
        Linear::new([-0.96, 0.0], UNIT).nice_for(10).domain(),
        (-1.0, 0.0)
    );
    assert_eq!(
        Linear::new([-96.0, 0.0], UNIT).nice_for(10).domain(),
        (-100.0, 0.0)
    );
    assert_eq!(
        Linear::new([-0.1, 51.1], UNIT).nice_for(8).domain(),
        (-10.0, 60.0)
    );
}

#[test]
fn nice_for_nices_the_domain_extending_it_to_round_numbers() {
    assert_eq!(
        Linear::new([1.1, 10.9], UNIT).nice_for(10).domain(),
        (1.0, 11.0)
    );
    assert_eq!(
        Linear::new([0.7, 11.001], UNIT).nice_for(10).domain(),
        (0.0, 12.0)
    );
    assert_eq!(
        Linear::new([6.7, 123.1], UNIT).nice_for(10).domain(),
        (0.0, 130.0)
    );
    assert_eq!(
        Linear::new([0.0, 0.49], UNIT).nice_for(10).domain(),
        (0.0, 0.5)
    );
    assert_eq!(
        Linear::new([0.0, 14.1], UNIT).nice_for(5).domain(),
        (0.0, 20.0)
    );
    assert_eq!(
        Linear::new([0.0, 15.0], UNIT).nice_for(5).domain(),
        (0.0, 20.0)
    );
}

#[test]
fn nice_for_has_no_effect_on_degenerate_domains() {
    assert_eq!(
        Linear::new([0.0, 0.0], UNIT).nice_for(10).domain(),
        (0.0, 0.0)
    );
    assert_eq!(
        Linear::new([0.5, 0.5], UNIT).nice_for(10).domain(),
        (0.5, 0.5)
    );
}

#[test]
fn nice_for_accepts_a_tick_count_to_control_nicing_step() {
    assert_eq!(
        Linear::new([12.0, 87.0], UNIT).nice_for(5).domain(),
        (0.0, 100.0)
    );
    assert_eq!(
        Linear::new([12.0, 87.0], UNIT).nice_for(10).domain(),
        (10.0, 90.0)
    );
    assert_eq!(
        Linear::new([12.0, 87.0], UNIT).nice_for(100).domain(),
        (12.0, 87.0)
    );
}

#[test]
fn ticks_returns_the_expected_ticks_for_an_ascending_domain() {
    let values = |scale: Linear, count| -> Vec<f64> {
        scale
            .ticks(count)
            .into_iter()
            .map(|tick| tick.value)
            .collect()
    };
    let s = Linear::new([0.0, 1.0], UNIT);
    let tenths = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
    let fifths = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
    assert_eq!(values(s, 10), tenths);
    assert_eq!(values(s, 9), tenths);
    assert_eq!(values(s, 8), tenths);
    assert_eq!(values(s, 7), fifths);
    assert_eq!(values(s, 6), fifths);
    assert_eq!(values(s, 5), fifths);
    assert_eq!(values(s, 4), fifths);
    assert_eq!(values(s, 3), [0.0, 0.5, 1.0]);
    assert_eq!(values(s, 2), [0.0, 0.5, 1.0]);
    assert_eq!(values(s, 1), [0.0, 1.0]);
    let s = Linear::new([-100.0, 100.0], UNIT);
    let twenties = [
        -100.0, -80.0, -60.0, -40.0, -20.0, 0.0, 20.0, 40.0, 60.0, 80.0, 100.0,
    ];
    let fifties = [-100.0, -50.0, 0.0, 50.0, 100.0];
    assert_eq!(values(s, 10), twenties);
    assert_eq!(values(s, 9), twenties);
    assert_eq!(values(s, 8), twenties);
    assert_eq!(values(s, 7), twenties);
    assert_eq!(values(s, 6), fifties);
    assert_eq!(values(s, 5), fifties);
    assert_eq!(values(s, 4), fifties);
    assert_eq!(values(s, 3), fifties);
    assert_eq!(values(s, 2), [-100.0, 0.0, 100.0]);
    assert_eq!(values(s, 1), [0.0]);
}

#[test]
fn ticks_spans_the_niced_domain() {
    let check = |domain: [f64; 2], count: usize| {
        let s = Linear::new(domain, UNIT).nice_for(count);
        let ticks = s.ticks(count);
        let ends = (ticks[0].value, ticks[ticks.len() - 1].value);
        assert_eq!(ends, s.domain(), "{domain:?} for {count} ticks");
    };
    check([1.0, 9.0], 2);
    check([1.0, 9.0], 3);
    check([1.0, 9.0], 4);
    check([8.0, 9.0], 2);
    check([8.0, 9.0], 3);
    check([8.0, 9.0], 4);
    for start in 1..=11 {
        check([f64::from(start), 21.0], 2);
    }
}

#[test]
fn ticks_returns_the_empty_array_if_count_is_not_positive() {
    assert!(Linear::new([0.0, 1.0], UNIT).ticks(0).is_empty());
}

#[test]
fn tick_labels_suit_the_ticks() {
    assert_eq!(label_of(Linear::new([0.0, 1.0], UNIT), 10, 0.2), "0.2");
    assert_eq!(label_of(Linear::new([0.0, 1.0], UNIT), 20, 0.2), "0.20");
    assert_eq!(
        label_of(Linear::new([-100.0, 100.0], UNIT), 10, -20.0),
        "\u{2212}20"
    );
}
