//! After d3-hierarchy's `treemap/`.

use std::f64::consts::GOLDEN_RATIO;
use std::ops::Range;

use kurbo::{Rect, Size};

use super::Hierarchy;
use crate::javascript;

/// Divides a rectangle among the nodes of a hierarchy, each node's area in
/// proportion to its value.
///
/// Give the nodes values with [`Hierarchy::sum`] or [`Hierarchy::count`]
/// first.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
/// use gpui_vis_layout::kurbo::Rect;
///
/// let hierarchy = Hierarchy::new(0.0, |&size| if size == 0.0 { vec![3.0, 1.0] } else { vec![] })
///     .sum(|&size| size);
/// let rects = Treemap::new((400.0, 100.0)).rects(&hierarchy);
/// assert_eq!(rects[0], Rect::new(0.0, 0.0, 400.0, 100.0));
/// assert_eq!(rects[1], Rect::new(0.0, 0.0, 300.0, 100.0));
/// assert_eq!(rects[2], Rect::new(300.0, 0.0, 400.0, 100.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Treemap {
    size: Size,
    tile: Tile,
    rounded: bool,
    padding_inner: f64,
    padding_top: f64,
    padding_right: f64,
    padding_bottom: f64,
    padding_left: f64,
}

/// How a [`Treemap`] divides a node's rectangle among its children.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::{Hierarchy, Tile, Treemap};
///
/// let hierarchy = Hierarchy::new(0.0, |&size| if size == 0.0 { vec![1.0, 1.0] } else { vec![] })
///     .sum(|&size| size);
/// let rows = Treemap::new((100.0, 100.0)).tile(Tile::Slice).rects(&hierarchy);
/// assert_eq!((rows[1].width(), rows[1].height()), (100.0, 50.0));
/// let columns = Treemap::new((100.0, 100.0)).tile(Tile::Dice).rects(&hierarchy);
/// assert_eq!((columns[1].width(), columns[1].height()), (50.0, 100.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tile {
    /// Splits the children into two halves of about equal value, across the
    /// longer side, and repeats in each half.
    Binary,
    /// Places the children side by side, left to right.
    Dice,
    /// Stacks the children, top to bottom.
    Slice,
    /// [`Dice`](Self::Dice) at even depths and [`Slice`](Self::Slice) at odd
    /// ones.
    SliceDice,
    /// Fills rows whose rectangles come close to `ratio`, the longer side
    /// over the shorter. A ratio below 1 counts as 1.
    Squarify {
        /// The aspect ratio the rectangles aim for.
        ratio: f64,
    },
}

impl Tile {
    /// [`Squarify`](Self::Squarify) toward the golden ratio. It is d3's
    /// default and the default of a [`Treemap`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::Tile;
    ///
    /// assert!(matches!(Tile::GOLDEN, Tile::Squarify { ratio } if ratio > 1.618 && ratio < 1.619));
    /// ```
    pub const GOLDEN: Self = Self::Squarify {
        ratio: GOLDEN_RATIO,
    };

    /// Writes the rectangles of `children` into `rects`. `value` is their
    /// parent's and `depth` is its depth.
    fn lay(
        self,
        tiles: &mut Tiles<'_>,
        children: Range<usize>,
        value: f64,
        depth: usize,
        bounds: Rect,
    ) {
        match self {
            Self::Binary => tiles.halve(children, value, bounds),
            Self::Dice => tiles.dice(children, value, bounds),
            Self::Slice => tiles.slice(children, value, bounds),
            Self::SliceDice if depth % 2 == 1 => tiles.slice(children, value, bounds),
            Self::SliceDice => tiles.dice(children, value, bounds),
            Self::Squarify { ratio } => tiles.squarify(children, value, bounds, ratio.max(1.0)),
        }
    }
}

impl Treemap {
    /// Creates a treemap that fills `size`, squarified toward the golden
    /// ratio, without padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((300.0, 200.0)).rects(&hierarchy);
    /// assert_eq!((rects[0].width(), rects[0].height()), (300.0, 200.0));
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        Self {
            size: size.into(),
            tile: Tile::GOLDEN,
            rounded: false,
            padding_inner: 0.0,
            padding_top: 0.0,
            padding_right: 0.0,
            padding_bottom: 0.0,
            padding_left: 0.0,
        }
    }

    /// Sets how a node's rectangle is divided among its children.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tile, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((100.0, 60.0)).tile(Tile::Slice).rects(&hierarchy);
    /// assert_eq!(rects[1].height(), 30.0);
    /// ```
    pub fn tile(mut self, tile: Tile) -> Self {
        self.tile = tile;
        self
    }

    /// Rounds every edge to a whole number.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tile, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| if number == 3 { 0..3 } else { 0..0 }).count();
    /// let rects = Treemap::new((100.0, 10.0)).tile(Tile::Dice).rounded().rects(&hierarchy);
    /// assert_eq!((rects[1].x1, rects[2].x1), (33.0, 67.0));
    /// ```
    pub fn rounded(mut self) -> Self {
        self.rounded = true;
        self
    }

    /// Sets the inner and the outer padding.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tile, Treemap};
    /// use gpui_vis_layout::kurbo::Rect;
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| if number == 2 { 0..2 } else { 0..0 }).count();
    /// let rects = Treemap::new((100.0, 50.0)).tile(Tile::Dice).padding(10.0).rects(&hierarchy);
    /// assert_eq!(rects[1], Rect::new(10.0, 10.0, 45.0, 40.0));
    /// assert_eq!(rects[2], Rect::new(55.0, 10.0, 90.0, 40.0));
    /// ```
    pub fn padding(self, padding: f64) -> Self {
        self.padding_inner(padding).padding_outer(padding)
    }

    /// Sets the gap between siblings.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Tile, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(2_u32, |&number| if number == 2 { 0..2 } else { 0..0 }).count();
    /// let rects = Treemap::new((100.0, 50.0)).tile(Tile::Dice).padding_inner(10.0).rects(&hierarchy);
    /// assert_eq!((rects[1].x1, rects[2].x0), (45.0, 55.0));
    /// ```
    pub fn padding_inner(mut self, padding: f64) -> Self {
        self.padding_inner = padding;
        self
    }

    /// Sets the gap between a node's edges and its children, on all four
    /// sides.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    /// use gpui_vis_layout::kurbo::Rect;
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((100.0, 50.0)).padding_outer(5.0).rects(&hierarchy);
    /// assert_eq!(rects[1], Rect::new(5.0, 5.0, 95.0, 45.0));
    /// ```
    pub fn padding_outer(self, padding: f64) -> Self {
        self.padding_top(padding)
            .padding_right(padding)
            .padding_bottom(padding)
            .padding_left(padding)
    }

    /// Sets the gap between a node's top edge and its children. A label for
    /// the node fits there.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((100.0, 50.0)).padding_top(20.0).rects(&hierarchy);
    /// assert_eq!((rects[1].y0, rects[1].y1), (20.0, 50.0));
    /// ```
    pub fn padding_top(mut self, padding: f64) -> Self {
        self.padding_top = padding;
        self
    }

    /// Sets the gap between a node's right edge and its children.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((100.0, 50.0)).padding_right(20.0).rects(&hierarchy);
    /// assert_eq!((rects[1].x0, rects[1].x1), (0.0, 80.0));
    /// ```
    pub fn padding_right(mut self, padding: f64) -> Self {
        self.padding_right = padding;
        self
    }

    /// Sets the gap between a node's bottom edge and its children.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((100.0, 50.0)).padding_bottom(20.0).rects(&hierarchy);
    /// assert_eq!((rects[1].y0, rects[1].y1), (0.0, 30.0));
    /// ```
    pub fn padding_bottom(mut self, padding: f64) -> Self {
        self.padding_bottom = padding;
        self
    }

    /// Sets the gap between a node's left edge and its children.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(1_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((100.0, 50.0)).padding_left(20.0).rects(&hierarchy);
    /// assert_eq!((rects[1].x0, rects[1].x1), (20.0, 100.0));
    /// ```
    pub fn padding_left(mut self, padding: f64) -> Self {
        self.padding_left = padding;
        self
    }

    /// Returns the rectangle of each node, indexed by [`Node::index`]. A
    /// node's rectangle holds those of its children.
    ///
    /// [`Node::index`]: super::Node::index
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::hierarchy::{Hierarchy, Treemap};
    ///
    /// let hierarchy = Hierarchy::new(3_u32, |&number| 0..number).count();
    /// let rects = Treemap::new((300.0, 200.0)).rects(&hierarchy);
    /// let leaves: f64 = hierarchy.root().leaves().map(|leaf| rects[leaf.index()].area()).sum();
    /// assert!((leaves - 300.0 * 200.0).abs() < 1e-9);
    /// ```
    pub fn rects<T>(&self, hierarchy: &Hierarchy<T>) -> Vec<Rect> {
        let values = hierarchy.values();
        let mut tiles = Tiles {
            values: &values,
            rects: vec![Rect::ZERO; values.len()],
        };
        tiles.rects[0] = self.size.to_rect();
        let half = self.padding_inner / 2.0;
        for (node, entry) in hierarchy.entries.iter().enumerate() {
            let around = if entry.depth == 0 { 0.0 } else { half };
            let rect = inset(tiles.rects[node], around, around, around, around);
            tiles.rects[node] = rect;
            if !entry.children.is_empty() {
                let bounds = inset(
                    rect,
                    self.padding_left - half,
                    self.padding_top - half,
                    self.padding_right - half,
                    self.padding_bottom - half,
                );
                let children = entry.children.clone();
                self.tile
                    .lay(&mut tiles, children, entry.value, entry.depth, bounds);
            }
        }
        if self.rounded {
            for rect in &mut tiles.rects {
                *rect = rounded(*rect);
            }
        }
        tiles.rects
    }
}

/// Moves each edge inward. An axis that the insets overrun collapses to its middle.
pub(super) fn inset(rect: Rect, left: f64, top: f64, right: f64, bottom: f64) -> Rect {
    let (mut x0, mut y0) = (rect.x0 + left, rect.y0 + top);
    let (mut x1, mut y1) = (rect.x1 - right, rect.y1 - bottom);
    if x1 < x0 {
        x0 = (x0 + x1) / 2.0;
        x1 = x0;
    }
    if y1 < y0 {
        y0 = (y0 + y1) / 2.0;
        y1 = y0;
    }
    Rect { x0, y0, x1, y1 }
}

/// Rounds each edge to a whole number, as `Math.round` does.
pub(super) fn rounded(rect: Rect) -> Rect {
    Rect {
        x0: javascript::round(rect.x0),
        y0: javascript::round(rect.y0),
        x1: javascript::round(rect.x1),
        y1: javascript::round(rect.y1),
    }
}

/// The rectangles being laid out, beside the value of each node.
pub(super) struct Tiles<'a> {
    pub(super) values: &'a [f64],
    pub(super) rects: Vec<Rect>,
}

impl Tiles<'_> {
    /// Places `nodes` side by side across `bounds`. `value` is their sum.
    pub(super) fn dice(&mut self, nodes: Range<usize>, value: f64, bounds: Rect) {
        let per_value = if value == 0.0 {
            0.0
        } else {
            (bounds.x1 - bounds.x0) / value
        };
        let mut x = bounds.x0;
        for node in nodes {
            let x0 = x;
            x += self.values[node] * per_value;
            self.rects[node] = Rect::new(x0, bounds.y0, x, bounds.y1);
        }
    }

    /// Stacks `nodes` down `bounds`. `value` is their sum.
    fn slice(&mut self, nodes: Range<usize>, value: f64, bounds: Rect) {
        let per_value = if value == 0.0 {
            0.0
        } else {
            (bounds.y1 - bounds.y0) / value
        };
        let mut y = bounds.y0;
        for node in nodes {
            let y0 = y;
            y += self.values[node] * per_value;
            self.rects[node] = Rect::new(bounds.x0, y0, bounds.x1, y);
        }
    }

    fn squarify(&mut self, nodes: Range<usize>, mut value: f64, bounds: Rect, ratio: f64) {
        let Rect {
            mut x0,
            mut y0,
            x1,
            y1,
        } = bounds;
        let (mut row_start, mut at) = (nodes.start, nodes.start);
        while row_start < nodes.end {
            let (width, height) = (x1 - x0, y1 - y0);
            // The row starts at the next node with a value.
            let mut sum = self.values[at];
            at += 1;
            while !is_truthy(sum) && at < nodes.end {
                sum = self.values[at];
                at += 1;
            }
            let (mut least, mut most) = (sum, sum);
            let alpha = javascript::max(height / width, width / height) / (value * ratio);
            let mut beta = sum * sum * alpha;
            let mut worst = javascript::max(most / beta, beta / least);
            // The row takes nodes while its worst aspect ratio does not grow.
            while at < nodes.end {
                let next = self.values[at];
                sum += next;
                if next < least {
                    least = next;
                }
                if next > most {
                    most = next;
                }
                beta = sum * sum * alpha;
                let with_next = javascript::max(most / beta, beta / least);
                if with_next > worst {
                    sum -= next;
                    break;
                }
                worst = with_next;
                at += 1;
            }
            let row = row_start..at;
            if width < height {
                let top = y0;
                y0 = if is_truthy(value) {
                    y0 + height * sum / value
                } else {
                    y1
                };
                self.dice(row, sum, Rect::new(x0, top, x1, y0));
            } else {
                let left = x0;
                x0 = if is_truthy(value) {
                    x0 + width * sum / value
                } else {
                    x1
                };
                self.slice(row, sum, Rect::new(left, y0, x0, y1));
            }
            value -= sum;
            row_start = at;
        }
    }

    fn halve(&mut self, nodes: Range<usize>, value: f64, bounds: Rect) {
        let mut sums = Vec::with_capacity(nodes.len() + 1);
        let mut sum = 0.0;
        sums.push(sum);
        for node in nodes.clone() {
            sum += self.values[node];
            sums.push(sum);
        }
        self.halve_between(&sums, nodes.start, 0, nodes.len(), value, bounds);
    }

    /// Lays out the nodes `from..to`, counted from `first`. `sums[k]` is the
    /// value of the first `k` nodes.
    fn halve_between(
        &mut self,
        sums: &[f64],
        first: usize,
        from: usize,
        to: usize,
        value: f64,
        bounds: Rect,
    ) {
        if from + 1 >= to {
            self.rects[first + from] = bounds;
            return;
        }
        let target = value / 2.0 + sums[from];
        let (mut split, mut high) = (from + 1, to - 1);
        while split < high {
            let middle = (split + high) / 2;
            if sums[middle] < target {
                split = middle + 1;
            } else {
                high = middle;
            }
        }
        if target - sums[split - 1] < sums[split] - target && from + 1 < split {
            split -= 1;
        }
        let before = sums[split] - sums[from];
        let after = value - before;
        let Rect { x0, y0, x1, y1 } = bounds;
        if x1 - x0 > y1 - y0 {
            let x = if is_truthy(value) {
                (x0 * after + x1 * before) / value
            } else {
                x1
            };
            self.halve_between(sums, first, from, split, before, Rect::new(x0, y0, x, y1));
            self.halve_between(sums, first, split, to, after, Rect::new(x, y0, x1, y1));
        } else {
            let y = if is_truthy(value) {
                (y0 * after + y1 * before) / value
            } else {
                y1
            };
            self.halve_between(sums, first, from, split, before, Rect::new(x0, y0, x1, y));
            self.halve_between(sums, first, split, to, after, Rect::new(x0, y, x1, y1));
        }
    }
}

/// Reports what JavaScript counts as true for a number: not zero and not NaN.
fn is_truthy(number: f64) -> bool {
    number != 0.0 && !number.is_nan()
}
