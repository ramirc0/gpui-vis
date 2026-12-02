//! After d3-hierarchy's `pack/index.js`, `lcg.js` and `array.js`.

use kurbo::{Circle, Point, Size};

use super::Hierarchy;

mod enclose;
mod siblings;

pub use enclose::enclose;
pub use siblings::pack_siblings;

/// Draws each node of a hierarchy as a circle that holds the circles of its
/// children. A leaf's area is in proportion to its value.
///
/// Give the nodes values with [`Hierarchy::sum`] or [`Hierarchy::count`]
/// first. The result is the same on every run.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::{Hierarchy, Pack};
/// use gpui_vis_layout::kurbo::Circle;
///
/// let hierarchy = Hierarchy::new(2_u32, |&number| if number == 2 { 0..2 } else { 0..0 }).count();
/// let circles = Pack::new((200.0, 100.0)).circles(&hierarchy);
/// assert_eq!(circles[0], Circle::new((100.0, 50.0), 50.0));
/// assert_eq!(circles[1], Circle::new((75.0, 50.0), 25.0));
/// assert_eq!(circles[2], Circle::new((125.0, 50.0), 25.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pack {
    size: Size,
    padding: f64,
}

impl Pack {
    /// Creates a packing whose root circle is centered in `size` and touches
    /// its nearer sides.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Pack};
    /// use gpui_vis_layout::kurbo::Point;
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number).count();
    /// let circles = Pack::new((300.0, 200.0)).circles(&hierarchy);
    /// assert_eq!(circles[0].center, Point::new(150.0, 100.0));
    /// assert!((circles[0].radius - 100.0).abs() < 1e-9);
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            padding: 0.0,
        }
    }

    /// Sets the gap between sibling circles, and between a circle and its
    /// children. The gap drawn is close to `padding` but not equal to it,
    /// because the padding changes the scale of the whole packing.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Pack};
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| if number == 2 { 0..2 } else { 0..0 }).count();
    /// let circles = Pack::new((100.0, 100.0)).padding(10.0).circles(&hierarchy);
    /// let gap = circles[2].center.x - circles[1].center.x - circles[1].radius - circles[2].radius;
    /// assert!(gap > 7.0 && gap < 10.0);
    /// ```
    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = padding;
        self
    }

    /// Returns the circle of each node, indexed by [`Node::index`].
    ///
    /// A value that is negative or not finite gives a leaf a radius of zero.
    ///
    /// [`Node::index`]: super::Node::index
    ///
    /// # Panics
    ///
    /// Panics if rounding error keeps the packing from finding the circle
    /// around a group of siblings. d3 throws there.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Pack};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number).count();
    /// let circles = Pack::new((300.0, 300.0)).circles(&hierarchy);
    /// for (parent, child) in hierarchy.root().links() {
    ///     let (outer, inner) = (circles[parent.index()], circles[child.index()]);
    ///     assert!((inner.center - outer.center).hypot() + inner.radius <= outer.radius + 1e-9);
    /// }
    /// ```
    pub fn circles<T>(&self, hierarchy: &Hierarchy<T>) -> Vec<Circle> {
        let entries = &hierarchy.entries;
        let mut random = Lcg::new();
        // A circle is placed about its parent's center until the last step.
        let mut circles: Vec<Circle> = entries
            .iter()
            .map(|entry| {
                let radius = entry.value.sqrt();
                Circle::new(Point::ZERO, if radius.is_finite() { radius } else { 0.0 })
            })
            .collect();
        let postorder: Vec<usize> = hierarchy
            .root()
            .postorder()
            .map(|node| node.index())
            .collect();
        let mut pack_children = |circles: &mut [Circle], padding: f64| {
            for &node in &postorder {
                let children = entries[node].children.clone();
                if children.is_empty() {
                    continue;
                }
                let children = &mut circles[children];
                for child in &mut *children {
                    child.radius += padding;
                }
                let around = siblings::pack(children, &mut random);
                for child in &mut *children {
                    child.radius -= padding;
                }
                circles[node].radius = around + padding;
            }
        };
        let side = self.size.width.min(self.size.height);
        pack_children(&mut circles, 0.0);
        let padding = self.padding * circles[0].radius / side;
        pack_children(&mut circles, if padding.is_nan() { 0.0 } else { padding });
        let scale = side / (2.0 * circles[0].radius);
        circles[0].center = Point::new(self.size.width / 2.0, self.size.height / 2.0);
        for (node, entry) in entries.iter().enumerate() {
            circles[node].radius *= scale;
            if let Some(parent) = entry.parent {
                let offset = circles[node].center.to_vec2();
                circles[node].center = circles[parent].center + scale * offset;
            }
        }
        circles
    }
}

/// d3's linear congruential generator, which makes a packing repeatable.
struct Lcg(u64);

impl Lcg {
    const MULTIPLIER: u64 = 1_664_525;
    const INCREMENT: u64 = 1_013_904_223;
    const MODULUS: u64 = 1 << 32;

    fn new() -> Self {
        Self(1)
    }

    /// Returns the next number in `0.0..1.0`.
    fn next(&mut self) -> f64 {
        self.0 = (Self::MULTIPLIER * self.0 + Self::INCREMENT) % Self::MODULUS;
        self.0 as f64 / Self::MODULUS as f64
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        let mut left = items.len();
        while left > 0 {
            let pick = (self.next() * left as f64) as usize;
            left -= 1;
            items.swap(left, pick);
        }
    }
}
