//! d3-hierarchy v3.1.3 has no test for `cluster.js`.
//!
//! The expected points are what d3 itself computes. `data/fixtures.mjs`
//! writes them to `data/layouts.csv`.

use gpui_vis_layout::hierarchy::Cluster;
use gpui_vis_layout::kurbo::Point;

use crate::support::{CASES, Datum, expected};

#[track_caller]
fn assert_points(cluster: Cluster, layout: &str) {
    for case in CASES {
        let data = Datum::case(case);
        let points = cluster.points(&data.hierarchy());
        let points: Vec<[f64; 2]> = points
            .iter()
            .map(|point: &Point| [point.x, point.y])
            .collect();
        assert_eq!(points, expected(case, layout), "{case}");
    }
}

#[test]
fn fits_the_dendrogram_to_a_size() {
    assert_points(Cluster::new((960.0, 500.0)), "cluster");
}

#[test]
fn spaces_leaves_by_a_node_size() {
    assert_points(Cluster::node_size((10.0, 40.0)), "cluster_node_size");
}
