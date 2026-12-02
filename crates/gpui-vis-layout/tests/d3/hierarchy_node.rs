//! Ported from d3-hierarchy v3.1.3 `test/hierarchy/`: `copy-test.js`,
//! `each-test.js`, `find-test.js`, `index-test.js` and `links-test.js`.
//!
//! Skipped: "ignores non-iterable children", which the types rule out.
//! `node.copy()` is `Clone`. `node.each()` and `node.find()` are
//! `descendants()` with the iterator's own methods.

use std::collections::BTreeSet;

use gpui_vis_layout::hierarchy::Hierarchy;

use crate::support::Datum;

fn named(name: &'static str, children: Vec<Datum>) -> Datum {
    Datum {
        name: name.into(),
        value: 0.0,
        children,
    }
}

fn two_branches() -> Datum {
    named(
        "root",
        vec![
            named("a", vec![named("ab", vec![])]),
            named("b", vec![named("ba", vec![])]),
        ],
    )
}

fn one_branch() -> Datum {
    named(
        "root",
        vec![named("a", vec![]), named("b", vec![named("ba", vec![])])],
    )
}

#[test]
fn copy_copies_values() {
    let data = one_branch();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children).count();
    assert_eq!(hierarchy.clone().root().value(), 2.0);
}

#[test]
fn each_traverses_in_breadth_first_order() {
    let data = two_branches();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children);
    let names: Vec<&str> = hierarchy
        .root()
        .descendants()
        .map(|node| node.data().name.as_str())
        .collect();
    assert_eq!(names, ["root", "a", "b", "ab", "ba"]);
}

#[test]
fn each_before_traverses_in_pre_order() {
    let data = two_branches();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children);
    let names: Vec<&str> = hierarchy
        .root()
        .preorder()
        .map(|node| node.data().name.as_str())
        .collect();
    assert_eq!(names, ["root", "a", "ab", "b", "ba"]);
}

#[test]
fn each_after_traverses_in_post_order() {
    let data = two_branches();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children);
    let names: Vec<&str> = hierarchy
        .root()
        .postorder()
        .map(|node| node.data().name.as_str())
        .collect();
    assert_eq!(names, ["ab", "a", "ba", "b", "root"]);
}

#[test]
fn a_hierarchy_iterates_as_each_does() {
    let data = two_branches();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children);
    let names: Vec<&str> = hierarchy
        .nodes()
        .map(|node| node.data().name.as_str())
        .collect();
    assert_eq!(names, ["root", "a", "b", "ab", "ba"]);
}

#[test]
fn find_finds_nodes() {
    let data = one_branch();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children).count();
    let root = hierarchy.root();
    let name = |node: Option<gpui_vis_layout::hierarchy::Node<&Datum>>| {
        node.expect("a match").data().name.clone()
    };
    assert_eq!(
        name(root.descendants().find(|node| node.data().name == "b")),
        "b"
    );
    assert_eq!(name(root.descendants().next()), "root");
    assert_eq!(name(root.descendants().find(|&node| node != root)), "a");
}

#[test]
fn supports_iterable_children() {
    let children = |name: &'static str| -> BTreeSet<&'static str> {
        match name {
            "root" => BTreeSet::from(["a", "b"]),
            "b" => BTreeSet::from(["ba"]),
            _ => BTreeSet::new(),
        }
    };
    let hierarchy = Hierarchy::new("root", |name| children(name));
    let nodes: Vec<_> = hierarchy.nodes().collect();
    let (root, a, b, ba) = (nodes[0], nodes[1], nodes[2], nodes[3]);
    assert_eq!(*ba.data(), "ba");
    let links: Vec<_> = root.links().collect();
    assert_eq!(links, [(root, a), (root, b), (b, ba)]);
}

#[test]
fn links_returns_source_and_target() {
    let data = one_branch();
    let hierarchy = Hierarchy::new(&data, |datum| &datum.children);
    let root = hierarchy.root();
    let children: Vec<_> = root.children().collect();
    let (a, b) = (children[0], children[1]);
    let ba = b.children().next().expect("b has a child");
    let links: Vec<_> = root.links().collect();
    assert_eq!(links, [(root, a), (root, b), (b, ba)]);
}
