//! Trees of data and the layouts that place them.
//!
//! Build a [`Hierarchy`] from nested data, then hand it to a layout. Each
//! layout returns one shape per node, indexed by [`Node::index`].
//!
//! After d3-hierarchy's `hierarchy/`.

use std::cmp::Ordering;
use std::fmt;
use std::ops::Range;

mod cluster;
mod pack;
mod partition;
mod tree;
mod treemap;

pub use cluster::Cluster;
pub use pack::{Pack, enclose, pack_siblings};
pub use partition::Partition;
pub use tree::Tree;
pub use treemap::{Tile, Treemap};

/// A tree of data, with a value, a depth and a height for each node.
///
/// The nodes are numbered in breadth-first order: the root is 0, then come
/// its children, then theirs. A layout returns its shapes in that order.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::Hierarchy;
///
/// struct Folder {
///     size: f64,
///     folders: Vec<Folder>,
/// }
///
/// let disk = Folder {
///     size: 1.0,
///     folders: vec![
///         Folder { size: 2.0, folders: vec![] },
///         Folder { size: 4.0, folders: vec![] },
///     ],
/// };
/// let hierarchy = Hierarchy::new(&disk, |folder| &folder.folders).sum(|folder| folder.size);
/// assert_eq!(hierarchy.root().value(), 7.0);
/// assert_eq!(hierarchy.root().height(), 1);
/// ```
#[derive(Clone, Debug)]
pub struct Hierarchy<T> {
    entries: Vec<Entry<T>>,
}

#[derive(Clone, Debug)]
struct Entry<T> {
    data: T,
    value: f64,
    depth: usize,
    height: usize,
    parent: Option<usize>,
    children: Range<usize>,
}

/// One node of a [`Hierarchy`].
///
/// A node is a cheap handle. Two nodes are equal when they are the same node
/// of the same hierarchy.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::Hierarchy;
///
/// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
/// let last = hierarchy.root().children().last().unwrap();
/// assert_eq!(*last.data(), 2);
/// assert_eq!(last.parent(), Some(hierarchy.root()));
/// ```
pub struct Node<'a, T> {
    hierarchy: &'a Hierarchy<T>,
    index: usize,
}

impl<T> Hierarchy<T> {
    /// Builds a hierarchy from its root datum. `children` returns the data
    /// under a datum.
    ///
    /// Every node starts with a value of zero. [`sum`](Self::sum) and
    /// [`count`](Self::count) set the values.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new("ab", |&word| match word {
    ///     "ab" => vec!["a", "b"],
    ///     _ => vec![],
    /// });
    /// let words: Vec<&str> = hierarchy.nodes().map(|node| *node.data()).collect();
    /// assert_eq!(words, ["ab", "a", "b"]);
    /// ```
    #[expect(
        clippy::missing_panics_doc,
        reason = "every node but the root is pushed with a parent"
    )]
    pub fn new<I>(root: T, mut children: impl FnMut(&T) -> I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        let entry = |data, parent, depth| Entry {
            data,
            value: 0.0,
            depth,
            height: 0,
            parent,
            children: 0..0,
        };
        let mut entries = vec![entry(root, None, 0)];
        let mut at = 0;
        while at < entries.len() {
            let first = entries.len();
            let depth = entries[at].depth + 1;
            let below = children(&entries[at].data);
            entries.extend(below.into_iter().map(|data| entry(data, Some(at), depth)));
            entries[at].children = first..entries.len();
            at += 1;
        }
        for index in (1..entries.len()).rev() {
            let (height, parent) = (entries[index].height, entries[index].parent);
            let parent = &mut entries[parent.expect("only the root has no parent")];
            parent.height = parent.height.max(height + 1);
        }
        Self { entries }
    }

    /// Sets each node's value to `value` of its datum plus the values of its
    /// children. A NaN from `value` counts as zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2.0, |&size| if size > 1.0 { vec![0.5, 0.25] } else { vec![] })
    ///     .sum(|&size| size);
    /// assert_eq!(hierarchy.root().value(), 2.75);
    /// ```
    pub fn sum(mut self, mut value: impl FnMut(&T) -> f64) -> Self {
        for index in (0..self.entries.len()).rev() {
            let mut sum = value(&self.entries[index].data);
            if sum.is_nan() {
                sum = 0.0;
            }
            for child in self.entries[index].children.clone().rev() {
                sum += self.entries[child].value;
            }
            self.entries[index].value = sum;
        }
        self
    }

    /// Sets each node's value to the number of leaves at or under it.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number).count();
    /// assert_eq!(hierarchy.root().value(), 2.0);
    /// ```
    pub fn count(mut self) -> Self {
        for index in (0..self.entries.len()).rev() {
            let children = self.entries[index].children.clone();
            self.entries[index].value = if children.is_empty() {
                1.0
            } else {
                children.rev().map(|child| self.entries[child].value).sum()
            };
        }
        self
    }

    /// Orders the children of every node with `compare`. Children that
    /// compare equal keep their order.
    ///
    /// Sorting renumbers the nodes, so sort before a layout.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(0.0, |&size| if size == 0.0 { vec![1.0, 3.0, 2.0] } else { vec![] })
    ///     .sum(|&size| size)
    ///     .sort(|a, b| b.value().total_cmp(&a.value()));
    /// let values: Vec<f64> = hierarchy.root().children().map(|node| node.value()).collect();
    /// assert_eq!(values, [3.0, 2.0, 1.0]);
    /// ```
    #[expect(
        clippy::missing_panics_doc,
        reason = "the new order holds each node once"
    )]
    pub fn sort(self, mut compare: impl FnMut(Node<'_, T>, Node<'_, T>) -> Ordering) -> Self {
        let mut order = vec![0];
        let mut ranges = Vec::with_capacity(self.entries.len());
        while ranges.len() < order.len() {
            let mut children: Vec<usize> =
                self.entries[order[ranges.len()]].children.clone().collect();
            children.sort_by(|&a, &b| compare(self.node(a), self.node(b)));
            ranges.push(order.len()..order.len() + children.len());
            order.extend(children);
        }
        let mut position = vec![0; order.len()];
        for (new, &old) in order.iter().enumerate() {
            position[old] = new;
        }
        let mut entries: Vec<Option<Entry<T>>> = self.entries.into_iter().map(Some).collect();
        let entries = order
            .iter()
            .zip(ranges)
            .map(|(&old, children)| {
                let entry = entries[old].take().expect("each node is moved once");
                Entry {
                    parent: entry.parent.map(|parent| position[parent]),
                    children,
                    ..entry
                }
            })
            .collect();
        Self { entries }
    }

    /// Returns the root node.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number);
    /// assert_eq!(hierarchy.root().index(), 0);
    /// assert_eq!(hierarchy.root().parent(), None);
    /// ```
    pub fn root(&self) -> Node<'_, T> {
        self.node(0)
    }

    /// Returns the node with the given index.
    ///
    /// # Panics
    ///
    /// Panics if the hierarchy has no node with that index.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// assert_eq!(*hierarchy.node(2).data(), 1);
    /// ```
    pub fn node(&self, index: usize) -> Node<'_, T> {
        assert!(index < self.entries.len(), "no node {index}");
        Node {
            hierarchy: self,
            index,
        }
    }

    /// Returns every node in breadth-first order, which is index order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let depths: Vec<usize> = hierarchy.nodes().map(|node| node.depth()).collect();
    /// assert_eq!(depths, [0, 1, 1, 2]);
    /// ```
    pub fn nodes(&self) -> impl DoubleEndedIterator<Item = Node<'_, T>> + ExactSizeIterator {
        (0..self.entries.len()).map(|index| self.node(index))
    }

    /// Returns each node's value, in index order.
    fn values(&self) -> Vec<f64> {
        self.entries.iter().map(|entry| entry.value).collect()
    }

    /// Returns the gap two neighbors in a row keep: 1 for siblings and 2 for
    /// cousins, as d3's default separation.
    fn separation(&self, a: usize, b: usize) -> f64 {
        if self.entries[a].parent == self.entries[b].parent {
            1.0
        } else {
            2.0
        }
    }
}

impl<'a, T> Node<'a, T> {
    fn entry(self) -> &'a Entry<T> {
        &self.hierarchy.entries[self.index]
    }

    /// Returns the node's position in breadth-first order. A layout's result
    /// holds this node's shape at this index.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let indexes: Vec<usize> = hierarchy.root().children().map(|node| node.index()).collect();
    /// assert_eq!(indexes, [1, 2]);
    /// ```
    pub fn index(self) -> usize {
        self.index
    }

    /// Returns the node's datum.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new("root", |_| []);
    /// assert_eq!(*hierarchy.root().data(), "root");
    /// ```
    pub fn data(self) -> &'a T {
        &self.entry().data
    }

    /// Returns the value that [`Hierarchy::sum`] or [`Hierarchy::count`] gave
    /// the node, or zero before either ran.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// assert_eq!(hierarchy.root().value(), 0.0);
    /// assert_eq!(hierarchy.count().root().value(), 4.0);
    /// ```
    pub fn value(self) -> f64 {
        self.entry().value
    }

    /// Returns the number of steps up to the root.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// assert_eq!(hierarchy.root().depth(), 0);
    /// assert_eq!(hierarchy.node(3).depth(), 2);
    /// ```
    pub fn depth(self) -> usize {
        self.entry().depth
    }

    /// Returns the number of steps down to the deepest leaf under the node.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// assert_eq!(hierarchy.root().height(), 2);
    /// assert_eq!(hierarchy.node(3).height(), 0);
    /// ```
    pub fn height(self) -> usize {
        self.entry().height
    }

    /// Returns the node above, or `None` for the root.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number);
    /// assert_eq!(hierarchy.node(1).parent(), Some(hierarchy.root()));
    /// ```
    pub fn parent(self) -> Option<Self> {
        let index = self.entry().parent?;
        Some(Self { index, ..self })
    }

    /// Returns the nodes directly under this one, in order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// assert_eq!(hierarchy.root().children().len(), 3);
    /// assert_eq!(hierarchy.node(1).children().len(), 0);
    /// ```
    pub fn children(self) -> impl DoubleEndedIterator<Item = Self> + ExactSizeIterator {
        self.entry()
            .children
            .clone()
            .map(move |index| Self { index, ..self })
    }

    /// Returns this node, then its parent, and so on up to the root.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let indexes: Vec<usize> = hierarchy.node(3).ancestors().map(|node| node.index()).collect();
    /// assert_eq!(indexes, [3, 2, 0]);
    /// ```
    pub fn ancestors(self) -> impl Iterator<Item = Self> {
        std::iter::successors(Some(self), |node| node.parent())
    }

    /// Returns this node and every node under it, level by level.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// let data: Vec<u32> = hierarchy.node(3).descendants().map(|node| *node.data()).collect();
    /// assert_eq!(data, [2, 0, 1, 0]);
    /// ```
    pub fn descendants(self) -> impl Iterator<Item = Self> {
        let entries = &self.hierarchy.entries;
        // The children of neighbors are neighbors, so each level is one range.
        std::iter::successors(Some(self.index..self.index + 1), move |level| {
            let below = entries[level.start].children.start..entries[level.end - 1].children.end;
            (!below.is_empty()).then_some(below)
        })
        .flatten()
        .map(move |index| Self { index, ..self })
    }

    /// Returns this node and every node under it, each parent before its
    /// children.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// let data: Vec<u32> = hierarchy.root().preorder().map(|node| *node.data()).collect();
    /// assert_eq!(data, [3, 0, 1, 0, 2, 0, 1, 0]);
    /// ```
    pub fn preorder(self) -> impl Iterator<Item = Self> {
        let mut waiting = vec![self.index];
        std::iter::from_fn(move || {
            let index = waiting.pop()?;
            waiting.extend(self.hierarchy.entries[index].children.clone().rev());
            Some(Self { index, ..self })
        })
    }

    /// Returns this node and every node under it, each parent after its
    /// children.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// let data: Vec<u32> = hierarchy.root().postorder().map(|node| *node.data()).collect();
    /// assert_eq!(data, [0, 0, 1, 0, 0, 1, 2, 3]);
    /// ```
    pub fn postorder(self) -> impl Iterator<Item = Self> {
        let (mut waiting, mut reversed) = (vec![self.index], Vec::new());
        while let Some(index) = waiting.pop() {
            reversed.push(index);
            waiting.extend(self.hierarchy.entries[index].children.clone());
        }
        reversed
            .into_iter()
            .rev()
            .map(move |index| Self { index, ..self })
    }

    /// Returns the nodes without children at or under this one, from first
    /// to last.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let indexes: Vec<usize> = hierarchy.root().leaves().map(|node| node.index()).collect();
    /// assert_eq!(indexes, [1, 3]);
    /// ```
    pub fn leaves(self) -> impl Iterator<Item = Self> {
        self.preorder()
            .filter(|node| node.entry().children.is_empty())
    }

    /// Returns a `(parent, child)` pair for each node under this one.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let links: Vec<(usize, usize)> = hierarchy
    ///     .root()
    ///     .links()
    ///     .map(|(parent, child)| (parent.index(), child.index()))
    ///     .collect();
    /// assert_eq!(links, [(0, 1), (0, 2), (2, 3)]);
    /// ```
    pub fn links(self) -> impl Iterator<Item = (Self, Self)> {
        self.descendants()
            .skip(1)
            .filter_map(|node| Some((node.parent()?, node)))
    }

    /// Returns the shortest walk from this node to `to`: up to their nearest
    /// shared ancestor, then down. Both nodes must be of one hierarchy.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Hierarchy;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let walk = hierarchy.node(1).path(hierarchy.node(3));
    /// let indexes: Vec<usize> = walk.iter().map(|node| node.index()).collect();
    /// assert_eq!(indexes, [1, 0, 2, 3]);
    /// ```
    pub fn path(self, to: Self) -> Vec<Self> {
        let mut up: Vec<Self> = self.ancestors().collect();
        let mut down: Vec<Self> = to.ancestors().collect();
        let mut shared = None;
        while let (Some(a), Some(b)) = (up.last(), down.last())
            && a == b
        {
            shared = up.pop();
            down.pop();
        }
        up.extend(shared);
        up.extend(down.into_iter().rev());
        up
    }
}

impl<T> Clone for Node<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Node<'_, T> {}

impl<T> PartialEq for Node<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.hierarchy, other.hierarchy) && self.index == other.index
    }
}

impl<T> Eq for Node<'_, T> {}

impl<T> fmt::Debug for Node<'_, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Node").field(&self.index).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Hierarchy<&'static str> {
        Hierarchy::new("", |&word| match word {
            "" => vec!["b", "a"],
            "b" => vec!["bz", "by"],
            "a" => vec!["ax"],
            _ => vec![],
        })
    }

    #[test]
    fn sort_keeps_each_node_with_its_parent_and_children() {
        let sorted = words().count().sort(|a, b| a.data().cmp(b.data()));
        let data: Vec<&str> = sorted.nodes().map(|node| *node.data()).collect();
        assert_eq!(data, ["", "a", "b", "ax", "by", "bz"]);
        for node in sorted.nodes().skip(1) {
            let parent = node.parent().expect("a parent");
            assert!(node.data().starts_with(parent.data()));
            assert!(parent.children().any(|child| child == node));
        }
        let values: Vec<f64> = sorted.nodes().map(|node| node.value()).collect();
        assert_eq!(values, [3.0, 1.0, 2.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn descendants_of_an_inner_node_stop_at_its_subtree() {
        let hierarchy = words();
        let data: Vec<&str> = hierarchy
            .node(1)
            .descendants()
            .map(|node| *node.data())
            .collect();
        assert_eq!(data, ["b", "bz", "by"]);
        let leaf: Vec<usize> = hierarchy.node(5).descendants().map(Node::index).collect();
        assert_eq!(leaf, [5]);
    }

    #[test]
    fn path_to_itself_and_to_an_ancestor() {
        let hierarchy = words();
        let indexes = |from: usize, to: usize| -> Vec<usize> {
            let walk = hierarchy.node(from).path(hierarchy.node(to));
            walk.into_iter().map(Node::index).collect()
        };
        assert_eq!(indexes(3, 3), [3]);
        assert_eq!(indexes(3, 0), [3, 1, 0]);
        assert_eq!(indexes(0, 5), [0, 2, 5]);
        assert_eq!(indexes(4, 5), [4, 1, 0, 2, 5]);
    }
}
