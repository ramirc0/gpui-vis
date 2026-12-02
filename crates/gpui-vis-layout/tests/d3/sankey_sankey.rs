//! d3-sankey v0.12.3 skips its only test, `test/sankey-test.js`, and the
//! fixtures beside it are stale.
//!
//! The expected values are what d3 itself computes. `data/flows.mjs` writes
//! them to `data/sankey.csv` for each graph in `data/graphs.csv`. The `energy`
//! graph is upstream's `test/energy.json`.
//!
//! Skipped: `nodeId`, `nodeSort`, `linkSort`, `fixedValue`, `extent` and
//! `update`, which the port does not have.

use gpui_vis_layout::sankey::{Align, Sankey};

use crate::support::table;

const GRAPHS: [&str; 6] = ["link", "chains", "diamond", "skip", "uneven", "energy"];

/// Returns the node count and the links of a graph in `data/graphs.csv`.
fn graph(name: &str) -> (usize, Vec<(usize, usize, f64)>) {
    let rows: Vec<Vec<String>> = table("graphs.csv")
        .into_iter()
        .filter(|row| row[0] == name)
        .collect();
    let index = |text: &String| text.parse().expect("an index");
    let links = rows
        .iter()
        .map(|row| {
            (
                index(&row[2]),
                index(&row[3]),
                row[4].parse().expect("a value"),
            )
        })
        .collect();
    (index(&rows[0][1]), links)
}

/// Returns d3's numbers for the nodes or the links of a graph, in index order.
fn expected(graph: &str, layout: &str, kind: &str) -> Vec<Vec<f64>> {
    table("sankey.csv")
        .iter()
        .filter(|row| row[0] == graph && row[1] == layout && row[2] == kind)
        .map(|row| {
            row[3..]
                .iter()
                .map(|text| text.parse().expect("a number"))
                .collect()
        })
        .collect()
}

#[track_caller]
fn assert_graphs(sankey: Sankey, layout: &str) {
    for name in GRAPHS {
        let (count, links) = graph(name);
        let graph = sankey.graph(count, links).expect("no circular link");
        let nodes: Vec<Vec<f64>> = graph
            .nodes
            .iter()
            .map(|node| {
                vec![
                    node.rect.x0,
                    node.rect.y0,
                    node.rect.x1,
                    node.rect.y1,
                    node.value,
                    node.depth as f64,
                    node.height as f64,
                    node.layer as f64,
                ]
            })
            .collect();
        assert_eq!(nodes, expected(name, layout, "node"), "{name} nodes");
        let links: Vec<Vec<f64>> = graph
            .links
            .iter()
            .map(|link| vec![link.width, link.start.y, link.end.y])
            .collect();
        assert_eq!(links, expected(name, layout, "link"), "{name} links");
        for link in &graph.links {
            assert_eq!(link.start.x, graph.nodes[link.source].rect.x1);
            assert_eq!(link.end.x, graph.nodes[link.target].rect.x0);
        }
    }
}

fn sized() -> Sankey {
    Sankey::new((960.0, 500.0))
}

#[test]
fn justifies_by_default() {
    assert_graphs(sized().node_width(15.0).node_padding(10.0), "justify");
}

#[test]
fn aligns_left() {
    assert_graphs(sized().align(Align::Left), "left");
}

#[test]
fn aligns_right() {
    assert_graphs(sized().align(Align::Right), "right");
}

#[test]
fn aligns_center() {
    assert_graphs(sized().align(Align::Center), "center");
}

#[test]
fn relaxes_for_more_iterations_without_padding() {
    assert_graphs(
        sized().node_width(30.0).node_padding(0.0).iterations(32),
        "tight",
    );
}

#[test]
fn spreads_each_column_evenly_without_iterations() {
    assert_graphs(sized().iterations(0), "still");
}
