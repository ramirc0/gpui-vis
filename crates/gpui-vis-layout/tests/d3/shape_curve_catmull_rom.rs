//! Ported from d3-shape v3.2.1 `test/curve/catmullRom-test.js`, `catmullRomOpen-test.js` and `catmullRomClosed-test.js`.
//!
//! Skipped: the default and coercion tests. `alpha` has no default here.

use gpui_vis_layout::shape::{Curve, area, line};

use crate::support::assert_path;

#[test]
fn line_catmull_rom_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::CatmullRom { alpha: 0.5 })
            .elements()
            .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::CatmullRom { alpha: 0.5 }),
        "M0,1Z",
    );
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0)], Curve::CatmullRom { alpha: 0.5 }),
        "M0,1L1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRom { alpha: 0.5 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,2,1,2,1",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRom { alpha: 0.5 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3,3,3,3",
    );
}

#[test]
fn line_catmull_rom_alpha_1_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::CatmullRom { alpha: 1.0 })
            .elements()
            .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::CatmullRom { alpha: 1.0 }),
        "M0,1Z",
    );
    assert_path(
        &line([(0.0, 1.0), (1.0, 3.0)], Curve::CatmullRom { alpha: 1.0 }),
        "M0,1L1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRom { alpha: 1.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,2,1,2,1",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRom { alpha: 1.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3,3,3,3",
    );
}

#[test]
fn area_catmull_rom_alpha_0_generates_the_expected_path() {
    assert!(
        area([] as [(f64, f64); 0], 0.0, Curve::CatmullRom { alpha: 0.0 })
            .elements()
            .is_empty()
    );
    assert_path(
        &area([(0.0, 1.0)], 0.0, Curve::CatmullRom { alpha: 0.0 }),
        "M0,1L0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0)],
            0.0,
            Curve::CatmullRom { alpha: 0.0 },
        ),
        "M0,1L1,3L1,0L0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            0.0,
            Curve::CatmullRom { alpha: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,2,1,2,1L2,0C2,0,1.333333,0,1,0C0.666667,0,0,0,0,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::CatmullRom { alpha: 0.0 },
        ),
        "M0,1C0,1,0.666667,3,1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3,3,3,3L3,0C3,0,2.333333,0,2,0C1.666667,0,1.333333,0,1,0C0.666667,0,0,0,0,0Z",
    );
}

#[test]
fn line_catmull_rom_open_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::CatmullRomOpen { alpha: 0.5 })
            .elements()
            .is_empty()
    );
    assert!(
        line([(0.0, 1.0)], Curve::CatmullRomOpen { alpha: 0.5 })
            .elements()
            .is_empty()
    );
    assert!(
        line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CatmullRomOpen { alpha: 0.5 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRomOpen { alpha: 0.5 },
        ),
        "M1,3Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRomOpen { alpha: 0.5 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1",
    );
}

#[test]
fn line_catmull_rom_open_alpha_1_generates_the_expected_path() {
    assert!(
        line([] as [(f64, f64); 0], Curve::CatmullRomOpen { alpha: 1.0 })
            .elements()
            .is_empty()
    );
    assert!(
        line([(0.0, 1.0)], Curve::CatmullRomOpen { alpha: 1.0 })
            .elements()
            .is_empty()
    );
    assert!(
        line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CatmullRomOpen { alpha: 1.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRomOpen { alpha: 1.0 },
        ),
        "M1,3Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRomOpen { alpha: 1.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1",
    );
}

#[test]
fn area_catmull_rom_open_alpha_0_5_generates_the_expected_path() {
    assert!(
        area(
            [] as [(f64, f64); 0],
            0.0,
            Curve::CatmullRomOpen { alpha: 0.5 }
        )
        .elements()
        .is_empty()
    );
    assert!(
        area([(0.0, 1.0)], 0.0, Curve::CatmullRomOpen { alpha: 0.5 })
            .elements()
            .is_empty()
    );
    assert!(
        area(
            [(0.0, 1.0), (1.0, 3.0)],
            0.0,
            Curve::CatmullRomOpen { alpha: 0.5 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            0.0,
            Curve::CatmullRomOpen { alpha: 0.5 },
        ),
        "M1,3L1,0Z",
    );
    assert_path(
        &area(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            0.0,
            Curve::CatmullRomOpen { alpha: 0.5 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1L2,0C1.666667,0,1.333333,0,1,0Z",
    );
}

#[test]
fn line_catmull_rom_closed_generates_the_expected_path() {
    assert!(
        line(
            [] as [(f64, f64); 0],
            Curve::CatmullRomClosed { alpha: 0.5 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::CatmullRomClosed { alpha: 0.5 }),
        "M0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CatmullRomClosed { alpha: 0.5 },
        ),
        "M1,3L0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRomClosed { alpha: 0.5 },
        ),
        "M1,3C1.333333,3,2.200267,1.324038,2,1C1.810600,0.693544,0.189400,0.693544,0,1C-0.200267,1.324038,0.666667,3,1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRomClosed { alpha: 0.5 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3.160469,2.858341,3,3C2.796233,3.179882,0.203767,0.820118,0,1C-0.160469,1.141659,0.666667,3,1,3",
    );
}

#[test]
fn line_catmull_rom_closed_alpha_0_generates_the_expected_path() {
    assert!(
        line(
            [] as [(f64, f64); 0],
            Curve::CatmullRomClosed { alpha: 0.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::CatmullRomClosed { alpha: 0.0 }),
        "M0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CatmullRomClosed { alpha: 0.0 },
        ),
        "M1,3L0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRomClosed { alpha: 0.0 },
        ),
        "M1,3C1.333333,3,2.166667,1.333333,2,1C1.833333,0.666667,0.166667,0.666667,0,1C-0.166667,1.333333,0.666667,3,1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRomClosed { alpha: 0.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3.333333,3,3,3C2.666667,3,0.333333,1,0,1C-0.333333,1,0.666667,3,1,3",
    );
}

#[test]
fn line_catmull_rom_closed_alpha_1_generates_the_expected_path() {
    assert!(
        line(
            [] as [(f64, f64); 0],
            Curve::CatmullRomClosed { alpha: 1.0 }
        )
        .elements()
        .is_empty()
    );
    assert_path(
        &line([(0.0, 1.0)], Curve::CatmullRomClosed { alpha: 1.0 }),
        "M0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0)],
            Curve::CatmullRomClosed { alpha: 1.0 },
        ),
        "M1,3L0,1Z",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0)],
            Curve::CatmullRomClosed { alpha: 1.0 },
        ),
        "M1,3C1.333333,3,2.236068,1.314757,2,1C1.788854,0.718473,0.211146,0.718473,0,1C-0.236068,1.314757,0.666667,3,1,3",
    );
    assert_path(
        &line(
            [(0.0, 1.0), (1.0, 3.0), (2.0, 1.0), (3.0, 3.0)],
            Curve::CatmullRomClosed { alpha: 1.0 },
        ),
        "M1,3C1.333333,3,1.666667,1,2,1C2.333333,1,3.031652,2.746782,3,3C2.948962,3.408301,0.051038,0.591699,0,1C-0.031652,1.253218,0.666667,3,1,3",
    );
}
