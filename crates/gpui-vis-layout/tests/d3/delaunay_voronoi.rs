//! Ported from d3-delaunay v6.0.6 `test/voronoi-test.js`.
//!
//! Skipped: nothing. The two `update()` tests build a second diagram instead.
//!
//! `cell` returns d3's `renderCell` path. A path has one element per point of
//! d3's `cellPolygon`, the closing one included, so the tests on a polygon's
//! length count path elements.

use gpui_vis_layout::{
    delaunay::Delaunay,
    kurbo::{Point, Rect},
};

use crate::support::assert_path;

fn sorted_neighbors(points: &[(f64, f64)], bounds: Rect) -> Vec<Vec<usize>> {
    let delaunay = Delaunay::new(points.iter().copied());
    let voronoi = delaunay.voronoi(bounds);
    (0..points.len())
        .map(|index| {
            let mut neighbors = voronoi.neighbors(index);
            neighbors.sort_unstable();
            neighbors
        })
        .collect()
}

fn cell_lengths(points: &[(f64, f64)], bounds: Rect) -> Vec<usize> {
    let delaunay = Delaunay::new(points.iter().copied());
    let voronoi = delaunay.voronoi(bounds);
    voronoi
        .cells()
        .map(|(_, cell)| cell.elements().len())
        .collect()
}

#[test]
fn cell_is_none_for_coincident_points() {
    let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
    let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    assert_eq!(voronoi.cell(3), None);
}

#[test]
fn cell_handles_a_midpoint_coincident_with_the_circumcenter() {
    let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    assert_path(&voronoi.cell(0).unwrap(), "M-1,-1L0.5,-1L0.5,0.5L-1,0.5Z");
    assert_path(&voronoi.cell(1).unwrap(), "M2,-1L2,2L0.5,0.5L0.5,-1Z");
    assert_path(&voronoi.cell(2).unwrap(), "M-1,2L-1,0.5L0.5,0.5L2,2Z");
}

#[test]
fn contains_is_false_for_coincident_points() {
    let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
    let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    assert!(!voronoi.contains(3, Point::new(1.0, 0.0)));
    assert!(voronoi.contains(1, Point::new(1.0, 0.0)));
}

#[test]
fn a_diagram_of_moved_points() {
    let points = [
        (0.0, 0.0),
        (300.0, 0.0),
        (0.0, 300.0),
        (300.0, 300.0),
        (100.0, 100.0),
    ];
    let delaunay = Delaunay::new(points.map(|(x, y)| (10.0 - x, 10.0 - y)));
    let voronoi = delaunay.voronoi(Rect::new(-500.0, -500.0, 500.0, 500.0));
    assert_path(
        &voronoi.cell(1).unwrap(),
        "M-500,500L-500,-140L-240,-140L-140,60L-140,500Z",
    );
}

#[test]
fn a_degenerate_diagram() {
    let delaunay = Delaunay::new([(0.0, 0.0); 5]);
    let voronoi = delaunay.voronoi(Rect::new(-500.0, -500.0, 500.0, 500.0));
    assert_path(
        &voronoi.cell(0).unwrap(),
        "M500,-500L500,500L-500,500L-500,-500Z",
    );
    assert_eq!(voronoi.cell(1), None);
}

#[test]
fn zero_length_edges_are_removed() {
    let delaunay = Delaunay::new([(50.0, 10.0), (10.0, 50.0), (10.0, 10.0), (200.0, 100.0)]);
    let voronoi = delaunay.voronoi(Rect::new(40.0, 40.0, 440.0, 180.0));
    assert_eq!(voronoi.cell(0).unwrap().elements().len(), 4);
    let delaunay = Delaunay::new([(10.0, 10.0), (20.0, 10.0)]);
    let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 30.0, 20.0));
    assert_path(&voronoi.cell(0).unwrap(), "M0,20L0,0L15,0L15,20Z");
}

#[test]
fn neighbors_are_clipped() {
    let points = [
        (300.0, 10.0),
        (200.0, 100.0),
        (300.0, 100.0),
        (10.0, 10.0),
        (350.0, 200.0),
        (350.0, 400.0),
    ];
    let expected: [&[usize]; 6] = [&[1, 2], &[0, 2, 3], &[0, 1, 4], &[1], &[2], &[]];
    assert_eq!(
        sorted_neighbors(&points, Rect::new(0.0, 0.0, 500.0, 150.0)),
        expected
    );
}

#[test]
fn unnecessary_points_on_the_corners_are_avoided() {
    let cases = [
        (
            [
                (289.0, 25.0),
                (3.0, 22.0),
                (93.0, 165.0),
                (282.0, 184.0),
                (65.0, 89.0),
            ],
            [6, 4, 6, 5, 6],
        ),
        (
            [
                (189.0, 13.0),
                (197.0, 26.0),
                (47.0, 133.0),
                (125.0, 77.0),
                (288.0, 15.0),
            ],
            [4, 6, 5, 6, 5],
        ),
        (
            [
                (44.0, 42.0),
                (210.0, 193.0),
                (113.0, 103.0),
                (185.0, 43.0),
                (184.0, 37.0),
            ],
            [5, 5, 7, 5, 6],
        ),
    ];
    for (points, lengths) in cases {
        assert_eq!(
            cell_lengths(&points, Rect::new(0.0, 0.0, 290.0, 190.0)),
            lengths
        );
    }
}

#[test]
fn a_degenerate_triangle_is_avoided() {
    let points = [
        (424.75, 253.75),
        (424.75, 253.74999999999997),
        (407.17640687119285, 296.17640687119285),
        (364.75, 313.75),
        (322.32359312880715, 296.17640687119285),
        (304.75, 253.75),
        (322.32359312880715, 211.32359312880715),
        (364.75, 193.75),
        (407.17640687119285, 211.32359312880715),
        (624.75, 253.75),
        (607.1764068711929, 296.17640687119285),
        (564.75, 313.75),
        (522.3235931288071, 296.17640687119285),
        (504.75, 253.75),
        (564.75, 193.75),
    ];
    let delaunay = Delaunay::new(points);
    let voronoi = delaunay.voronoi(Rect::new(10.0, 10.0, 960.0, 500.0));
    assert_eq!(voronoi.cell(0).unwrap().elements().len(), 4);
}

#[test]
fn cells_leaves_out_empty_cells_and_names_each_cell_by_its_index() {
    let delaunay = Delaunay::new([(0.0, 0.0), (3.0, 3.0), (1.0, 1.0), (-3.0, -2.0)]);
    let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 2.0, 2.0));
    let cells: Vec<_> = voronoi.cells().collect();
    assert_eq!(cells.len(), 2);
    assert_eq!((cells[0].0, cells[1].0), (0, 2));
    assert_path(&cells[0].1, "M0,0L1,0L0,1Z");
    assert_path(&cells[1].1, "M2,2L0,2L0,1L1,0L2,0Z");
}

const KITE: [(f64, f64); 4] = [(10.0, 10.0), (36.0, 27.0), (90.0, 19.0), (50.0, 75.0)];
const KITE_NEIGHBORS: [&[usize]; 4] = [&[1], &[0, 2, 3], &[1, 3], &[1, 2]];

#[test]
fn neighbors_returns_the_correct_neighbors() {
    assert_eq!(
        sorted_neighbors(&KITE, Rect::new(0.0, 0.0, 100.0, 90.0)),
        KITE_NEIGHBORS
    );
}

#[test]
fn neighbors_returns_the_correct_neighbors_flipped_vertically() {
    let points = KITE.map(|(x, y)| (x, -y));
    assert_eq!(
        sorted_neighbors(&points, Rect::new(0.0, -90.0, 100.0, 0.0)),
        KITE_NEIGHBORS
    );
}

#[test]
fn neighbors_returns_the_correct_neighbors_flipped_horizontally() {
    let points = KITE.map(|(x, y)| (-x, y));
    assert_eq!(
        sorted_neighbors(&points, Rect::new(-100.0, 0.0, 0.0, 90.0)),
        KITE_NEIGHBORS
    );
}

#[test]
fn neighbors_returns_the_correct_neighbors_rotated() {
    let points = KITE.map(|(x, y)| (-x, -y));
    assert_eq!(
        sorted_neighbors(&points, Rect::new(-100.0, -90.0, 0.0, 0.0)),
        KITE_NEIGHBORS
    );
}

#[test]
fn returns_the_expected_result_for_issue_136() {
    let points = [
        (447.27981036477433, 698.9400262172304),
        (485.27830313288746, 668.9946483670656),
        (611.9525697080425, 397.71056371206487),
        (491.44637766366105, 692.071157339428),
        (697.553622336339, 692.071157339428),
        (497.00778156318086, 667.1990851383492),
        (691.9922184368191, 667.1990851383492),
        (544.9897579870977, 407.0828550310619),
        (543.1738215956482, 437.35879519252677),
    ];
    let delaunay = Delaunay::new(points);
    let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, 1000.0, 1000.0));
    assert_eq!(voronoi.cell(3).unwrap().elements().len(), 6);
}

#[test]
fn returns_the_expected_result_for_issue_141() {
    let mut points = vec![(10.0, 190.0)];
    points.extend((0..7).map(|i| (f64::from(i) * 80.0, f64::from(i) * 50.0 / 7.0)));
    assert_eq!(
        cell_lengths(&points, Rect::new(1.0, 1.0, 499.0, 199.0)),
        [7, 5, 5, 5, 6, 5, 5, 5]
    );
}
