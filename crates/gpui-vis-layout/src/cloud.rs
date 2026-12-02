//! A word cloud packs rectangles of text around the middle of a box.
//!
//! After d3-cloud's `layout.js`. d3-cloud collides bitmaps of rendered text.
//! This layout collides the rectangle around each word, so the caller
//! measures the text and no canvas is needed.

use kurbo::{Rect, Size};

use crate::lcg::Lcg;

/// d3-cloud's limit on sizes, which keeps every product below 2^53.
const MAX_COORDINATE: f64 = (1 << 24) as f64;
/// A word may sit this far from the cloud's bounding box.
const SEARCH_SLACK: i64 = 4;
const MIN_SEARCH_BUDGET: i64 = 100_000;
/// Past this ratio a spiral would barely move along the shorter side.
const MAX_SPIRAL_ASPECT_RATIO: f64 = 64.0;

/// Places rectangles near the middle of a box so that none overlap.
///
/// Each rectangle starts at a random point near the middle. If that point is
/// taken, the rectangle moves outward along a spiral until it fits.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::cloud::Cloud;
///
/// let sizes = [(120.0, 40.0), (80.0, 24.0), (60.0, 18.0)];
/// let rects = Cloud::new((300.0, 200.0)).rects(sizes);
/// let first = rects[0].expect("the word fits");
/// assert_eq!((first.width(), first.height()), (120.0, 40.0));
/// assert_eq!(first.intersect(rects[1].expect("the word fits")).area(), 0.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cloud {
    size: Size,
    padding: f64,
    spiral: Spiral,
    seed: u32,
}

/// The path a rectangle follows away from a taken spot.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::cloud::{Cloud, Spiral};
///
/// let squares = [(10.0, 10.0); 4];
/// let round = Cloud::new((100.0, 100.0)).rects(squares);
/// let boxy = Cloud::new((100.0, 100.0)).spiral(Spiral::Rectangular).rects(squares);
/// assert_ne!(round, boxy);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spiral {
    /// A round spiral, stretched to the shape of the box. The cloud comes
    /// out as an ellipse.
    #[default]
    Archimedean,
    /// Growing rectangles on a grid of 4 units. The cloud comes out as a
    /// rectangle.
    Rectangular,
}

impl Cloud {
    /// Creates a layout for a box of `size`, with [`Spiral::Archimedean`],
    /// no padding and seed 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::cloud::Cloud;
    /// use gpui_vis_layout::kurbo::Rect;
    ///
    /// let rects = Cloud::new((200.0, 100.0)).rects([(200.0, 100.0), (20.0, 10.0)]);
    /// assert_eq!(rects, [Some(Rect::new(0.0, 0.0, 200.0, 100.0)), None]);
    /// ```
    pub fn new(size: impl Into<Size>) -> Self {
        let size = size.into();
        // A comparison is false for NaN, where `clamp` would keep it.
        let side = |length: f64| {
            if length > 0.0 {
                length.min(MAX_COORDINATE)
            } else {
                0.0
            }
        };
        Self {
            size: Size::new(side(size.width), side(size.height)),
            padding: 0.0,
            spiral: Spiral::Archimedean,
            seed: 1,
        }
    }

    /// Keeps each rectangle at least `padding` from the edge of the box and
    /// twice that from its neighbors.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::cloud::Cloud;
    ///
    /// let rects = Cloud::new((100.0, 100.0)).padding(3.0).rects([(20.0, 10.0); 2]);
    /// let (first, second) = (rects[0].expect("it fits"), rects[1].expect("it fits"));
    /// assert_eq!(first.inflate(3.0, 3.0).intersect(second.inflate(3.0, 3.0)).area(), 0.0);
    /// ```
    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    /// Sets the path a rectangle follows away from a taken spot.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::cloud::{Cloud, Spiral};
    ///
    /// let cloud = Cloud::new((64.0, 64.0)).spiral(Spiral::Rectangular);
    /// let rects = cloud.rects([(10.0, 10.0); 6]);
    /// assert!(rects.iter().all(Option::is_some));
    /// ```
    pub fn spiral(mut self, spiral: Spiral) -> Self {
        self.spiral = spiral;
        self
    }

    /// Sets the seed of the random numbers. One seed gives one layout.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::cloud::Cloud;
    ///
    /// let cloud = Cloud::new((100.0, 100.0));
    /// let words = [(30.0, 10.0); 3];
    /// assert_eq!(cloud.seed(7).rects(words), cloud.seed(7).rects(words));
    /// assert_ne!(cloud.seed(7).rects(words), cloud.seed(8).rects(words));
    /// ```
    pub fn seed(mut self, seed: u32) -> Self {
        self.seed = seed;
        self
    }

    /// Returns one rectangle per size, inside the box, which has its top
    /// left corner at the origin. A size that found no free spot gets `None`,
    /// and so does a size that is not positive and finite.
    ///
    /// The sizes are placed in the order given. Pass the largest first,
    /// because a late rectangle has to fit into the gaps that are left. For a
    /// word turned by a quarter, pass its height as the width.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::cloud::Cloud;
    ///
    /// let rects = Cloud::new((100.0, 50.0)).rects([(40.0, 20.0), (f64::NAN, 20.0), (500.0, 20.0)]);
    /// let first = rects[0].expect("it fits");
    /// assert!(first.x0 >= 0.0 && first.x1 <= 100.0 && first.y0 >= 0.0 && first.y1 <= 50.0);
    /// assert_eq!(rects[1..], [None, None]);
    /// ```
    pub fn rects(&self, sizes: impl IntoIterator<Item = impl Into<Size>>) -> Vec<Option<Rect>> {
        let mut random = Lcg::new(self.seed);
        let mut placed: Vec<Block> = Vec::new();
        let mut bounds: Option<Block> = None;
        sizes
            .into_iter()
            .map(|size| {
                let size: Size = size.into();
                let half = (
                    self.half_extent(size.width)?,
                    self.half_extent(size.height)?,
                );
                let seed = (
                    seed_coordinate(self.size.width, || random.next()),
                    seed_coordinate(self.size.height, || random.next()),
                );
                let anchor = self.anchor(half, seed, &placed, bounds, &mut random)?;
                let block = Block::around(anchor, half);
                bounds = Some(bounds.map_or(block, |bounds| bounds.union(block)));
                placed.push(block);
                let center = (
                    anchor.0 as f64 + self.size.width / 2.0,
                    anchor.1 as f64 + self.size.height / 2.0,
                );
                Some(Rect::from_center_size(center, size))
            })
            .collect()
    }

    /// Returns how far a padded side of `length` reaches from its middle, in
    /// whole units, as the mask of a d3-cloud image does.
    fn half_extent(&self, length: f64) -> Option<i64> {
        let padded = length + 2.0 * self.padding;
        (length > 0.0 && padded <= MAX_COORDINATE).then(|| (padded / 2.0).ceil() as i64)
    }

    /// Returns the first free position for a rectangle that reaches `half`
    /// from its middle. Positions count from the middle of the box.
    fn anchor(
        &self,
        half: (i64, i64),
        seed: (i64, i64),
        placed: &[Block],
        bounds: Option<Block>,
        random: &mut Lcg,
    ) -> Option<(i64, i64)> {
        let range = self.anchor_range(half, bounds)?;
        let is_free = |anchor: (i64, i64)| {
            let block = Block::around(anchor, half);
            !placed.iter().any(|other| other.overlaps(block))
        };
        if range.contains(seed) && is_free(seed) {
            return Some(seed);
        }

        let start = (
            seed.0.clamp(range.x0, range.x1),
            seed.1.clamp(range.y0, range.y1),
        );
        let aspect_ratio = self.size.width / self.size.height;
        let is_forward = random.next() < 0.5;
        let offsets: Box<dyn Iterator<Item = (i64, i64)>> = match self.spiral {
            Spiral::Archimedean => Box::new(archimedean(aspect_ratio, is_forward)),
            Spiral::Rectangular => Box::new(Rectangles::new(aspect_ratio, is_forward)),
        };

        // A candidate past both limits has left the box on both axes, so the
        // spiral has covered it.
        let limit_x =
            (start.0 - range.x0).max(range.x1 - start.0) + 2 * (half.0 + SEARCH_SLACK) + 1;
        let limit_y =
            (start.1 - range.y0).max(range.y1 - start.1) + 2 * (half.1 + SEARCH_SLACK) + 1;
        let anchors = (range.x1 - range.x0 + 1) * (range.y1 - range.y0 + 1);
        let inside_limit = MIN_SEARCH_BUDGET.max(anchors);
        let outside_limit = MIN_SEARCH_BUDGET.max(4 * limit_x * limit_y);
        let (mut inside, mut outside) = (0, 0);
        for (dx, dy) in offsets {
            let candidate = (start.0 + dx, start.1 + dy);
            if !range.contains(candidate) {
                outside += 1;
                if (dx.abs() >= limit_x && dy.abs() >= limit_y) || outside >= outside_limit {
                    break;
                }
                continue;
            }
            outside = 0;
            inside += 1;
            if inside > inside_limit {
                break;
            }
            if is_free(candidate) {
                return Some(candidate);
            }
        }
        None
    }

    /// Returns the positions that keep the rectangle inside the box and
    /// within [`SEARCH_SLACK`] of the cloud. Both ends are included.
    fn anchor_range(&self, half: (i64, i64), bounds: Option<Block>) -> Option<Block> {
        let (half_width, half_height) = (self.size.width / 2.0, self.size.height / 2.0);
        let mut range = Block {
            x0: (half.0 as f64 - half_width).ceil() as i64,
            y0: (half.1 as f64 - half_height).ceil() as i64,
            x1: (half_width - half.0 as f64).floor() as i64,
            y1: (half_height - half.1 as f64).floor() as i64,
        };
        if let Some(bounds) = bounds {
            let reach = (half.0 + SEARCH_SLACK - 1, half.1 + SEARCH_SLACK - 1);
            range.x0 = range.x0.max(bounds.x0 - reach.0);
            range.y0 = range.y0.max(bounds.y0 - reach.1);
            range.x1 = range.x1.min(bounds.x1 + reach.0);
            range.y1 = range.y1.min(bounds.y1 + reach.1);
        }
        (range.x0 <= range.x1 && range.y0 <= range.y1).then_some(range)
    }
}

/// A rectangle on whole coordinates. As the area a word covers, it leaves
/// out `x1` and `y1`.
#[derive(Clone, Copy)]
struct Block {
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
}

impl Block {
    fn around(center: (i64, i64), half: (i64, i64)) -> Self {
        Self {
            x0: center.0 - half.0,
            y0: center.1 - half.1,
            x1: center.0 + half.0,
            y1: center.1 + half.1,
        }
    }

    fn overlaps(self, other: Self) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }

    fn union(self, other: Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    /// Whether a point lies in the block, the far edges included.
    fn contains(self, point: (i64, i64)) -> bool {
        (self.x0..=self.x1).contains(&point.0) && (self.y0..=self.y1).contains(&point.1)
    }
}

/// Returns a starting coordinate in the middle half of a side of `length`.
fn seed_coordinate(length: f64, mut random: impl FnMut() -> f64) -> i64 {
    if length > 0.0 {
        ((random() - 0.5) * (length / 2.0)).floor() as i64
    } else {
        0
    }
}

fn spiral_aspect_ratio(aspect_ratio: f64) -> f64 {
    let ratio = if aspect_ratio > 0.0 && aspect_ratio.is_finite() {
        aspect_ratio
    } else {
        1.0
    };
    ratio.clamp(1.0 / MAX_SPIRAL_ASPECT_RATIO, MAX_SPIRAL_ASPECT_RATIO)
}

/// Steps a tenth of a radian at a time along a spiral whose radius grows by
/// a tenth of a unit per step, stretched sideways by the aspect ratio.
fn archimedean(aspect_ratio: f64, is_forward: bool) -> impl Iterator<Item = (i64, i64)> {
    let stretch = spiral_aspect_ratio(aspect_ratio);
    let direction = if is_forward { 1.0 } else { -1.0 };
    (0..).map(move |step| {
        let angle = f64::from(step) * direction * 0.1;
        (
            (stretch * angle * angle.cos()) as i64,
            (angle * angle.sin()) as i64,
        )
    })
}

/// Walks a grid of 4 units in growing rectangles and visits each grid point
/// once. A rectangle grows along the axis whose next column or row is nearer
/// in distance scaled by the aspect ratio. Only the new edges are walked.
struct Rectangles {
    stretch: f64,
    sign: i64,
    half_columns: i64,
    half_rows: i64,
    edges: std::vec::IntoIter<Edge>,
    edge: Edge,
}

/// A run of grid points: the next point, the step to the one after it, and
/// how many are left.
#[derive(Clone, Copy)]
struct Edge {
    at: (i64, i64),
    step: (i64, i64),
    left: i64,
}

impl Rectangles {
    fn new(aspect_ratio: f64, is_forward: bool) -> Self {
        Self {
            stretch: spiral_aspect_ratio(aspect_ratio),
            sign: if is_forward { 1 } else { -1 },
            half_columns: 0,
            half_rows: 0,
            edges: Vec::new().into_iter(),
            edge: Edge {
                at: (0, 0),
                step: (0, 0),
                left: 1,
            },
        }
    }

    fn grow(&mut self) {
        let (a, b) = (self.half_columns as f64, self.half_rows as f64);
        let (next_x, next_y) = if self.stretch >= 1.0 {
            ((a + 1.0) / self.stretch, b + 1.0)
        } else {
            (a + 1.0, (b + 1.0) * self.stretch)
        };
        let (grows_x, grows_y) = (next_x <= next_y, next_y <= next_x);
        self.half_columns += i64::from(grows_x);
        self.half_rows += i64::from(grows_y);
        let (a, b) = (self.half_columns, self.half_rows);
        let edge = |at, step, left| Edge { at, step, left };
        let edges = if grows_x && grows_y {
            vec![
                edge((-a, -1), (0, -1), b),
                edge((-a + 1, -b), (1, 0), 2 * a),
                edge((a, -b + 1), (0, 1), 2 * b),
                edge((a - 1, b), (-1, 0), 2 * a),
                edge((-a, b - 1), (0, -1), b),
            ]
        } else if grows_x {
            vec![
                edge((-a, -1), (0, -1), b),
                edge((a, -b), (0, 1), 2 * b + 1),
                edge((-a, b), (0, -1), b + 1),
            ]
        } else {
            vec![
                edge((-a, -b), (1, 0), 2 * a + 1),
                edge((a, b), (-1, 0), 2 * a + 1),
            ]
        };
        self.edges = edges.into_iter();
    }
}

impl Iterator for Rectangles {
    type Item = (i64, i64);

    fn next(&mut self) -> Option<(i64, i64)> {
        while self.edge.left == 0 {
            self.edge = match self.edges.next() {
                Some(edge) => edge,
                None => {
                    self.grow();
                    continue;
                }
            };
        }
        let (x, y) = self.edge.at;
        self.edge.at = (x + self.edge.step.0, y + self.edge.step.1);
        self.edge.left -= 1;
        Some((4 * x, 4 * self.sign * y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// d3-cloud: "layout uses half-size seeded placement"
    #[test]
    fn a_seed_lies_in_the_middle_half() {
        assert_eq!(seed_coordinate(80.0, || 0.75), 10);
        assert_eq!(seed_coordinate(40.0, || 0.25), -5);
        assert_eq!(seed_coordinate(0.0, || panic!("no number is drawn")), 0);
    }

    /// d3-cloud: "rectangular candidates cover the grid in aspect-scaled
    /// distance and angle order"
    #[test]
    fn rectangles_cover_the_grid_by_distance_then_angle() {
        for aspect_ratio in [0.1, 0.4, 1.0, 1.25, 2.5, 10.0_f64] {
            let scale_x = aspect_ratio.max(1.0);
            let scale_y = (1.0 / aspect_ratio).max(1.0);
            let (reach_x, reach_y) = ((3.0 * scale_x) as i64, (3.0 * scale_y) as i64);
            let mut expected: Vec<(i64, i64)> = (-reach_y..=reach_y)
                .flat_map(|y| (-reach_x..=reach_x).map(move |x| (x, y)))
                .collect();
            let distance =
                |(x, y): (i64, i64)| (x.abs() as f64 / scale_x).max(y.abs() as f64 / scale_y);
            let angle = |(x, y): (i64, i64)| (y as f64).atan2(x as f64);
            expected.sort_by(|&p, &q| {
                distance(p)
                    .total_cmp(&distance(q))
                    .then(angle(p).total_cmp(&angle(q)))
            });
            let expected: Vec<(i64, i64)> =
                expected.into_iter().map(|(x, y)| (4 * x, 4 * y)).collect();
            let walked: Vec<(i64, i64)> = Rectangles::new(aspect_ratio, true)
                .take(expected.len())
                .collect();
            assert_eq!(walked, expected, "aspect ratio {aspect_ratio}");
        }
    }

    /// d3-cloud: "built-in spirals stop stretching beyond a 64:1 aspect ratio"
    #[test]
    fn spirals_stop_stretching_past_64_to_1() {
        let cases = [
            (1e6, 64.0),
            (1e-6, 1.0 / 64.0),
            (f64::from_bits(1), 1.0 / 64.0),
        ];
        for (extreme, capped) in cases {
            assert!(
                archimedean(extreme, true)
                    .take(10_000)
                    .eq(archimedean(capped, true).take(10_000))
            );
            assert!(
                Rectangles::new(extreme, true)
                    .take(10_000)
                    .eq(Rectangles::new(capped, true).take(10_000))
            );
        }
    }

    #[test]
    fn a_spiral_starts_where_the_search_starts() {
        for is_forward in [true, false] {
            assert_eq!(archimedean(2.0, is_forward).next(), Some((0, 0)));
            assert_eq!(Rectangles::new(2.0, is_forward).next(), Some((0, 0)));
        }
    }

    #[test]
    fn a_backward_rectangle_is_mirrored_top_to_bottom() {
        let forward = Rectangles::new(1.5, true).take(200);
        let backward = Rectangles::new(1.5, false).take(200);
        assert!(forward.map(|(x, y)| (x, -y)).eq(backward));
    }

    #[test]
    fn padding_keeps_words_from_the_edge_and_from_each_other() {
        let rects = Cloud::new((120.0, 80.0))
            .padding(2.5)
            .rects([(21.0, 9.0); 12]);
        let placed: Vec<Rect> = rects.into_iter().flatten().collect();
        assert!(placed.len() > 6);
        for (index, rect) in placed.iter().enumerate() {
            assert!(rect.x0 >= 2.5 && rect.y0 >= 2.5 && rect.x1 <= 117.5 && rect.y1 <= 77.5);
            for other in &placed[index + 1..] {
                let gap_x = (rect.x0 - other.x1).max(other.x0 - rect.x1);
                let gap_y = (rect.y0 - other.y1).max(other.y0 - rect.y1);
                assert!(gap_x.max(gap_y) >= 5.0);
            }
        }
    }

    #[test]
    fn a_size_that_cannot_be_drawn_is_left_out() {
        let sizes = [
            (0.0, 10.0),
            (10.0, -1.0),
            (f64::NAN, 10.0),
            (f64::INFINITY, 10.0),
        ];
        assert_eq!(Cloud::new((100.0, 100.0)).rects(sizes), [None; 4]);
        assert_eq!(
            Cloud::new((f64::NAN, -5.0)).rects([(10.0, 10.0)]),
            [None; 1]
        );
    }
}
