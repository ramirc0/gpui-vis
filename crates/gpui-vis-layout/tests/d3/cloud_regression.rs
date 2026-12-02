//! Ported from d3-cloud v2.0.1 `test/regression.js`.
//!
//! d3-cloud collides bitmaps of rendered text and the port collides
//! rectangles. Upstream's tests of opaque images, whose bitmaps are
//! rectangles, carry over. `data/cloud.mjs` also runs d3-cloud on seven sets
//! of opaque images and writes each position to `data/cloud.csv`.
//!
//! The spiral tests are unit tests in `cloud.rs`, because the spirals are
//! private.
//!
//! Skipped: text and image rasters, the canvas, `overflow`, `erase`, `clear`,
//! `bounds`, `blockSize`, explicit coordinates, custom strategies and the
//! `none` strategy, which the port does not have.

use std::collections::BTreeMap;

use gpui_vis_layout::cloud::{Cloud, Spiral};
use kurbo::{Rect, Size};

use crate::support::table;

const SPIRALS: [Spiral; 2] = [Spiral::Archimedean, Spiral::Rectangular];

fn assert_apart(rects: &[Option<Rect>]) {
    let placed: Vec<Rect> = rects.iter().flatten().copied().collect();
    for (index, first) in placed.iter().enumerate() {
        for second in &placed[index + 1..] {
            assert!(
                first.intersect(*second).area() == 0.0,
                "{first:?} overlaps {second:?}"
            );
        }
    }
}

#[test]
fn positions_match_d3() {
    let mut runs: BTreeMap<[String; 5], Vec<Vec<String>>> = BTreeMap::new();
    for row in table("cloud.csv") {
        let run = std::array::from_fn(|column| row[column].clone());
        runs.entry(run).or_default().push(row);
    }
    assert_eq!(runs.len(), 42);
    for ([case, spiral, seed, width, height], rows) in runs {
        let number = |text: &String| text.parse::<f64>().expect("a number");
        let spiral = match spiral.as_str() {
            "archimedean" => Spiral::Archimedean,
            _ => Spiral::Rectangular,
        };
        let size = Size::new(number(&width), number(&height));
        let words = rows.iter().map(|row| (number(&row[5]), number(&row[6])));
        let rects = Cloud::new(size)
            .spiral(spiral)
            .seed(seed.parse().expect("a seed"))
            .rects(words);
        let expected: Vec<Option<Rect>> = rows
            .iter()
            .map(|row| {
                let (x, y) = (row[7].parse::<f64>().ok()?, row[8].parse::<f64>().ok()?);
                let center = (x + size.width / 2.0, y + size.height / 2.0);
                Some(Rect::from_center_size(
                    center,
                    (number(&row[5]), number(&row[6])),
                ))
            })
            .collect();
        assert_eq!(rects, expected, "{case} {spiral:?} seed {seed}");
    }
}

/// "archimedeanStrategy packs multiple opaque images without overlapping" and
/// its rectangular twin, with `overflow` off.
#[test]
fn packs_squares_without_overlap() {
    for spiral in SPIRALS {
        for seed in 0..8 {
            let rects = Cloud::new((64.0, 64.0))
                .spiral(spiral)
                .seed(seed)
                .rects([(10.0, 10.0); 6]);
            assert!(rects.iter().all(Option::is_some), "{spiral:?} seed {seed}");
            assert_apart(&rects);
            for rect in rects.into_iter().flatten() {
                assert_eq!(rect.union(Rect::new(0.0, 0.0, 64.0, 64.0)).area(), 4096.0);
            }
        }
    }
}

/// "built-in spirals give up promptly in full boxes with extreme aspect ratios"
#[test]
fn gives_up_in_a_full_box() {
    for spiral in SPIRALS {
        for size in [(4.0, 1000.0), (1000.0, 4.0)] {
            let rects = Cloud::new(size).spiral(spiral).rects([size, (2.0, 2.0)]);
            assert_eq!(rects[0], Some(Rect::new(0.0, 0.0, size.0, size.1)));
            assert_eq!(rects[1], None);
        }
    }
}

/// "built-in searches try the clamped anchor when it is the only position that fits"
#[test]
fn finds_the_only_position_that_fits() {
    for spiral in SPIRALS {
        for seed in 0..8 {
            let rects = Cloud::new((400.0, 20.0))
                .spiral(spiral)
                .seed(seed)
                .rects([(400.0, 20.0)]);
            assert_eq!(rects, [Some(Rect::new(0.0, 0.0, 400.0, 20.0))]);
        }
    }
}

/// "opaque images pack beside each other in wide layouts", with `overflow`
/// off. A new word lands within 3 px of the cloud's bounding box.
#[test]
fn words_stay_attached_to_the_cloud() {
    for spiral in SPIRALS {
        for size in [(1600.0, 900.0), (3200.0, 400.0)] {
            let rects = Cloud::new(size)
                .spiral(spiral)
                .seed(3)
                .rects([(10.0, 10.0); 30]);
            let mut bounds: Option<Rect> = None;
            for rect in rects {
                let rect = rect.expect("every square fits");
                if let Some(bounds) = bounds {
                    let gap_x = (rect.x0 - bounds.x1).max(bounds.x0 - rect.x1);
                    let gap_y = (rect.y0 - bounds.y1).max(bounds.y0 - rect.y1);
                    assert!(gap_x <= 3.0 && gap_y <= 3.0, "{spiral:?} {size:?}");
                }
                bounds = Some(bounds.map_or(rect, |bounds| bounds.union(rect)));
            }
        }
    }
}

/// "the rectangular spiral fills tall and wide boxes equally densely"
#[test]
fn the_rectangular_spiral_fills_tall_and_wide_boxes() {
    for size in [(400.0, 40.0), (40.0, 400.0)] {
        let rects = Cloud::new(size)
            .spiral(Spiral::Rectangular)
            .seed(3)
            .rects([(4.0, 4.0); 1000]);
        let count = rects.iter().flatten().count();
        assert!(count > 500, "placed {count} in {size:?}");
        assert_apart(&rects);
    }
}
