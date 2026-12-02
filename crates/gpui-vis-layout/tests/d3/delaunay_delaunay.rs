//! Ported from d3-delaunay v6.0.6 `test/delaunay-test.js`.
//!
//! Skipped: the `Delaunay.from` variants with accessors or iterables, because
//! `Delaunay::new` takes any iterator of points. `renderPoints`, because a
//! frame fills circles. Default Voronoi bounds and the bounds getters, because
//! `voronoi` takes a `Rect` and returns no bounds. Half a point, because the
//! input is points, not a flat array. `update()`: the tests that call it build
//! a second triangulation here instead.
//!
//! The assertions on `halfedges`, `inedges` and `collinear` are unit tests in
//! `src/delaunay.rs`. Those on `circumcenters` and `vectors` are unit tests in
//! `src/delaunay/voronoi.rs`.

use gpui_vis_layout::{
    delaunay::Delaunay,
    kurbo::{Point, Rect},
};

use crate::support::assert_path;

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

fn find(delaunay: &Delaunay, x: f64, y: f64) -> Option<usize> {
    delaunay.find(Point::new(x, y))
}

#[test]
fn new_triangulates_the_points() {
    let delaunay = Delaunay::new(SQUARE);
    assert_eq!(delaunay.points(), SQUARE.map(Point::from));
    assert_eq!(
        delaunay.triangles().collect::<Vec<_>>(),
        [[0, 2, 1], [2, 3, 1]]
    );
    assert_eq!(delaunay.neighbors(0), [1, 2]);
    assert_eq!(delaunay.neighbors(1), [3, 2, 0]);
    assert_eq!(delaunay.neighbors(2), [0, 1, 3]);
    assert_eq!(delaunay.neighbors(3), [2, 1]);
}

#[test]
fn new_handles_coincident_points() {
    let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
    assert_eq!(delaunay.neighbors(0), [1, 2]);
    assert_eq!(delaunay.neighbors(1), [2, 0]);
    assert_eq!(delaunay.neighbors(2), [0, 1]);
    assert_eq!(delaunay.neighbors(3), []);
}

#[test]
fn voronoi_for_zero_points_draws_nothing() {
    let delaunay = Delaunay::new([(0.0, 0.0); 0]);
    let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    assert!(voronoi.path().is_empty());
}

#[test]
fn voronoi_for_one_point_returns_the_bounding_rectangle() {
    let delaunay = Delaunay::new([(0.0, 0.0)]);
    let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    assert_path(&voronoi.cell(0).unwrap(), "M2,-1L2,2L-1,2L-1,-1Z");
    assert!(voronoi.path().is_empty());
}

#[test]
fn voronoi_for_two_points() {
    let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 0.0)]);
    let voronoi = delaunay.voronoi(Rect::new(-1.0, -1.0, 2.0, 2.0));
    assert_path(&voronoi.cell(0).unwrap(), "M-1,2L-1,-1L0.5,-1L0.5,2Z");
    assert_eq!(find(&delaunay, -1.0, 0.0), Some(0));
    assert_eq!(find(&delaunay, 2.0, 0.0), Some(1));
}

#[test]
fn neighbors_for_collinear_points() {
    let delaunay = Delaunay::new([(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0)]);
    let mut middle = delaunay.neighbors(0);
    middle.sort_unstable();
    assert_eq!(middle, [1, 2]);
    assert_eq!(delaunay.neighbors(1), [0]);
    assert_eq!(delaunay.neighbors(2), [0]);
}

#[test]
fn find_returns_the_index_of_the_cell_that_contains_the_point() {
    let delaunay = Delaunay::new([
        (0.0, 0.0),
        (300.0, 0.0),
        (0.0, 300.0),
        (300.0, 300.0),
        (100.0, 100.0),
    ]);
    assert_eq!(find(&delaunay, 49.0, 49.0), Some(0));
    assert_eq!(find(&delaunay, 51.0, 51.0), Some(4));
}

#[test]
fn find_works_with_one_point() {
    let delaunay = Delaunay::new([(0.0, 1.0)]);
    assert_eq!(find(&delaunay, 0.0, -1.0), Some(0));
    assert_eq!(find(&delaunay, 0.0, 2.2), Some(0));
    let delaunay = Delaunay::new([(0.0, 0.0)]);
    assert_eq!(find(&delaunay, 0.0, -1.0), Some(0));
    assert_eq!(find(&delaunay, 0.0, 1.2), Some(0));
}

#[test]
fn find_works_with_two_points() {
    let delaunay = Delaunay::new([(0.0, 1.0), (0.0, 2.0)]);
    assert_eq!(find(&delaunay, 0.0, -1.0), Some(0));
    assert_eq!(find(&delaunay, 0.0, 2.2), Some(1));
    let delaunay = Delaunay::new([(0.0, 0.0), (0.0, 0.0)]);
    assert_eq!(find(&delaunay, 0.0, -1.0), Some(0));
    assert_eq!(find(&delaunay, 0.0, 1.2), Some(0));
}

#[test]
fn find_returns_none_without_points() {
    let delaunay = Delaunay::new([(0.0, 0.0); 0]);
    assert_eq!(find(&delaunay, 0.0, -1.0), None);
}

#[test]
fn find_works_with_collinear_points() {
    let points = [
        (0.0, 1.0),
        (0.0, 2.0),
        (0.0, 4.0),
        (0.0, 0.0),
        (0.0, 3.0),
        (0.0, 4.0),
        (0.0, 4.0),
    ];
    let delaunay = Delaunay::new(points);
    let found = |x, y| points[find(&delaunay, x, y).unwrap()].1;
    assert_eq!(found(0.0, -1.0), 0.0);
    assert_eq!(found(0.0, 1.2), 1.0);
    assert_eq!(found(1.0, 1.9), 2.0);
    assert_eq!(found(-1.0, 3.3), 3.0);
    assert_eq!(found(10.0, 10.0), 4.0);
    let hinted = delaunay.find_from(Point::new(10.0, 10.0), 0).unwrap();
    assert_eq!(points[hinted].1, 4.0);
}

#[test]
fn neighbors_work_with_collinear_points_2() {
    let points = (0..120).map(|i| (f64::from(i) * 4.0, f64::from(i) / 3.0 + 100.0));
    let delaunay = Delaunay::new(points);
    assert_eq!(delaunay.neighbors(2), [1, 3]);
}

#[test]
fn find_works_with_many_collinear_points() {
    let points: Vec<(f64, f64)> = (0..2000)
        .map(|i| (f64::from(i * i), f64::from(i * i)))
        .collect();
    let delaunay = Delaunay::new(points.iter().copied());
    let found = |x, y| points[find(&delaunay, x, y).unwrap()].1;
    assert_eq!(found(0.0, -1.0), 0.0);
    assert_eq!(found(0.0, 1.2), 1.0);
    assert_eq!(found(3.9, 3.9), 4.0);
    assert_eq!(found(10.0, 9.5), 9.0);
    let hinted = delaunay.find_from(Point::new(10.0, 9.5), 0).unwrap();
    assert_eq!(points[hinted].1, 9.0);
    assert_eq!(found(1e6, 1e6), 1e6);
}

#[test]
fn find_with_a_coincident_point() {
    let delaunay = Delaunay::new([(0.0, 0.0), (0.0, 0.0), (10.0, 10.0), (10.0, -10.0)]);
    assert_eq!(find(&delaunay, 100.0, 100.0), Some(2));
    assert!(delaunay.find_from(Point::ORIGIN, 1).is_some());
    let mut points = vec![(0.0, 0.0); 1000];
    points.extend([(10.0, 10.0), (10.0, -10.0)]);
    let delaunay = Delaunay::new(points);
    assert!(delaunay.find_from(Point::ORIGIN, 1).is_some());
}

#[test]
fn find_from_traverses_the_convex_hull() {
    let flat = [
        509, 253, 426, 240, 426, 292, 567, 272, 355, 356, 413, 392, 319, 408, 374, 285, 327, 303,
        381, 215, 475, 319, 301, 352, 247, 426, 532, 334, 234, 366, 479, 375, 251, 302, 340, 170,
        160, 377, 626, 317, 177, 296, 322, 243, 195, 422, 241, 232, 585, 358, 666, 406, 689, 343,
        172, 198, 527, 401, 766, 350, 444, 432, 117, 316, 267, 170, 580, 412, 754, 425, 117, 231,
        725, 300, 700, 222, 438, 165, 703, 168, 558, 221, 475, 211, 491, 125, 216, 166, 240, 108,
        783, 266, 640, 258, 184, 77, 387, 90, 162, 125, 621, 162, 296, 78, 532, 154, 763, 199, 132,
        165, 422, 343, 312, 128, 125, 77, 450, 95, 635, 106, 803, 415, 714, 63, 529, 87, 388, 152,
        575, 126, 573, 64, 726, 381, 773, 143, 787, 67, 690, 117, 813, 203, 811, 319,
    ];
    let (pairs, _) = flat.as_chunks();
    let points = pairs.iter().map(|&[x, y]| (f64::from(x), f64::from(y)));
    let delaunay = Delaunay::new(points);
    assert_eq!(find(&delaunay, 49.0, 311.0), Some(31));
    assert_eq!(delaunay.find_from(Point::new(49.0, 311.0), 22), Some(31));
}

#[test]
fn the_hull_path_is_closed() {
    let delaunay = Delaunay::new(SQUARE);
    assert_path(&delaunay.hull_path(), "M0,1L1,1L1,0L0,0Z");
}
