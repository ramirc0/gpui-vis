//! After d3-hierarchy's `cluster.js`.

use kurbo::{Point, Size};

use super::Hierarchy;

/// Places the nodes of a hierarchy as a dendrogram: every leaf on the last
/// row, each parent centered over its children.
///
/// x runs across the leaves and y grows toward them. Swap them for a
/// dendrogram that grows sideways.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::{Cluster, Hierarchy};
/// use gpui_vis_layout::kurbo::Point;
///
/// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
/// let points = Cluster::new((300.0, 100.0)).points(&hierarchy);
/// assert_eq!(points[0], Point::new(150.0, 0.0));
/// assert_eq!(points[1], Point::new(75.0, 100.0));
/// assert_eq!(points[3], Point::new(225.0, 100.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cluster {
    size: Size,
    fitted: bool,
}

impl Cluster {
    /// Creates a dendrogram that fills `size`. The root sits on the top edge
    /// and the leaves on the bottom edge.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Cluster, Hierarchy};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// let points = Cluster::new((400.0, 300.0)).points(&hierarchy);
    /// for leaf in hierarchy.root().leaves() {
    ///     assert_eq!(points[leaf.index()].y, 300.0);
    /// }
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            fitted: true,
        }
    }

    /// Creates a dendrogram with the root at the origin. Sibling leaves are
    /// one `size.width` apart. A node sits one `size.height` above its
    /// highest child.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Cluster, Hierarchy};
    /// use gpui_vis_layout::kurbo::Point;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number);
    /// let points = Cluster::node_size((20.0, 50.0)).points(&hierarchy);
    /// assert_eq!(points[0], Point::new(0.0, 0.0));
    /// assert_eq!(points[1], Point::new(-20.0, 100.0));
    /// assert_eq!(points[2], Point::new(20.0, 50.0));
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
    /// use gpui_vis_layout::hierarchy::{Cluster, Hierarchy};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number);
    /// let points = Cluster::new((300.0, 100.0)).points(&hierarchy);
    /// assert_eq!(points.len(), hierarchy.nodes().len());
    /// assert_eq!(points[0].y, 0.0);
    /// ```
    pub fn points<T>(&self, hierarchy: &Hierarchy<T>) -> Vec<Point> {
        let entries = &hierarchy.entries;
        // Until the last step, y counts the rows above the leaves.
        let mut points = vec![Point::ZERO; entries.len()];
        let mut previous_leaf = None;
        let mut x = 0.0;
        for node in hierarchy.root().postorder().map(|node| node.index()) {
            let children = entries[node].children.clone();
            if children.is_empty() {
                if let Some(previous) = previous_leaf {
                    x += hierarchy.separation(node, previous);
                }
                points[node] = Point::new(x, 0.0);
                previous_leaf = Some(node);
            } else {
                let below = &points[children];
                let sum = below.iter().fold(0.0, |sum, point| sum + point.x);
                let highest = below
                    .iter()
                    .fold(0.0, |highest, point| point.y.max(highest));
                points[node] = Point::new(sum / below.len() as f64, 1.0 + highest);
            }
        }
        let root = points[0];
        let Size { width, height } = self.size;
        if !self.fitted {
            for point in &mut points {
                *point = Point::new((point.x - root.x) * width, (root.y - point.y) * height);
            }
            return points;
        }
        let (mut left, mut right) = (0, 0);
        while !entries[left].children.is_empty() {
            left = entries[left].children.start;
        }
        while !entries[right].children.is_empty() {
            right = entries[right].children.end - 1;
        }
        let start = points[left].x - hierarchy.separation(left, right) / 2.0;
        let end = points[right].x + hierarchy.separation(right, left) / 2.0;
        for point in &mut points {
            let rows_up = if root.y == 0.0 { 1.0 } else { point.y / root.y };
            *point = Point::new(
                (point.x - start) / (end - start) * width,
                (1.0 - rows_up) * height,
            );
        }
        points
    }
}
