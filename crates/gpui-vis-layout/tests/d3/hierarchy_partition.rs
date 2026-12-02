//! d3-hierarchy v3.1.3 has no test for `partition.js`.
//!
//! The expected rectangles are what d3 itself computes. `data/fixtures.mjs`
//! writes them to `data/layouts.csv`. Rows read `[x0, y0, x1, y1]`.

use gpui_vis_layout::hierarchy::Partition;
use gpui_vis_layout::kurbo::Rect;

use crate::support::{CASES, Datum, expected};

#[track_caller]
fn assert_rects(partition: Partition, layout: &str) {
    for case in CASES {
        let data = Datum::case(case);
        let rects = partition.rects(&data.hierarchy());
        let rects: Vec<[f64; 4]> = rects
            .iter()
            .map(|rect: &Rect| [rect.x0, rect.y0, rect.x1, rect.y1])
            .collect();
        assert_eq!(rects, expected(case, layout), "{case}");
    }
}

#[test]
fn fills_a_size_with_one_band_per_depth() {
    assert_rects(Partition::new((960.0, 500.0)), "partition");
}

#[test]
fn pads_and_rounds() {
    assert_rects(
        Partition::new((960.0, 500.0)).padding(2.0).rounded(),
        "partition_padded",
    );
}
