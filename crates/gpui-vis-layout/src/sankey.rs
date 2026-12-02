//! Flow diagrams: nodes in columns, joined by links as wide as their values.
//!
//! After d3-sankey's `sankey.js` and `align.js`.

use std::cmp::Ordering;
use std::error::Error;
use std::fmt;
use std::mem;

use kurbo::{BezPath, Point, Rect, Size};

use crate::shape;

/// Lays out a flow diagram.
///
/// Nodes are numbers from 0. A link is `(source, target, value)`. Keep the
/// names and colors in a slice of your own and index it by node.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::sankey::Sankey;
///
/// let (coal, gas, power, homes) = (0, 1, 2, 3);
/// let links = [(coal, power, 3.0), (gas, power, 1.0), (power, homes, 4.0)];
/// let graph = Sankey::new((600.0, 200.0)).graph(4, links)?;
/// assert_eq!(graph.nodes[homes].rect.x1, 600.0);
/// assert_eq!(graph.links[0].width, 3.0 * graph.links[1].width);
/// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sankey {
    size: Size,
    node_width: f64,
    node_padding: f64,
    align: Align,
    iterations: usize,
}

/// Which column a node takes when its links leave it a choice.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::sankey::{Align, Sankey};
///
/// // Node 3 has no outgoing link, and its only source is in the first column.
/// let links = [(0, 1, 1.0), (1, 2, 1.0), (0, 3, 1.0)];
/// let layer = |align| Sankey::new((300.0, 100.0)).align(align).graph(4, links).unwrap().nodes[3].layer;
/// assert_eq!(layer(Align::Justify), 2);
/// assert_eq!(layer(Align::Left), 1);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// As far left as its incoming links allow.
    Left,
    /// As far right as its outgoing links allow.
    Right,
    /// As [`Align::Left`], but a node without incoming links sits just before its nearest target.
    Center,
    /// As [`Align::Left`], but a node without outgoing links sits in the last column.
    #[default]
    Justify,
}

/// The result of [`Sankey::graph`]: one [`Node`] per node and one [`Link`]
/// per link, each in the order given.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::sankey::Sankey;
///
/// let graph = Sankey::new((100.0, 50.0)).graph(2, [(0, 1, 5.0)])?;
/// assert_eq!((graph.nodes.len(), graph.links.len()), (2, 1));
/// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    /// The nodes, indexed as the links name them.
    pub nodes: Vec<Node>,
    /// The links, in input order.
    pub links: Vec<Link>,
}

/// A placed node of a flow diagram.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::kurbo::Rect;
/// use gpui_vis_layout::sankey::Sankey;
///
/// let graph = Sankey::new((100.0, 50.0)).node_width(10.0).graph(2, [(0, 1, 5.0)])?;
/// assert_eq!(graph.nodes[0].rect, Rect::new(0.0, 0.0, 10.0, 50.0));
/// assert_eq!(graph.nodes[1].value, 5.0);
/// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    /// The node's bar.
    pub rect: Rect,
    /// The larger of the sums of the incoming and the outgoing link values.
    pub value: f64,
    /// The number of links on the longest path that leads to the node.
    pub depth: usize,
    /// The number of links on the longest path that leaves the node.
    pub height: usize,
    /// The node's column, counted from the left.
    pub layer: usize,
}

/// A placed link of a flow diagram.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::kurbo::Point;
/// use gpui_vis_layout::sankey::Sankey;
///
/// let graph = Sankey::new((100.0, 50.0)).node_width(10.0).graph(2, [(0, 1, 5.0)])?;
/// let link = graph.links[0];
/// assert_eq!((link.start, link.end), (Point::new(10.0, 25.0), Point::new(90.0, 25.0)));
/// assert_eq!(link.width, 50.0);
/// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    /// The node the link leaves.
    pub source: usize,
    /// The node the link enters.
    pub target: usize,
    /// The link's value. A value that is not finite counts as 0.
    pub value: f64,
    /// The link's thickness, in proportion to its value.
    pub width: f64,
    /// The middle of the link where it leaves the right side of its source.
    pub start: Point,
    /// The middle of the link where it enters the left side of its target.
    pub end: Point,
}

impl Link {
    /// Returns the link's center line, an S-shaped curve. Stroke it at
    /// [`Link::width`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::Sankey;
    ///
    /// let graph = Sankey::new((100.0, 50.0)).node_width(10.0).graph(2, [(0, 1, 5.0)])?;
    /// assert_eq!(graph.links[0].path().to_svg(), "M10,25 C50,25 50,25 90,25");
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn path(&self) -> BezPath {
        shape::link(self.start, self.end, shape::Link::Horizontal)
    }
}

/// The error for links that lead from a node back to itself. A flow diagram
/// has no column for such a node.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::sankey::{Circular, Sankey};
///
/// let graph = Sankey::new((100.0, 50.0)).graph(2, [(0, 1, 1.0), (1, 0, 1.0)]);
/// assert_eq!(graph, Err(Circular));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Circular;

impl fmt::Display for Circular {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the links form a cycle")
    }
}

impl Error for Circular {}

impl Sankey {
    /// Creates a layout that fills `size`, with nodes 24 wide, at least 8
    /// apart, and [`Align::Justify`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::Sankey;
    ///
    /// let graph = Sankey::new((300.0, 100.0)).graph(3, [(0, 2, 1.0), (1, 2, 1.0)])?;
    /// assert_eq!(graph.nodes[0].rect.width(), 24.0);
    /// assert_eq!(graph.nodes[1].rect.y0 - graph.nodes[0].rect.y1, 8.0);
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            node_width: 24.0,
            node_padding: 8.0,
            align: Align::Justify,
            iterations: 6,
        }
    }

    /// Sets the width of each node's bar.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::Sankey;
    ///
    /// let graph = Sankey::new((300.0, 100.0)).node_width(15.0).graph(2, [(0, 1, 1.0)])?;
    /// assert_eq!(graph.nodes[1].rect.x0, 285.0);
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn node_width(mut self, width: f64) -> Self {
        self.node_width = width;
        self
    }

    /// Sets the least gap between two nodes of a column. A column too full
    /// for it gets a smaller gap.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::Sankey;
    ///
    /// let graph = Sankey::new((300.0, 100.0)).node_padding(20.0).graph(3, [(0, 2, 1.0), (1, 2, 1.0)])?;
    /// assert_eq!(graph.nodes[1].rect.y0 - graph.nodes[0].rect.y1, 20.0);
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn node_padding(mut self, padding: f64) -> Self {
        self.node_padding = padding;
        self
    }

    /// Sets how nodes pick their columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::{Align, Sankey};
    ///
    /// let links = [(0, 1, 1.0), (1, 2, 1.0), (3, 2, 1.0)];
    /// let graph = Sankey::new((300.0, 100.0)).align(Align::Right).graph(4, links)?;
    /// assert_eq!(graph.nodes[3].layer, 1);
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets how often the layout moves each node toward its neighbors. More
    /// passes give straighter links. The default is 6.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::Sankey;
    ///
    /// let links = [(0, 2, 1.0), (1, 2, 1.0), (1, 3, 4.0)];
    /// let still = Sankey::new((300.0, 100.0)).iterations(0).graph(4, links)?;
    /// let relaxed = Sankey::new((300.0, 100.0)).iterations(32).graph(4, links)?;
    /// assert_ne!(still.nodes[2].rect, relaxed.nodes[2].rect);
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn iterations(mut self, iterations: usize) -> Self {
        self.iterations = iterations;
        self
    }

    /// Places `nodes` nodes and the `links` between them. A link is
    /// `(source, target, value)`.
    ///
    /// # Errors
    ///
    /// Returns [`Circular`] when the links lead from a node back to itself.
    ///
    /// # Panics
    ///
    /// Panics when a link names a node that is not below `nodes`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::sankey::Sankey;
    ///
    /// let graph = Sankey::new((300.0, 100.0)).graph(3, [(0, 1, 2.0), (1, 2, 2.0)])?;
    /// let layers: Vec<usize> = graph.nodes.iter().map(|node| node.layer).collect();
    /// assert_eq!(layers, [0, 1, 2]);
    /// # Ok::<(), gpui_vis_layout::sankey::Circular>(())
    /// ```
    pub fn graph(
        &self,
        nodes: usize,
        links: impl IntoIterator<Item = (usize, usize, f64)>,
    ) -> Result<Graph, Circular> {
        let mut flows = Flows::new(nodes, links);
        let depths = ranks(&flows.outgoing, &flows.target)?;
        let heights = ranks(&flows.incoming, &flows.source)?;
        let Some(deepest) = depths.iter().max() else {
            return Ok(Graph::default());
        };
        let layers = deepest + 1;

        let mut columns = vec![Vec::new(); layers];
        for node in 0..nodes {
            let layer = match self.align {
                Align::Left => depths[node],
                Align::Right => layers - 1 - heights[node],
                Align::Justify if flows.outgoing[node].is_empty() => layers - 1,
                Align::Justify => depths[node],
                Align::Center if !flows.incoming[node].is_empty() => depths[node],
                Align::Center => {
                    let targets = flows.outgoing[node].iter();
                    let nearest = targets.map(|&link| depths[flows.target[link]]).min();
                    nearest.map_or(0, |depth| depth - 1)
                }
            };
            flows.layer[node] = layer;
            columns[layer].push(node);
        }

        flows.height = self.size.height;
        let fullest = columns.iter().map(Vec::len).max().unwrap_or(1);
        flows.padding = self
            .node_padding
            .min(self.size.height / (fullest as f64 - 1.0));
        flows.spread(&columns);
        for iteration in 0..self.iterations {
            let alpha = 0.99_f64.powf(iteration as f64);
            let beta = (1.0 - alpha).max((iteration + 1) as f64 / self.iterations as f64);
            flows.relax_right_to_left(&mut columns, alpha, beta);
            flows.relax_left_to_right(&mut columns, alpha, beta);
        }
        let (starts, ends) = flows.link_breadths();

        let step = (self.size.width - self.node_width) / (layers as f64 - 1.0);
        let left = |node: usize| match flows.layer[node] {
            0 => 0.0,
            layer => layer as f64 * step,
        };
        let nodes = (0..nodes)
            .map(|node| Node {
                rect: Rect::new(
                    left(node),
                    flows.y0[node],
                    left(node) + self.node_width,
                    flows.y1[node],
                ),
                value: flows.value[node],
                depth: depths[node],
                height: heights[node],
                layer: flows.layer[node],
            })
            .collect();
        let links = (0..flows.source.len())
            .map(|link| {
                let (source, target) = (flows.source[link], flows.target[link]);
                Link {
                    source,
                    target,
                    value: flows.amount[link],
                    width: flows.width[link],
                    start: Point::new(left(source) + self.node_width, starts[link]),
                    end: Point::new(left(target), ends[link]),
                }
            })
            .collect();
        Ok(Graph { nodes, links })
    }
}

/// Returns for each node the number of steps on the longest walk that
/// reaches it. `links[node]` are the links to follow from a node and `ends`
/// is where each link leads.
fn ranks(links: &[Vec<usize>], ends: &[usize]) -> Result<Vec<usize>, Circular> {
    let count = links.len();
    let mut ranks = vec![0; count];
    let mut current: Vec<usize> = (0..count).collect();
    let mut rank = 0;
    while !current.is_empty() {
        let mut is_next = vec![false; count];
        for &node in &current {
            ranks[node] = rank;
            for &link in &links[node] {
                is_next[ends[link]] = true;
            }
        }
        rank += 1;
        if rank > count {
            return Err(Circular);
        }
        current = (0..count).filter(|&node| is_next[node]).collect();
    }
    Ok(ranks)
}

/// The state of a layout in progress. Links and nodes are indices into its vectors.
struct Flows {
    source: Vec<usize>,
    target: Vec<usize>,
    amount: Vec<f64>,
    width: Vec<f64>,
    /// The links that leave each node, top to bottom.
    outgoing: Vec<Vec<usize>>,
    /// The links that enter each node, top to bottom.
    incoming: Vec<Vec<usize>>,
    value: Vec<f64>,
    layer: Vec<usize>,
    /// The top of each node. NaN until its column is spread, as d3's is
    /// `undefined`: the first link sorts must leave such nodes in index order.
    y0: Vec<f64>,
    y1: Vec<f64>,
    height: f64,
    padding: f64,
}

impl Flows {
    fn new(nodes: usize, links: impl IntoIterator<Item = (usize, usize, f64)>) -> Self {
        let mut flows = Self {
            source: Vec::new(),
            target: Vec::new(),
            amount: Vec::new(),
            width: Vec::new(),
            outgoing: vec![Vec::new(); nodes],
            incoming: vec![Vec::new(); nodes],
            value: Vec::new(),
            layer: vec![0; nodes],
            y0: vec![f64::NAN; nodes],
            y1: vec![f64::NAN; nodes],
            height: 0.0,
            padding: 0.0,
        };
        for (link, (source, target, amount)) in links.into_iter().enumerate() {
            assert!(
                source < nodes && target < nodes,
                "link {link} joins nodes {source} and {target}, but there are {nodes} nodes"
            );
            flows.outgoing[source].push(link);
            flows.incoming[target].push(link);
            flows.source.push(source);
            flows.target.push(target);
            flows
                .amount
                .push(if amount.is_finite() { amount } else { 0.0 });
        }
        flows.width = vec![0.0; flows.amount.len()];
        let total = |links: &Vec<usize>| links.iter().map(|&link| flows.amount[link]).sum::<f64>();
        flows.value = (0..nodes)
            .map(|node| total(&flows.outgoing[node]).max(total(&flows.incoming[node])))
            .collect();
        flows
    }

    /// d3's `initializeNodeBreadths`.
    fn spread(&mut self, columns: &[Vec<usize>]) {
        let scale = columns
            .iter()
            .map(|column| {
                let total: f64 = column.iter().map(|&node| self.value[node]).sum();
                (self.height - (column.len() as f64 - 1.0) * self.padding) / total
            })
            .fold(f64::INFINITY, f64::min);
        let scale = if scale.is_finite() { scale } else { 0.0 };
        for column in columns {
            let mut y = 0.0;
            for &node in column {
                self.y0[node] = y;
                self.y1[node] = y + self.value[node] * scale;
                y = self.y1[node] + self.padding;
                for &link in &self.outgoing[node] {
                    self.width[link] = self.amount[link] * scale;
                }
            }
            let gap = (self.height - y + self.padding) / (column.len() as f64 + 1.0);
            for (place, &node) in column.iter().enumerate() {
                self.shift(node, gap * (place as f64 + 1.0));
            }
            for &node in column {
                self.sort_outgoing(node);
                self.sort_incoming(node);
            }
        }
    }

    fn shift(&mut self, node: usize, by: f64) {
        self.y0[node] += by;
        self.y1[node] += by;
    }

    /// Orders the links that leave `node` by the top of their targets.
    fn sort_outgoing(&mut self, node: usize) {
        let mut links = mem::take(&mut self.outgoing[node]);
        links.sort_by(|&a, &b| {
            top_to_bottom(self.y0[self.target[a]], self.y0[self.target[b]]).then(a.cmp(&b))
        });
        self.outgoing[node] = links;
    }

    /// Orders the links that enter `node` by the top of their sources.
    fn sort_incoming(&mut self, node: usize) {
        let mut links = mem::take(&mut self.incoming[node]);
        links.sort_by(|&a, &b| {
            top_to_bottom(self.y0[self.source[a]], self.y0[self.source[b]]).then(a.cmp(&b))
        });
        self.incoming[node] = links;
    }

    /// d3's `reorderNodeLinks`: the node moved, so its neighbors sort the links they share with it.
    fn sort_links_around(&mut self, node: usize) {
        for at in 0..self.incoming[node].len() {
            self.sort_outgoing(self.source[self.incoming[node][at]]);
        }
        for at in 0..self.outgoing[node].len() {
            self.sort_incoming(self.target[self.outgoing[node][at]]);
        }
    }

    /// Moves each node toward where its incoming links would run straight.
    fn relax_left_to_right(&mut self, columns: &mut [Vec<usize>], alpha: f64, beta: f64) {
        for column in columns.iter_mut().skip(1) {
            for &target in column.iter() {
                let (mut y, mut weight) = (0.0, 0.0);
                for &link in &self.incoming[target] {
                    let source = self.source[link];
                    let pull =
                        self.amount[link] * (self.layer[target] as f64 - self.layer[source] as f64);
                    y += self.target_top(source, target) * pull;
                    weight += pull;
                }
                if weight > 0.0 {
                    self.shift(target, (y / weight - self.y0[target]) * alpha);
                    self.sort_links_around(target);
                }
            }
            self.resolve_collisions(column, beta);
        }
    }

    /// Moves each node toward where its outgoing links would run straight.
    fn relax_right_to_left(&mut self, columns: &mut [Vec<usize>], alpha: f64, beta: f64) {
        for column in columns.iter_mut().rev().skip(1) {
            for &source in column.iter() {
                let (mut y, mut weight) = (0.0, 0.0);
                for &link in &self.outgoing[source] {
                    let target = self.target[link];
                    let pull =
                        self.amount[link] * (self.layer[target] as f64 - self.layer[source] as f64);
                    y += self.source_top(source, target) * pull;
                    weight += pull;
                }
                if weight > 0.0 {
                    self.shift(source, (y / weight - self.y0[source]) * alpha);
                    self.sort_links_around(source);
                }
            }
            self.resolve_collisions(column, beta);
        }
    }

    /// Returns the top `target` would need for a straight link from `source`.
    fn target_top(&self, source: usize, target: usize) -> f64 {
        let leaving = &self.outgoing[source];
        let mut y = self.y0[source] - (leaving.len() as f64 - 1.0) * self.padding / 2.0;
        for &link in leaving {
            if self.target[link] == target {
                break;
            }
            y += self.width[link] + self.padding;
        }
        for &link in &self.incoming[target] {
            if self.source[link] == source {
                break;
            }
            y -= self.width[link];
        }
        y
    }

    /// Returns the top `source` would need for a straight link to `target`.
    fn source_top(&self, source: usize, target: usize) -> f64 {
        let entering = &self.incoming[target];
        let mut y = self.y0[target] - (entering.len() as f64 - 1.0) * self.padding / 2.0;
        for &link in entering {
            if self.source[link] == source {
                break;
            }
            y += self.width[link] + self.padding;
        }
        for &link in &self.outgoing[source] {
            if self.target[link] == target {
                break;
            }
            y -= self.width[link];
        }
        y
    }

    /// Sorts a column top to bottom, then pushes overlapping nodes apart,
    /// outward from the middle node and then inward from both edges.
    fn resolve_collisions(&mut self, column: &mut [usize], strength: f64) {
        column.sort_by(|&a, &b| top_to_bottom(self.y0[a], self.y0[b]));
        let middle = column.len() / 2;
        let subject = column[middle];
        self.push_up(&column[..middle], self.y0[subject] - self.padding, strength);
        self.push_down(
            &column[middle + 1..],
            self.y1[subject] + self.padding,
            strength,
        );
        self.push_up(column, self.height, strength);
        self.push_down(column, 0.0, strength);
    }

    /// Moves each node that starts above `y` down, top to bottom.
    fn push_down(&mut self, nodes: &[usize], mut y: f64, strength: f64) {
        for &node in nodes {
            let overlap = (y - self.y0[node]) * strength;
            if overlap > 1e-6 {
                self.shift(node, overlap);
            }
            y = self.y1[node] + self.padding;
        }
    }

    /// Moves each node that ends below `y` up, bottom to top.
    fn push_up(&mut self, nodes: &[usize], mut y: f64, strength: f64) {
        for &node in nodes.iter().rev() {
            let overlap = (self.y1[node] - y) * strength;
            if overlap > 1e-6 {
                self.shift(node, -overlap);
            }
            y = self.y0[node] - self.padding;
        }
    }

    /// Returns the middle of each link at its source and at its target.
    fn link_breadths(&self) -> (Vec<f64>, Vec<f64>) {
        let mut starts = vec![0.0; self.width.len()];
        let mut ends = starts.clone();
        for node in 0..self.y0.len() {
            let mut y = self.y0[node];
            for &link in &self.outgoing[node] {
                starts[link] = y + self.width[link] / 2.0;
                y += self.width[link];
            }
            let mut y = self.y0[node];
            for &link in &self.incoming[node] {
                ends[link] = y + self.width[link] / 2.0;
                y += self.width[link];
            }
        }
        (starts, ends)
    }
}

/// Compares as d3's `a.y0 - b.y0`, where a NaN difference counts as a tie.
fn top_to_bottom(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_nodes_give_an_empty_graph() {
        assert_eq!(
            Sankey::new((100.0, 100.0)).graph(0, []),
            Ok(Graph::default())
        );
    }

    #[test]
    fn nodes_without_links_share_one_finite_column() {
        let graph = Sankey::new((100.0, 100.0)).graph(2, []).unwrap();
        for node in &graph.nodes {
            assert_eq!((node.rect.x0, node.rect.x1), (0.0, 24.0));
            assert!(node.rect.y0.is_finite() && node.rect.height() == 0.0);
        }
    }

    #[test]
    fn a_link_from_a_node_to_itself_is_circular() {
        assert_eq!(
            Sankey::new((100.0, 100.0)).graph(1, [(0, 0, 1.0)]),
            Err(Circular)
        );
    }

    #[test]
    fn a_value_that_is_not_finite_counts_as_zero() {
        let links = [(0, 1, f64::NAN), (0, 2, 2.0)];
        let graph = Sankey::new((100.0, 100.0)).graph(3, links).unwrap();
        assert_eq!((graph.links[0].value, graph.links[0].width), (0.0, 0.0));
        assert_eq!(graph.nodes[0].value, 2.0);
        assert!(graph.nodes.iter().all(|node| node.rect.is_finite()));
    }

    #[test]
    #[should_panic(expected = "link 0 joins nodes 0 and 2, but there are 2 nodes")]
    fn a_link_to_a_missing_node_panics() {
        let _ = Sankey::new((100.0, 100.0)).graph(2, [(0, 2, 1.0)]);
    }
}
