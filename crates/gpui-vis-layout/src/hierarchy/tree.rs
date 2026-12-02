//! After d3-hierarchy's `tree.js`, the tidy tree of Buchheim, Jünger and Leipert.

use kurbo::{Point, Size};

use super::Hierarchy;

/// Places the nodes of a hierarchy as a tidy tree: each depth on its own
/// row, each parent centered over its children.
///
/// x runs across the rows and y grows with depth. Swap them for a tree that
/// grows sideways.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::{Hierarchy, Tree};
/// use gpui_vis_layout::kurbo::Point;
///
/// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
/// let points = Tree::new((300.0, 100.0)).points(&hierarchy);
/// assert_eq!(points[0], Point::new(150.0, 0.0));
/// assert_eq!(points[3], Point::new(225.0, 100.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    size: Size,
    fitted: bool,
}

/// The working state of one node. d3's single letters are spelled out.
#[derive(Clone, Copy)]
struct Walk {
    ancestor: usize,
    prelim: f64,
    modifier: f64,
    change: f64,
    shift: f64,
    thread: Option<usize>,
}

struct Walker<'a, T> {
    hierarchy: &'a Hierarchy<T>,
    walks: Vec<Walk>,
    /// One per parent. The last slot belongs to the stand-in above the root.
    default_ancestors: Vec<Option<usize>>,
}

impl Tree {
    /// Creates a tree that fills `size`. The root sits on the top edge and
    /// the deepest nodes on the bottom edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tree};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// let points = Tree::new((400.0, 300.0)).points(&hierarchy);
    /// assert!(points.iter().all(|point| (0.0..=400.0).contains(&point.x)));
    /// assert_eq!(points.last().unwrap().y, 300.0);
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            fitted: true,
        }
    }

    /// Creates a tree with the root at the origin. Siblings are one
    /// `size.width` apart and each depth is one `size.height` further down.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tree};
    /// use gpui_vis_layout::kurbo::Point;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let points = Tree::node_size((20.0, 50.0)).points(&hierarchy);
    /// assert_eq!(points[0], Point::new(0.0, 0.0));
    /// assert_eq!(points[1], Point::new(-10.0, 50.0));
    /// assert_eq!(points[2], Point::new(10.0, 50.0));
    /// ```
    pub fn node_size(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            fitted: false,
        }
    }

    /// Returns the position of each node, indexed by [`Node::index`].
    ///
    /// [`Node::index`]: super::Node::index
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tree};
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let points = Tree::new((300.0, 100.0)).points(&hierarchy);
    /// for (parent, child) in hierarchy.root().links() {
    ///     assert_eq!(points[child.index()].y - points[parent.index()].y, 50.0);
    /// }
    /// ```
    pub fn points<T>(&self, hierarchy: &Hierarchy<T>) -> Vec<Point> {
        let entries = &hierarchy.entries;
        let mut walker = Walker::new(hierarchy);
        for node in hierarchy.root().postorder() {
            walker.first_walk(node.index());
        }
        let mut xs = walker.second_walk();
        let Size { width, height } = self.size;
        if !self.fitted {
            return std::iter::zip(xs, entries)
                .map(|(x, entry)| Point::new(x * width, entry.depth as f64 * height))
                .collect();
        }
        let (mut left, mut right, mut bottom) = (0, 0, 0);
        for node in hierarchy.root().preorder().map(|node| node.index()) {
            if xs[node] < xs[left] {
                left = node;
            }
            if xs[node] > xs[right] {
                right = node;
            }
            if entries[node].depth > entries[bottom].depth {
                bottom = node;
            }
        }
        let side = if left == right {
            1.0
        } else {
            hierarchy.separation(left, right) / 2.0
        };
        let shift = side - xs[left];
        let across = width / (xs[right] + side + shift);
        let down = height / entries[bottom].depth.max(1) as f64;
        for x in &mut xs {
            *x = (*x + shift) * across;
        }
        std::iter::zip(xs, entries)
            .map(|(x, entry)| Point::new(x, entry.depth as f64 * down))
            .collect()
    }
}

impl<'a, T> Walker<'a, T> {
    fn new(hierarchy: &'a Hierarchy<T>) -> Self {
        let count = hierarchy.entries.len();
        let walk = |ancestor| Walk {
            ancestor,
            prelim: 0.0,
            modifier: 0.0,
            change: 0.0,
            shift: 0.0,
            thread: None,
        };
        Self {
            hierarchy,
            walks: (0..count).map(walk).collect(),
            default_ancestors: vec![None; count + 1],
        }
    }

    /// Returns the next node down the left contour of `node`'s subtree.
    fn next_left(&self, node: usize) -> Option<usize> {
        let children = &self.hierarchy.entries[node].children;
        if children.is_empty() {
            self.walks[node].thread
        } else {
            Some(children.start)
        }
    }

    /// Returns the next node down the right contour of `node`'s subtree.
    fn next_right(&self, node: usize) -> Option<usize> {
        let children = &self.hierarchy.entries[node].children;
        if children.is_empty() {
            self.walks[node].thread
        } else {
            Some(children.end - 1)
        }
    }

    /// Shifts the subtree of `right` and prepares the shifts of the smaller
    /// subtrees between `left` and `right`. Both are siblings.
    fn move_subtree(&mut self, left: usize, right: usize, shift: f64) {
        let change = shift / (right - left) as f64;
        self.walks[right].change -= change;
        self.walks[right].shift += shift;
        self.walks[left].change += change;
        self.walks[right].prelim += shift;
        self.walks[right].modifier += shift;
    }

    fn execute_shifts(&mut self, node: usize) {
        let (mut shift, mut change) = (0.0, 0.0);
        for child in self.hierarchy.entries[node].children.clone().rev() {
            let walk = &mut self.walks[child];
            walk.prelim += shift;
            walk.modifier += shift;
            change += walk.change;
            shift += walk.shift + change;
        }
    }

    /// Sets `node`'s preliminary x. Its children and left siblings come first.
    fn first_walk(&mut self, node: usize) {
        let entries = &self.hierarchy.entries;
        let (parent, siblings) = match entries[node].parent {
            Some(parent) => (parent, entries[parent].children.clone()),
            None => (entries.len(), 0..1),
        };
        let left_sibling = (node > siblings.start).then(|| node - 1);
        let children = entries[node].children.clone();
        if !children.is_empty() {
            self.execute_shifts(node);
            let midpoint =
                (self.walks[children.start].prelim + self.walks[children.end - 1].prelim) / 2.0;
            if let Some(sibling) = left_sibling {
                self.walks[node].prelim =
                    self.walks[sibling].prelim + self.hierarchy.separation(node, sibling);
                self.walks[node].modifier = self.walks[node].prelim - midpoint;
            } else {
                self.walks[node].prelim = midpoint;
            }
        } else if let Some(sibling) = left_sibling {
            self.walks[node].prelim =
                self.walks[sibling].prelim + self.hierarchy.separation(node, sibling);
        }
        let ancestor = self.default_ancestors[parent].unwrap_or(siblings.start);
        self.default_ancestors[parent] = Some(self.apportion(node, left_sibling, ancestor));
    }

    /// Returns each node's x, the preliminary one plus the modifiers above it.
    fn second_walk(mut self) -> Vec<f64> {
        let above_root = -self.walks[0].prelim;
        (0..self.walks.len())
            .map(|node| {
                let above = match self.hierarchy.entries[node].parent {
                    Some(parent) => self.walks[parent].modifier,
                    None => above_root,
                };
                self.walks[node].modifier += above;
                self.walks[node].prelim + above
            })
            .collect()
    }

    /// Moves `node`'s subtree clear of the subtrees to its left and returns
    /// the default ancestor for the next sibling.
    ///
    /// The four cursors walk the contours that face each other, `inner`, and
    /// the two that face away, `outer`, each with the sum of the modifiers
    /// above it.
    fn apportion(
        &mut self,
        node: usize,
        left_sibling: Option<usize>,
        mut ancestor: usize,
    ) -> usize {
        let Some(sibling) = left_sibling else {
            return ancestor;
        };
        let entries = &self.hierarchy.entries;
        let parent = entries[node].parent;
        let first_sibling = entries[parent.expect("the root has no sibling")]
            .children
            .start;
        let (mut inner_right, mut outer_right) = (Some(node), node);
        let (mut inner_left, mut outer_left) = (Some(sibling), first_sibling);
        let mut sum_inner_right = self.walks[node].modifier;
        let mut sum_outer_right = self.walks[node].modifier;
        let mut sum_inner_left = self.walks[sibling].modifier;
        let mut sum_outer_left = self.walks[first_sibling].modifier;
        loop {
            inner_left = inner_left.and_then(|left| self.next_right(left));
            inner_right = inner_right.and_then(|right| self.next_left(right));
            let (Some(left), Some(right)) = (inner_left, inner_right) else {
                break;
            };
            outer_left = self
                .next_left(outer_left)
                .expect("an outer contour is as deep as the inner one");
            outer_right = self
                .next_right(outer_right)
                .expect("an outer contour is as deep as the inner one");
            self.walks[outer_right].ancestor = node;
            let shift = self.walks[left].prelim + sum_inner_left
                - self.walks[right].prelim
                - sum_inner_right
                + self.hierarchy.separation(left, right);
            if shift > 0.0 {
                let left_ancestor = self.walks[left].ancestor;
                let from = if entries[left_ancestor].parent == parent {
                    left_ancestor
                } else {
                    ancestor
                };
                self.move_subtree(from, node, shift);
                sum_inner_right += shift;
                sum_outer_right += shift;
            }
            sum_inner_left += self.walks[left].modifier;
            sum_inner_right += self.walks[right].modifier;
            sum_outer_left += self.walks[outer_left].modifier;
            sum_outer_right += self.walks[outer_right].modifier;
        }
        if let Some(left) = inner_left
            && self.next_right(outer_right).is_none()
        {
            self.walks[outer_right].thread = Some(left);
            self.walks[outer_right].modifier += sum_inner_left - sum_outer_right;
        }
        if let Some(right) = inner_right
            && self.next_left(outer_left).is_none()
        {
            self.walks[outer_left].thread = Some(right);
            self.walks[outer_left].modifier += sum_inner_right - sum_outer_left;
            ancestor = node;
        }
        ancestor
    }
}
