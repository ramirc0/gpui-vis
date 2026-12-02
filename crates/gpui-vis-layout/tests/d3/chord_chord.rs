//! Ported from d3-chord v3.0.2 `test/chord-test.js`.
//!
//! Upstream tests two undirected layouts. The other expected values are what
//! d3 itself computes. `data/flows.mjs` writes them to `data/chords.csv` for
//! each matrix in `data/matrices.csv`.
//!
//! Skipped: the getters, which the port does not have.

use gpui_vis_layout::chord::{Chord, Chords, Group};

use crate::support::{assert_close, table};

// From http://mkweb.bcgsc.ca/circos/guide/tables/
const MATRIX: [[f64; 4]; 4] = [
    [11975.0, 5871.0, 8916.0, 2868.0],
    [1951.0, 10048.0, 2060.0, 6171.0],
    [8010.0, 16145.0, 8090.0, 8045.0],
    [1013.0, 990.0, 940.0, 6907.0],
];

fn numbers(group: &Group) -> [f64; 4] {
    [
        group.index as f64,
        group.start_angle,
        group.end_angle,
        group.value,
    ]
}

#[track_caller]
fn assert_in_delta(chords: &Chords, groups: &[[f64; 4]], ribbons: &[[[f64; 4]; 2]]) {
    assert_eq!(chords.groups.len(), groups.len());
    for (actual, expected) in chords.groups.iter().zip(groups) {
        for (actual, expected) in numbers(actual).into_iter().zip(expected) {
            assert_close(actual, *expected);
        }
    }
    assert_eq!(chords.ribbons.len(), ribbons.len());
    for (actual, expected) in chords.ribbons.iter().zip(ribbons) {
        let ends = [numbers(&actual.source), numbers(&actual.target)];
        for (actual, expected) in ends.as_flattened().iter().zip(expected.as_flattened()) {
            assert_close(*actual, *expected);
        }
    }
}

#[test]
fn has_the_expected_defaults() {
    let chords = Chord::new().chords(&MATRIX);
    assert_in_delta(
        &chords,
        &[
            [0.0, 0.0000000, 1.8617078, 29630.0],
            [1.0, 1.8617078, 3.1327961, 20230.0],
            [2.0, 3.1327961, 5.6642915, 40290.0],
            [3.0, 5.6642915, 6.2831853, 9850.0],
        ],
        &[
            [
                [0.0, 0.0000000, 0.7524114, 11975.0],
                [0.0, 0.0000000, 0.7524114, 11975.0],
            ],
            [
                [0.0, 0.7524114, 1.1212972, 5871.0],
                [1.0, 1.8617078, 1.9842927, 1951.0],
            ],
            [
                [0.0, 1.1212972, 1.6815060, 8916.0],
                [2.0, 3.1327961, 3.6360793, 8010.0],
            ],
            [
                [0.0, 1.6815060, 1.8617078, 2868.0],
                [3.0, 5.6642915, 5.7279402, 1013.0],
            ],
            [
                [1.0, 1.9842927, 2.6156272, 10048.0],
                [1.0, 1.9842927, 2.6156272, 10048.0],
            ],
            [
                [2.0, 3.6360793, 4.6504996, 16145.0],
                [1.0, 2.6156272, 2.7450608, 2060.0],
            ],
            [
                [1.0, 2.7450608, 3.1327961, 6171.0],
                [3.0, 5.7279402, 5.7901437, 990.0],
            ],
            [
                [2.0, 4.6504996, 5.1588092, 8090.0],
                [2.0, 4.6504996, 5.1588092, 8090.0],
            ],
            [
                [2.0, 5.1588092, 5.6642915, 8045.0],
                [3.0, 5.7901437, 5.8492056, 940.0],
            ],
            [
                [3.0, 5.8492056, 6.2831853, 6907.0],
                [3.0, 5.8492056, 6.2831853, 6907.0],
            ],
        ],
    );
}

#[test]
fn pad_angle_sets_the_pad_angle() {
    let chords = Chord::new()
        .sort_subgroups(|a, b| b.total_cmp(a))
        .pad_angle(0.05)
        .chords(&MATRIX);
    assert_in_delta(
        &chords,
        &[
            [0.0, 0.0000000, 1.80244780, 29630.0],
            [1.0, 1.8524478, 3.08307619, 20230.0],
            [2.0, 3.1330761, 5.58399155, 40290.0],
            [3.0, 5.6339915, 6.23318530, 9850.0],
        ],
        &[
            [
                [0.0, 0.0000000, 0.7284614, 11975.0],
                [0.0, 0.0000000, 0.7284614, 11975.0],
            ],
            [
                [0.0, 1.2708382, 1.6279820, 5871.0],
                [1.0, 2.9643932, 3.0830761, 1951.0],
            ],
            [
                [0.0, 0.7284614, 1.2708382, 8916.0],
                [2.0, 5.0967284, 5.5839915, 8010.0],
            ],
            [
                [0.0, 1.6279820, 1.8024478, 2868.0],
                [3.0, 6.0541571, 6.1157798, 1013.0],
            ],
            [
                [1.0, 1.8524478, 2.4636862, 10048.0],
                [1.0, 1.8524478, 2.4636862, 10048.0],
            ],
            [
                [2.0, 3.1330761, 4.1152064, 16145.0],
                [1.0, 2.8390796, 2.9643932, 2060.0],
            ],
            [
                [1.0, 2.4636862, 2.8390796, 6171.0],
                [3.0, 6.1157798, 6.1760033, 990.0],
            ],
            [
                [2.0, 4.1152064, 4.6073361, 8090.0],
                [2.0, 4.1152064, 4.6073361, 8090.0],
            ],
            [
                [2.0, 4.6073361, 5.0967284, 8045.0],
                [3.0, 6.1760033, 6.2331853, 940.0],
            ],
            [
                [3.0, 5.6339915, 6.0541571, 6907.0],
                [3.0, 5.6339915, 6.0541571, 6907.0],
            ],
        ],
    );
}

pub const MATRICES: [&str; 3] = ["circos", "sparse", "zeros"];

/// Returns a matrix of `data/matrices.csv`.
pub fn matrix(name: &str) -> Vec<Vec<f64>> {
    let number = |text: &String| text.parse().expect("a number");
    table("matrices.csv")
        .iter()
        .filter(|row| row[0] == name)
        .map(|row| row[1..].iter().map(number).collect())
        .collect()
}

/// The layouts of `data/flows.mjs`, by name.
pub fn layouts() -> [(&'static str, Chord); 6] {
    let ascending = f64::total_cmp;
    let descending = |a: &f64, b: &f64| b.total_cmp(a);
    [
        ("plain", Chord::new()),
        (
            "padded",
            Chord::new().pad_angle(0.05).sort_subgroups(descending),
        ),
        (
            "sorted",
            Chord::new()
                .sort_groups(descending)
                .sort_subgroups(ascending)
                .sort_chords(descending),
        ),
        ("directed", Chord::new().directed().pad_angle(0.02)),
        (
            "directed_sorted",
            Chord::new()
                .directed()
                .sort_groups(ascending)
                .sort_subgroups(descending)
                .sort_chords(ascending),
        ),
        (
            "transposed",
            Chord::new()
                .transposed()
                .pad_angle(0.1)
                .sort_groups(ascending),
        ),
    ]
}

#[test]
fn matches_d3_for_every_layout() {
    let rows = table("chords.csv");
    for name in MATRICES {
        for (layout, chord) in layouts() {
            let expected = |kind: &str| -> Vec<Vec<f64>> {
                rows.iter()
                    .filter(|row| row[0] == name && row[1] == layout && row[2] == kind)
                    .map(|row| row[3..].iter().map(|text| text.parse().unwrap()).collect())
                    .collect()
            };
            let chords = chord.chords(&matrix(name));
            let groups: Vec<Vec<f64>> = chords
                .groups
                .iter()
                .map(|group| numbers(group).to_vec())
                .collect();
            assert_eq!(groups, expected("group"), "{name} {layout} groups");
            let ribbons: Vec<Vec<f64>> = chords
                .ribbons
                .iter()
                .map(|ribbon| [numbers(&ribbon.source), numbers(&ribbon.target)].concat())
                .collect();
            assert_eq!(ribbons, expected("chord"), "{name} {layout} chords");
        }
    }
}
