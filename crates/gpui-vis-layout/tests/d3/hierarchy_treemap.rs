//! Ported from d3-hierarchy v3.1.3 `test/treemap/`: `binary-test.js`,
//! `dice-test.js`, `flare-test.js`, `index-test.js`, `slice-test.js`,
//! `sliceDice-test.js` and `squarify-test.js`.
//!
//! Skipped: `resquarify-test.js`, because there is no resquarify tiling.
//! Accessor, coercion and defensive-copy tests. "observes the specified
//! values", which differs from the size test only in its accessor.
//!
//! d3 calls a tile function on a bare parent. Here a treemap without padding
//! lays out a hierarchy whose root is that parent. Rows read
//! `[x0, x1, y0, y1]`, as d3's do.

use std::collections::HashMap;

use gpui_vis_layout::hierarchy::{Hierarchy, Tile, Treemap};
use gpui_vis_layout::kurbo::Rect;

use crate::support::{Datum, hundredths, table};

const SQUARE: Tile = Tile::Squarify { ratio: 1.0 };

fn row(rect: &Rect) -> [f64; 4] {
    [rect.x0, rect.x1, rect.y0, rect.y1].map(hundredths)
}

/// Lays `values` out as the children of one parent and returns their rows.
fn tiled<const N: usize>(tile: Tile, values: [f64; N], size: (f64, f64)) -> Vec<[f64; 4]> {
    let data = Datum::leaves(values);
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children).sum(|datum| datum.value);
    let rects = Treemap::new(size).tile(tile).rects(&hierarchy);
    rects[1..].iter().map(row).collect()
}

/// Lays `values` out under a parent at `depth`, which is the only child at each depth above it.
fn tiled_at_depth<const N: usize>(
    depth: usize,
    values: [f64; N],
    size: (f64, f64),
) -> Vec<[f64; 4]> {
    let mut data = Datum::leaves(values);
    for _ in 0..depth {
        data = Datum::branch([data]);
    }
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children).sum(|datum| datum.value);
    let rects = Treemap::new(size).tile(Tile::SliceDice).rects(&hierarchy);
    rects[1 + depth..].iter().map(row).collect()
}

const SIMPLE: [f64; 7] = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0];

/// Lays out `simple2.json`, sorted by descending value, and returns a row for every node.
fn simple(treemap: Treemap) -> Vec<[f64; 4]> {
    let data = Datum::leaves(SIMPLE);
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children)
        .sum(|datum| datum.value)
        .sort(|a, b| b.value().total_cmp(&a.value()));
    treemap.rects(&hierarchy).iter().map(row).collect()
}

// binary-test.js

#[test]
fn binary_generates_a_binary_layout() {
    assert_eq!(
        tiled(Tile::Binary, SIMPLE, (6.0, 4.0)),
        [
            [0.00, 3.00, 0.00, 2.00],
            [0.00, 3.00, 2.00, 4.00],
            [3.00, 4.71, 0.00, 2.33],
            [4.71, 6.00, 0.00, 2.33],
            [3.00, 4.20, 2.33, 4.00],
            [4.20, 5.40, 2.33, 4.00],
            [5.40, 6.00, 2.33, 4.00],
        ]
    );
}

#[test]
fn binary_does_not_break_on_zero_sized_inputs() {
    let data = Datum::leaves([0.0, 0.0, 1.0]);
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children).sum(|datum| datum.value);
    let rects = Treemap::new((1.0, 1.0))
        .tile(Tile::Binary)
        .rects(&hierarchy);
    let leaves: Vec<[f64; 4]> = hierarchy
        .root()
        .leaves()
        .map(|leaf| rects[leaf.index()])
        .map(|rect| [rect.x0, rect.x1, rect.y0, rect.y1])
        .collect();
    assert_eq!(
        leaves,
        [
            [0.0, 1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 1.0]
        ]
    );
}

// dice-test.js

const DICED: [[f64; 4]; 7] = [
    [0.00, 1.00, 0.00, 6.00],
    [1.00, 2.00, 0.00, 6.00],
    [2.00, 2.67, 0.00, 6.00],
    [2.67, 3.17, 0.00, 6.00],
    [3.17, 3.50, 0.00, 6.00],
    [3.50, 3.83, 0.00, 6.00],
    [3.83, 4.00, 0.00, 6.00],
];

const SLICED: [[f64; 4]; 7] = [
    [0.00, 6.00, 0.00, 1.00],
    [0.00, 6.00, 1.00, 2.00],
    [0.00, 6.00, 2.00, 2.67],
    [0.00, 6.00, 2.67, 3.17],
    [0.00, 6.00, 3.17, 3.50],
    [0.00, 6.00, 3.50, 3.83],
    [0.00, 6.00, 3.83, 4.00],
];

#[test]
fn dice_generates_a_diced_layout() {
    assert_eq!(tiled(Tile::Dice, SIMPLE, (4.0, 6.0)), DICED);
}

#[test]
fn dice_handles_a_degenerate_empty_parent() {
    assert_eq!(
        tiled(Tile::Dice, [0.0, 0.0], (0.0, 4.0)),
        [[0.00, 0.00, 0.00, 4.00], [0.00, 0.00, 0.00, 4.00]]
    );
}

// slice-test.js

#[test]
fn slice_generates_a_sliced_layout() {
    assert_eq!(tiled(Tile::Slice, SIMPLE, (6.0, 4.0)), SLICED);
}

#[test]
fn slice_handles_a_degenerate_empty_parent() {
    assert_eq!(
        tiled(Tile::Slice, [0.0, 0.0], (4.0, 0.0)),
        [[0.00, 4.00, 0.00, 0.00], [0.00, 4.00, 0.00, 0.00]]
    );
}

// sliceDice-test.js

#[test]
fn slice_dice_uses_slice_for_odd_depth() {
    assert_eq!(tiled_at_depth(1, SIMPLE, (6.0, 4.0)), SLICED);
}

#[test]
fn slice_dice_uses_dice_for_even_depth() {
    assert_eq!(tiled_at_depth(2, SIMPLE, (4.0, 6.0)), DICED);
}

// squarify-test.js

const SQUARIFIED: [[f64; 4]; 7] = [
    [0.00, 3.00, 0.00, 2.00],
    [0.00, 3.00, 2.00, 4.00],
    [3.00, 4.71, 0.00, 2.33],
    [4.71, 6.00, 0.00, 2.33],
    [3.00, 5.40, 2.33, 3.17],
    [3.00, 5.40, 3.17, 4.00],
    [5.40, 6.00, 2.33, 4.00],
];

#[test]
fn squarify_generates_a_squarified_layout() {
    assert_eq!(tiled(Tile::GOLDEN, SIMPLE, (6.0, 4.0)), SQUARIFIED);
}

#[test]
fn squarify_does_not_produce_a_stable_update() {
    assert_eq!(
        tiled(Tile::GOLDEN, [10.0, 10.0], (20.0, 10.0)),
        [[0.0, 10.0, 0.0, 10.0], [10.0, 20.0, 0.0, 10.0]]
    );
    assert_eq!(
        tiled(Tile::GOLDEN, [10.0, 10.0], (10.0, 20.0)),
        [[0.0, 10.0, 0.0, 10.0], [0.0, 10.0, 10.0, 20.0]]
    );
}

#[test]
fn squarify_observes_the_specified_ratio() {
    assert_eq!(
        tiled(SQUARE, SIMPLE, (6.0, 4.0)),
        [
            [0.00, 3.00, 0.00, 2.00],
            [0.00, 3.00, 2.00, 4.00],
            [3.00, 4.71, 0.00, 2.33],
            [4.71, 6.00, 0.00, 2.33],
            [3.00, 4.20, 2.33, 4.00],
            [4.20, 5.40, 2.33, 4.00],
            [5.40, 6.00, 2.33, 4.00],
        ]
    );
}

#[test]
fn squarify_handles_a_degenerate_tall_empty_parent() {
    assert_eq!(
        tiled(Tile::GOLDEN, [0.0, 0.0], (0.0, 4.0)),
        [[0.00, 0.00, 0.00, 4.00], [0.00, 0.00, 0.00, 4.00]]
    );
}

#[test]
fn squarify_handles_a_degenerate_wide_empty_parent() {
    assert_eq!(
        tiled(Tile::GOLDEN, [0.0, 0.0], (4.0, 0.0)),
        [[0.00, 4.00, 0.00, 0.00], [0.00, 4.00, 0.00, 0.00]]
    );
}

#[test]
fn squarify_handles_a_leading_zero_value() {
    assert_eq!(
        tiled(
            Tile::GOLDEN,
            [0.0, 6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0],
            (6.0, 4.0)
        ),
        [
            [0.00, 3.00, 0.00, 0.00],
            [0.00, 3.00, 0.00, 2.00],
            [0.00, 3.00, 2.00, 4.00],
            [3.00, 4.71, 0.00, 2.33],
            [4.71, 6.00, 0.00, 2.33],
            [3.00, 5.40, 2.33, 3.17],
            [3.00, 5.40, 3.17, 4.00],
            [5.40, 6.00, 2.33, 4.00],
        ]
    );
}

// index-test.js

#[test]
fn round_observes_the_specified_rounding() {
    assert_eq!(
        simple(Treemap::new((600.0, 400.0)).rounded()),
        [
            [0.0, 600.0, 0.0, 400.0],
            [0.0, 300.0, 0.0, 200.0],
            [0.0, 300.0, 200.0, 400.0],
            [300.0, 471.0, 0.0, 233.0],
            [471.0, 600.0, 0.0, 233.0],
            [300.0, 540.0, 233.0, 317.0],
            [300.0, 540.0, 317.0, 400.0],
            [540.0, 600.0, 233.0, 400.0],
        ]
    );
}

#[test]
fn padding_inner_observes_the_specified_padding() {
    assert_eq!(
        simple(Treemap::new((6.0, 4.0)).padding_inner(0.5)),
        [
            [0.00, 6.00, 0.00, 4.00],
            [0.00, 2.75, 0.00, 1.75],
            [0.00, 2.75, 2.25, 4.00],
            [3.25, 4.61, 0.00, 2.13],
            [5.11, 6.00, 0.00, 2.13],
            [3.25, 5.35, 2.63, 3.06],
            [3.25, 5.35, 3.56, 4.00],
            [5.85, 6.00, 2.63, 4.00],
        ]
    );
}

#[test]
fn padding_outer_observes_the_specified_padding() {
    assert_eq!(
        simple(Treemap::new((6.0, 4.0)).padding_outer(0.5)),
        [
            [0.00, 6.00, 0.00, 4.00],
            [0.50, 3.00, 0.50, 2.00],
            [0.50, 3.00, 2.00, 3.50],
            [3.00, 4.43, 0.50, 2.25],
            [4.43, 5.50, 0.50, 2.25],
            [3.00, 5.00, 2.25, 2.88],
            [3.00, 5.00, 2.88, 3.50],
            [5.00, 5.50, 2.25, 3.50],
        ]
    );
}

#[test]
fn size_observes_the_specified_size() {
    let mut expected = vec![[0.00, 6.00, 0.00, 4.00]];
    expected.extend(SQUARIFIED);
    assert_eq!(simple(Treemap::new((6.0, 4.0))), expected);
}

#[test]
fn tile_observes_the_specified_tile() {
    let mut expected = vec![[0.00, 6.00, 0.00, 4.00]];
    expected.extend(SLICED);
    assert_eq!(simple(Treemap::new((6.0, 4.0)).tile(Tile::Slice)), expected);
}

#[test]
fn observes_the_specified_sibling_order() {
    let data = Datum::leaves(SIMPLE);
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children)
        .sum(|datum| datum.value)
        .sort(|a, b| a.value().total_cmp(&b.value()));
    assert_eq!(Treemap::new((1.0, 1.0)).rects(&hierarchy).len(), 8);
    let values: Vec<f64> = hierarchy.nodes().map(|node| node.value()).collect();
    assert_eq!(values, [24.0, 1.0, 2.0, 2.0, 3.0, 4.0, 6.0, 6.0]);
}

// flare-test.js

/// Compares the treemap of flare with a file of d3 3.x's `x, y, dx, dy`, node by node.
#[track_caller]
fn assert_flare(tile: Tile, file: &str) {
    let data = Datum::case("flare");
    let hierarchy = data.hierarchy();
    let rects = Treemap::new((960.0, 500.0)).tile(tile).rects(&hierarchy);
    let expected = table(file);
    assert_eq!(expected.len(), rects.len());
    let expected: HashMap<&str, Vec<f64>> = expected
        .iter()
        .map(|row| {
            let numbers = row[1..].iter().map(|text| text.parse().expect("a number"));
            (&*row[0], numbers.collect())
        })
        .collect();
    for node in hierarchy.nodes() {
        let id = &*node.data().name;
        let &[depth, value, x, y, dx, dy] = &expected[id][..] else {
            panic!("six numbers for {id}");
        };
        assert_eq!((node.depth() as f64, node.value()), (depth, value), "{id}");
        assert_eq!(
            row(&rects[node.index()]),
            [x, x + dx, y, y + dy].map(hundredths),
            "{id}"
        );
    }
}

#[test]
fn flare_with_a_squarified_ratio_of_phi() {
    assert_flare(Tile::GOLDEN, "flare-phi.csv");
}

#[test]
fn flare_with_a_squarified_ratio_of_one() {
    assert_flare(SQUARE, "flare-one.csv");
}
