//! After d3-hierarchy's `partition.js`.

use kurbo::{Rect, Size};

use super::Hierarchy;
use super::treemap::{Tiles, inset, rounded};

/// Gives each depth of a hierarchy a band, and each node a share of its
/// parent's width in proportion to its value: an icicle diagram.
///
/// Read x as an angle and y as a radius for a sunburst.
///
/// Give the nodes values with [`Hierarchy::sum`] or [`Hierarchy::count`]
/// first.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::{Hierarchy, Partition};
/// use gpui_vis_layout::kurbo::Rect;
///
/// let hierarchy = Hierarchy::new(0.0, |&size| if size == 0.0 { vec![3.0, 1.0] } else { vec![] })
///     .sum(|&size| size);
/// let rects = Partition::new((400.0, 100.0)).rects(&hierarchy);
/// assert_eq!(rects[0], Rect::new(0.0, 0.0, 400.0, 50.0));
/// assert_eq!(rects[1], Rect::new(0.0, 50.0, 300.0, 100.0));
/// assert_eq!(rects[2], Rect::new(300.0, 50.0, 400.0, 100.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Partition {
    size: Size,
    padding: f64,
    rounded: bool,
}

impl Partition {
    /// Creates a partition that fills `size`, without padding. The root
    /// spans the top band.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Partition};
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number).count();
    /// let rects = Partition::new((300.0, 90.0)).rects(&hierarchy);
    /// assert_eq!((rects[0].width(), rects[0].height()), (300.0, 30.0));
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            padding: 0.0,
            rounded: false,
        }
    }

    /// Sets the gap between neighbors. It is taken from the right and bottom
    /// of each rectangle, and the root also keeps it from the left and top.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Partition};
    /// use gpui_vis_layout::kurbo::Rect;
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number).count();
    /// let rects = Partition::new((100.0, 100.0)).padding(4.0).rects(&hierarchy);
    /// assert_eq!(rects[0], Rect::new(4.0, 4.0, 96.0, 46.0));
    /// assert_eq!(rects[1], Rect::new(4.0, 50.0, 96.0, 96.0));
    /// ```
    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = padding;
        self
    }

    /// Rounds every edge to a whole number.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Partition};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| if number == 3 { 0..3 } else { 0..0 }).count();
    /// let rects = Partition::new((100.0, 10.0)).rounded().rects(&hierarchy);
    /// assert_eq!((rects[1].x1, rects[2].x1), (33.0, 67.0));
    /// ```
    pub fn rounded(mut self) -> Self {
        self.rounded = true;
        self
    }

    /// Returns the rectangle of each node, indexed by [`Node::index`].
    ///
    /// [`Node::index`]: super::Node::index
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Partition};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number).count();
    /// let rects = Partition::new((400.0, 400.0)).rects(&hierarchy);
    /// for node in hierarchy.nodes() {
    ///     assert_eq!(rects[node.index()].y0, 100.0 * node.depth() as f64);
    /// }
    /// ```
    pub fn rects<T>(&self, hierarchy: &Hierarchy<T>) -> Vec<Rect> {
        let values = hierarchy.values();
        let mut tiles = Tiles {
            values: &values,
            rects: vec![Rect::ZERO; values.len()],
        };
        let Size { width, height } = self.size;
        let bands = (hierarchy.entries[0].height + 1) as f64;
        tiles.rects[0] = Rect::new(self.padding, self.padding, width, height / bands);
        for (node, entry) in hierarchy.entries.iter().enumerate() {
            let rect = tiles.rects[node];
            if !entry.children.is_empty() {
                let band = Rect::new(
                    rect.x0,
                    height * (entry.depth + 1) as f64 / bands,
                    rect.x1,
                    height * (entry.depth + 2) as f64 / bands,
                );
                tiles.dice(entry.children.clone(), entry.value, band);
            }
            tiles.rects[node] = inset(rect, 0.0, 0.0, self.padding, self.padding);
        }
        if self.rounded {
            for rect in &mut tiles.rects {
                *rect = rounded(*rect);
            }
        }
        tiles.rects
    }
}
