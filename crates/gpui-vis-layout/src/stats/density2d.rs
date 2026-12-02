//! After `kde2d` and `bandwidth.nrd` of R's MASS package.

use std::{f64::consts::TAU, num::NonZero, thread};

use kurbo::Point;

use super::{deviation, quantile_sorted, sorted};

/// How many bandwidths from a point its kernel is added. Past them it is below 2e-8 of its peak.
const REACH: f64 = 6.0;
/// The fewest points that are worth more than one thread.
const POINTS_PER_THREAD: usize = 20_000;
const MOST_THREADS: usize = 8;

/// A smooth estimate of how points are distributed in the plane, on a grid of nodes.
///
/// It is a Gaussian kernel density estimate with the bandwidths of R's
/// `MASS::kde2d`. A scatter plot colored by it shows where the points are
/// dense, which the dots alone hide once they overlap.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::stats::Density2d;
///
/// let points = [(0.0, 0.0), (0.2, 0.1), (0.1, 0.3), (5.0, 4.0)];
/// let density = Density2d::new(points, 64).expect("points that differ");
/// assert!(density.at((0.1, 0.1)) > density.at((5.0, 4.0)));
/// assert!(density.at((5.0, 4.0)) > density.at((2.5, 2.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Density2d {
    xs: Vec<f64>,
    ys: Vec<f64>,
    /// One row of `ys.len()` values for each node in x.
    values: Vec<f64>,
}

impl Density2d {
    /// Estimates the density of `points` at `nodes` by `nodes` places.
    ///
    /// The nodes are evenly spaced from the least to the greatest coordinate
    /// on each axis. The bandwidth of an axis is a quarter of R's
    /// `bandwidth.nrd`: `1.06 * min(sd, IQR / 1.34) * n^(-1/5)`. A kernel is
    /// added up to six bandwidths from its point, so a value differs from R's
    /// by less than 2e-8 of the highest. Points that are not finite are
    /// ignored.
    ///
    /// Returns `None` for fewer than two nodes, and for points without spread
    /// on an axis, which have no bandwidth.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density2d;
    ///
    /// let points = [(0.5, 2.0), (1.2, 1.1), (1.9, 3.5), (2.4, 2.9), (6.1, 6.6)];
    /// let density = Density2d::new(points, 256).expect("points that differ");
    /// assert_eq!((density.xs().len(), density.ys().len()), (256, 256));
    /// assert_eq!((density.xs()[0], density.xs()[255]), (0.5, 6.1));
    /// assert!(Density2d::new([(1.0, 1.0), (1.0, 2.0)], 256).is_none());
    /// ```
    pub fn new(points: impl IntoIterator<Item = impl Into<Point>>, nodes: usize) -> Option<Self> {
        let points: Vec<Point> = points
            .into_iter()
            .map(Into::into)
            .filter(|point| point.is_finite())
            .collect();
        let x = Axis::of(points.iter().map(|point| point.x), nodes)?;
        let y = Axis::of(points.iter().map(|point| point.y), nodes)?;

        let threads = thread::available_parallelism().map_or(1, NonZero::get);
        let shares = (points.len() / POINTS_PER_THREAD).clamp(1, threads.min(MOST_THREADS));
        let share = points.len().div_ceil(shares);
        let sum_of = |points: &[Point]| {
            let mut sum = vec![0.0; nodes * nodes];
            let (mut across, mut down) = (Vec::new(), Vec::new());
            for point in points {
                let first_x = x.kernel(point.x, &mut across);
                let first_y = y.kernel(point.y, &mut down);
                for (row, weight) in sum.chunks_exact_mut(nodes).skip(first_x).zip(&across) {
                    for (value, kernel) in row[first_y..].iter_mut().zip(&down) {
                        *value += weight * kernel;
                    }
                }
            }
            sum
        };
        let mut values = if shares == 1 {
            sum_of(&points)
        } else {
            thread::scope(|scope| {
                let sums: Vec<_> = points
                    .chunks(share)
                    .map(|part| scope.spawn(|| sum_of(part)))
                    .collect();
                let mut total = vec![0.0; nodes * nodes];
                for sum in sums {
                    let sum = sum
                        .join()
                        .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
                    total
                        .iter_mut()
                        .zip(sum)
                        .for_each(|(total, part)| *total += part);
                }
                total
            })
        };
        let scale = TAU * points.len() as f64 * x.bandwidth * y.bandwidth;
        values.iter_mut().for_each(|value| *value /= scale);
        Some(Self {
            xs: x.nodes,
            ys: y.nodes,
            values,
        })
    }

    /// Returns where the nodes are in x, ascending.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density2d;
    ///
    /// let density = Density2d::new([(0.0, 1.0), (2.0, 5.0), (4.0, 2.0)], 5).expect("points that differ");
    /// assert_eq!(density.xs(), [0.0, 1.0, 2.0, 3.0, 4.0]);
    /// ```
    pub fn xs(&self) -> &[f64] {
        &self.xs
    }

    /// Returns where the nodes are in y, ascending.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density2d;
    ///
    /// let density = Density2d::new([(0.0, 1.0), (2.0, 5.0), (4.0, 2.0)], 5).expect("points that differ");
    /// assert_eq!(density.ys(), [1.0, 2.0, 3.0, 4.0, 5.0]);
    /// ```
    pub fn ys(&self) -> &[f64] {
        &self.ys
    }

    /// Returns the density at the node `x_index` along x and `y_index` along y.
    ///
    /// # Panics
    ///
    /// Panics if an index is not below the number of nodes.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density2d;
    ///
    /// let density = Density2d::new([(0.0, 0.0), (0.1, 0.2), (4.0, 4.0)], 9).expect("points that differ");
    /// assert!(density.value(0, 0) > density.value(4, 4));
    /// ```
    pub fn value(&self, x_index: usize, y_index: usize) -> f64 {
        assert!(
            y_index < self.ys.len(),
            "node {y_index} of {}",
            self.ys.len()
        );
        self.values[x_index * self.ys.len() + y_index]
    }

    /// Returns the density at the node at or below `point` on both axes.
    ///
    /// There is no interpolation, as in the R idiom that looks a point up
    /// with `findInterval`. A point below the first node takes the first. A
    /// point that is not finite gets NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density2d;
    ///
    /// let density = Density2d::new([(0.0, 0.0), (0.1, 0.2), (4.0, 4.0)], 5).expect("points that differ");
    /// assert_eq!(density.at((1.9, 3.2)), density.value(1, 3));
    /// assert_eq!(density.at((4.0, 4.0)), density.value(4, 4));
    /// assert!(density.at((f64::NAN, 1.0)).is_nan());
    /// ```
    pub fn at(&self, point: impl Into<Point>) -> f64 {
        let point = point.into();
        if !point.is_finite() {
            return f64::NAN;
        }
        let below =
            |nodes: &[f64], at: f64| nodes.partition_point(|node| *node <= at).saturating_sub(1);
        self.value(below(&self.xs, point.x), below(&self.ys, point.y))
    }

    /// Returns the density at `point`, blended from the four nodes around it.
    ///
    /// Where [`Density2d::at`] steps from node to node, this runs smoothly,
    /// which shows once a chart zooms in past the grid. A point outside the
    /// nodes takes the density at the nearest edge. A point that is not
    /// finite gets NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density2d;
    ///
    /// let density = Density2d::new([(0.0, 0.0), (0.1, 0.2), (4.0, 4.0)], 5).expect("points that differ");
    /// assert_eq!(density.interpolated((2.0, 3.0)), density.value(2, 3));
    /// let halfway = (density.value(1, 3) + density.value(2, 3)) / 2.0;
    /// assert!((density.interpolated((1.5, 3.0)) - halfway).abs() < 1e-12);
    /// ```
    pub fn interpolated(&self, point: impl Into<Point>) -> f64 {
        let point = point.into();
        if !point.is_finite() {
            return f64::NAN;
        }
        // The node below and how far the place lies toward the next one, from 0 to 1.
        let place = |nodes: &[f64], at: f64| {
            let (first, last) = (nodes[0], nodes[nodes.len() - 1]);
            let steps = (at.clamp(first, last) - first) / (last - first) * (nodes.len() - 1) as f64;
            let below = (steps as usize).min(nodes.len() - 2);
            (below, steps - below as f64)
        };
        let ((column, across), (row, along)) = (place(&self.xs, point.x), place(&self.ys, point.y));
        let mix = |from: f64, to: f64, share: f64| from + (to - from) * share;
        let at_column =
            |column: usize| mix(self.value(column, row), self.value(column, row + 1), along);
        mix(at_column(column), at_column(column + 1), across)
    }
}

/// The nodes and the kernel width along one axis.
struct Axis {
    nodes: Vec<f64>,
    bandwidth: f64,
}

impl Axis {
    fn of(values: impl Iterator<Item = f64>, nodes: usize) -> Option<Self> {
        let sample = sorted(values);
        let (first, last) = (*sample.first()?, *sample.last()?);
        let quartiles = quantile_sorted(&sample, 0.75)? - quantile_sorted(&sample, 0.25)?;
        let spread = deviation(sample.iter().copied())?.min(quartiles / 1.34);
        let bandwidth = 1.06 * spread * (sample.len() as f64).powf(-0.2);
        let step = (last - first) / nodes.checked_sub(1).filter(|steps| *steps > 0)? as f64;
        (bandwidth > 0.0).then(|| Self {
            nodes: (0..nodes).map(|node| first + node as f64 * step).collect(),
            bandwidth,
        })
    }

    /// Writes the kernel about `at` into `weights`, for the nodes within reach, and returns the first of them.
    fn kernel(&self, at: f64, weights: &mut Vec<f64>) -> usize {
        let reach = REACH * self.bandwidth;
        let first = self.nodes.partition_point(|node| *node < at - reach);
        let within = self.nodes[first..]
            .iter()
            .take_while(|node| **node <= at + reach);
        weights.clear();
        weights.extend(within.map(|node| (-0.5 * ((node - at) / self.bandwidth).powi(2)).exp()));
        first
    }
}

#[cfg(test)]
#[expect(clippy::excessive_precision, reason = "the digits are R's")]
mod tests {
    use super::*;

    const X: [f64; 12] = [0.5, 1.2, 1.9, 2.4, 2.5, 3.1, 3.3, 4.0, 4.6, 5.2, 5.9, 6.1];
    const Y: [f64; 12] = [2.0, 1.1, 3.5, 2.9, 4.2, 3.8, 5.1, 4.4, 6.0, 5.2, 7.3, 6.6];

    fn sample() -> impl Iterator<Item = (f64, f64)> {
        X.into_iter().zip(Y)
    }

    /// Whether `value` is within 2e-8 of the highest density of the sample, which is what six bandwidths give.
    fn close(value: f64, expected: f64) -> bool {
        (value - expected).abs() <= 2e-8 * 0.047668751984811561
    }

    /// `d <- MASS::kde2d(x, y, n = 5)`, then `as.vector(d$z)`, which runs through x first.
    const R_VALUES: [f64; 25] = [
        1.8140706543353105e-02,
        1.6156487630325459e-02,
        4.9897985272729433e-03,
        6.4471072280975199e-04,
        3.7810287751666101e-05,
        2.0224621711237206e-02,
        3.2569423328958499e-02,
        2.4401466644753716e-02,
        7.6048767026019384e-03,
        1.1533581791160451e-03,
        1.0765409741296356e-02,
        3.6469358441440371e-02,
        4.7668751984811561e-02,
        2.9220107652092143e-02,
        9.9453856503611653e-03,
        1.9760275602924916e-03,
        1.1298988319337214e-02,
        2.7203196595638818e-02,
        3.5532761559239241e-02,
        2.4970900827492398e-02,
        9.0524168631882779e-05,
        9.8916578481107330e-04,
        5.5574427953116769e-03,
        1.7677834206022338e-02,
        2.3407603797604985e-02,
    ];

    #[test]
    fn the_nodes_and_the_values_are_those_of_kde2d() {
        let density = Density2d::new(sample(), 5).expect("a sample with spread");
        let xs = [0.5, 1.9, 3.3, 4.699999999999999, 6.1];
        let ys = [1.1, 2.65, 4.199999999999999, 5.75, 7.3];
        let near = |nodes: &[f64], expected: [f64; 5]| {
            let pairs = nodes.iter().zip(expected);
            nodes.len() == 5
                && pairs
                    .into_iter()
                    .all(|(node, expected)| (node - expected).abs() < 1e-12)
        };
        assert!(near(density.xs(), xs) && near(density.ys(), ys));
        for (index, expected) in R_VALUES.into_iter().enumerate() {
            let value = density.value(index % 5, index / 5);
            assert!(
                close(value, expected),
                "node {index}: {value} against {expected}"
            );
        }
    }

    #[test]
    fn a_point_takes_the_node_at_or_below_it_as_find_interval_does() {
        // `d$z[cbind(findInterval(x, d$x), findInterval(y, d$y))]`
        let expected = [
            0.018140706543353105,
            0.018140706543353105,
            0.032569423328958499,
            0.032569423328958499,
            0.036469358441440371,
            0.032569423328958499,
            0.047668751984811561,
            0.047668751984811561,
            0.027203196595638818,
            0.029220107652092143,
            0.017677834206022338,
            0.024970900827492398,
        ];
        let density = Density2d::new(sample(), 5).expect("a sample with spread");
        for (point, expected) in sample().zip(expected) {
            assert!(close(density.at(point), expected), "{point:?}");
        }
        assert_eq!(density.at((-9.0, -9.0)), density.value(0, 0));
        assert_eq!(density.at((99.0, 99.0)), density.value(4, 4));
    }

    #[test]
    fn an_interpolated_density_meets_the_nodes_and_runs_straight_between_them() {
        let density = Density2d::new(sample(), 5).expect("a sample with spread");
        let (xs, ys) = (density.xs().to_vec(), density.ys().to_vec());
        for (column, row) in [(0, 0), (2, 3), (4, 4), (4, 0)] {
            let at_node = density.interpolated((xs[column], ys[row]));
            assert!((at_node - density.value(column, row)).abs() < 1e-15);
        }
        let middle = ((xs[1] + xs[2]) / 2.0, (ys[2] + ys[3]) / 2.0);
        let corners =
            [(1, 2), (2, 2), (1, 3), (2, 3)].map(|(column, row)| density.value(column, row));
        let mean = corners.iter().sum::<f64>() / 4.0;
        assert!((density.interpolated(middle) - mean).abs() < 1e-15);
        assert_eq!(density.interpolated((-9.0, -9.0)), density.value(0, 0));
        assert_eq!(density.interpolated((99.0, 99.0)), density.value(4, 4));
        assert!(density.interpolated((1.0, f64::NAN)).is_nan());
    }

    #[test]
    fn points_that_are_not_finite_are_ignored() {
        let with_gaps = sample().chain([(f64::NAN, 1.0), (2.0, f64::INFINITY)]);
        assert_eq!(Density2d::new(with_gaps, 5), Density2d::new(sample(), 5));
    }

    #[test]
    fn no_spread_no_points_or_one_node_give_nothing() {
        assert!(Density2d::new([(1.0, 1.0), (1.0, 2.0), (1.0, 3.0)], 8).is_none());
        assert!(Density2d::new([(1.0, 1.0)], 8).is_none());
        assert!(Density2d::new(Vec::<(f64, f64)>::new(), 8).is_none());
        assert!(Density2d::new(sample(), 1).is_none());
        assert!(Density2d::new(sample(), 0).is_none());
    }

    #[test]
    fn many_points_on_several_threads_sum_to_what_one_thread_sums() {
        let point = |step: usize| {
            let turn = step as f64 * 0.618_033_988_75;
            (
                turn.sin() * (step % 97) as f64,
                turn.cos() * (step % 89) as f64,
            )
        };
        let many: Vec<(f64, f64)> = (0..3 * POINTS_PER_THREAD).map(point).collect();
        let threaded = Density2d::new(many.iter().copied(), 64).expect("spread");
        let x = Axis::of(many.iter().map(|point| point.0), 64).expect("spread");
        let y = Axis::of(many.iter().map(|point| point.1), 64).expect("spread");
        let scale = TAU * many.len() as f64 * x.bandwidth * y.bandwidth;
        let exact = |x_index: usize, y_index: usize| {
            let kernel = |axis: &Axis, node: usize, at: f64| {
                (-0.5 * ((axis.nodes[node] - at) / axis.bandwidth).powi(2)).exp()
            };
            let sum: f64 = many
                .iter()
                .map(|point| kernel(&x, x_index, point.0) * kernel(&y, y_index, point.1))
                .sum();
            sum / scale
        };
        let peak = (0..64 * 64)
            .map(|node| threaded.value(node / 64, node % 64))
            .fold(0.0, f64::max);
        for (x_index, y_index) in [(0, 0), (31, 31), (40, 20), (63, 63), (10, 55)] {
            let difference = (threaded.value(x_index, y_index) - exact(x_index, y_index)).abs();
            assert!(difference < 2e-8 * peak, "node {x_index}, {y_index}");
        }
    }
}
