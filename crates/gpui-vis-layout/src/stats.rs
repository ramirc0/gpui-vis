//! Summaries of a sample of numbers.
//!
//! [`quantile`], [`variance`] and [`deviation`] are after d3-array's
//! `quantile.js`, `variance.js` and `deviation.js`.

mod density2d;

use std::f64::consts::TAU;

pub use density2d::Density2d;

/// Returns the `p`-quantile of `values` by the R-7 method, which is the
/// default of R and of spreadsheets. `p` is 0.5 for the median.
///
/// NaN values are ignored. The result is `None` for a sample without numbers
/// and for a NaN `p`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::stats::quantile;
///
/// let sample = [20.0, 3.0, 6.0, 8.0, 7.0, 8.0, 10.0, 13.0, 16.0, 15.0];
/// assert_eq!(quantile(sample, 0.25), Some(7.25));
/// assert_eq!(quantile(sample, 0.5), Some(9.0));
/// assert_eq!(quantile([], 0.5), None);
/// ```
pub fn quantile(values: impl IntoIterator<Item = f64>, p: f64) -> Option<f64> {
    quantile_sorted(&sorted(values), p)
}

/// Returns the numbers of `values` in ascending order.
pub(crate) fn sorted(values: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut sorted: Vec<f64> = values.into_iter().filter(|value| !value.is_nan()).collect();
    sorted.sort_by(f64::total_cmp);
    sorted
}

/// d3-array's `quantileSorted`, for ascending numbers without NaN.
pub(crate) fn quantile_sorted(sorted: &[f64], p: f64) -> Option<f64> {
    let (first, last) = (*sorted.first()?, *sorted.last()?);
    if p.is_nan() {
        None
    } else if p <= 0.0 || sorted.len() < 2 {
        Some(first)
    } else if p >= 1.0 {
        Some(last)
    } else {
        let rank = (sorted.len() - 1) as f64 * p;
        let (below, above) = (sorted[rank as usize], sorted[rank as usize + 1]);
        Some(below + (above - below) * (rank - rank.floor()))
    }
}

/// Returns the unbiased sample variance of `values`.
///
/// NaN values are ignored. The result is `None` for fewer than two numbers.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::stats::variance;
///
/// assert_eq!(variance([5.0, 1.0, 2.0, 3.0, 4.0]), Some(2.5));
/// assert_eq!(variance([1.0]), None);
/// ```
pub fn variance(values: impl IntoIterator<Item = f64>) -> Option<f64> {
    let (mut count, mut mean, mut sum) = (0.0, 0.0, 0.0);
    for value in values.into_iter().filter(|value| !value.is_nan()) {
        let delta = value - mean;
        count += 1.0;
        mean += delta / count;
        sum += delta * (value - mean);
    }
    (count > 1.0).then(|| sum / (count - 1.0))
}

/// Returns the sample standard deviation of `values`, the square root of
/// their [`variance`].
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::stats::deviation;
///
/// assert_eq!(deviation([20.0, 3.0]), Some(144.5_f64.sqrt()));
/// assert_eq!(deviation([1.0]), None);
/// ```
pub fn deviation(values: impl IntoIterator<Item = f64>) -> Option<f64> {
    variance(values).map(f64::sqrt)
}

/// What a box plot draws: the quartiles, the whiskers and the outliers of a
/// sample.
///
/// The whiskers follow Tukey's rule. Each reaches to the farthest value
/// within 1.5 times the interquartile range of its quartile. Values past the
/// whiskers are outliers.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::stats::BoxSummary;
///
/// let delays = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 40.0];
/// let summary = BoxSummary::of(delays).unwrap();
/// assert_eq!((summary.q1, summary.median, summary.q3), (3.75, 5.5, 7.25));
/// assert_eq!((summary.low, summary.high), (2.0, 8.0));
/// assert_eq!(summary.outliers, [40.0]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct BoxSummary {
    /// The end of the lower whisker: the smallest value that is not an outlier.
    pub low: f64,
    /// The first quartile, the bottom of the box.
    pub q1: f64,
    /// The median, the line across the box.
    pub median: f64,
    /// The third quartile, the top of the box.
    pub q3: f64,
    /// The end of the upper whisker: the largest value that is not an outlier.
    pub high: f64,
    /// The values past the whiskers, in ascending order.
    pub outliers: Vec<f64>,
}

impl BoxSummary {
    /// Summarizes `values`. NaN values are ignored. The result is `None` for
    /// a sample without numbers.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::BoxSummary;
    ///
    /// let summary = BoxSummary::of([1.0, 2.0, 3.0]).unwrap();
    /// assert_eq!((summary.low, summary.median, summary.high), (1.0, 2.0, 3.0));
    /// assert_eq!(BoxSummary::of([f64::NAN]), None);
    /// ```
    pub fn of(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let sorted = sorted(values);
        let (q1, median, q3) = (
            quantile_sorted(&sorted, 0.25)?,
            quantile_sorted(&sorted, 0.5)?,
            quantile_sorted(&sorted, 0.75)?,
        );
        let reach = 1.5 * (q3 - q1);
        let is_inside = |value: &&f64| (q1 - reach..=q3 + reach).contains(*value);
        Some(Self {
            low: *sorted.iter().find(is_inside)?,
            q1,
            median,
            q3,
            high: *sorted.iter().rfind(is_inside)?,
            outliers: sorted
                .iter()
                .copied()
                .filter(|value| !is_inside(&value))
                .collect(),
        })
    }
}

/// How many bandwidths from a value its kernel still counts. The kernel is `exp(-18)` of its peak there.
const KERNEL_REACH: f64 = 6.0;

/// A smooth estimate of how a sample is distributed: a Gaussian kernel
/// density estimate. A violin plot draws it.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::stats::Density;
///
/// let density = Density::new([1.0, 2.0, 2.0, 3.0]);
/// assert!(density.at(2.0) > density.at(1.0));
/// assert!(density.at(1.0) > density.at(10.0));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Density {
    sample: Vec<f64>,
    bandwidth: f64,
}

impl Density {
    /// Estimates the density of `values`. NaN values are ignored.
    ///
    /// The bandwidth follows Silverman's rule of thumb, as R's `bw.nrd0`
    /// does.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density;
    ///
    /// let density = Density::new([0.0, 0.0, 10.0, 10.0]);
    /// assert!(density.at(0.0) > density.at(5.0));
    /// ```
    pub fn new(values: impl IntoIterator<Item = f64>) -> Self {
        let sample = sorted(values);
        let quartile = |p| quantile_sorted(&sample, p).unwrap_or(0.0);
        let deviation = deviation(sample.iter().copied()).unwrap_or(0.0);
        let spread = [
            deviation.min((quartile(0.75) - quartile(0.25)) / 1.34),
            deviation,
            sample.first().map_or(0.0, |first| first.abs()),
        ]
        .into_iter()
        .find(|&spread| spread > 0.0)
        .unwrap_or(1.0);
        let bandwidth = 0.9 * spread * (sample.len() as f64).powf(-0.2);
        Self { sample, bandwidth }
    }

    /// Sets the standard deviation of the kernel. A wider one gives a
    /// smoother estimate.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density;
    ///
    /// let rough = Density::new([0.0, 10.0]).bandwidth(1.0);
    /// let smooth = Density::new([0.0, 10.0]).bandwidth(5.0);
    /// assert!(rough.at(5.0) < smooth.at(5.0));
    /// ```
    pub fn bandwidth(mut self, bandwidth: f64) -> Self {
        self.bandwidth = bandwidth;
        self
    }

    /// Returns the estimated density at `x`. The density of an empty sample
    /// is 0.
    ///
    /// Only the values within six bandwidths of `x` are added up, so the
    /// time follows the values near `x`. What the others would add is less
    /// than 2e-8 of the kernel's peak.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::TAU;
    ///
    /// use gpui_vis_layout::stats::Density;
    ///
    /// let density = Density::new([4.0]).bandwidth(1.0);
    /// assert_eq!(density.at(4.0), 1.0 / TAU.sqrt());
    /// ```
    pub fn at(&self, x: f64) -> f64 {
        if self.sample.is_empty() {
            return 0.0;
        }
        let kernel = |value: &f64| (-0.5 * ((x - value) / self.bandwidth).powi(2)).exp();
        let reach = KERNEL_REACH * self.bandwidth;
        let from = self.sample.partition_point(|&value| value < x - reach);
        let to = self.sample.partition_point(|&value| value <= x + reach);
        let near = self.sample.get(from..to).unwrap_or(&self.sample);
        let sum: f64 = near.iter().map(kernel).sum();
        sum / (self.sample.len() as f64 * self.bandwidth * TAU.sqrt())
    }

    /// Returns `count` evenly spaced `(x, density)` pairs. They reach three
    /// bandwidths past the sample on both sides, where the density is close
    /// to 0. An empty sample has no curve.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::stats::Density;
    ///
    /// let curve = Density::new([1.0, 2.0, 4.0]).bandwidth(1.0).curve(5);
    /// let xs: Vec<f64> = curve.iter().map(|point| point.0).collect();
    /// assert_eq!(xs, [-2.0, 0.25, 2.5, 4.75, 7.0]);
    /// ```
    pub fn curve(&self, count: usize) -> Vec<(f64, f64)> {
        let (Some(first), Some(last)) = (self.sample.first(), self.sample.last()) else {
            return Vec::new();
        };
        let (low, high) = (first - 3.0 * self.bandwidth, last + 3.0 * self.bandwidth);
        let last_step = count.saturating_sub(1).max(1) as f64;
        (0..count)
            .map(|step| {
                let x = low + (high - low) * step as f64 / last_step;
                (x, self.at(x))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_summary_without_spread_has_no_outliers() {
        let summary = BoxSummary::of([5.0; 4]).unwrap();
        assert_eq!((summary.low, summary.q1, summary.high), (5.0, 5.0, 5.0));
        assert_eq!(summary.outliers, []);
    }

    #[test]
    fn outliers_fall_on_both_sides() {
        let summary = BoxSummary::of([-50.0, 1.0, 2.0, 3.0, 4.0, 5.0, 60.0, 70.0]).unwrap();
        assert_eq!((summary.low, summary.high), (1.0, 5.0));
        assert_eq!(summary.outliers, [-50.0, 60.0, 70.0]);
    }

    #[test]
    fn the_default_bandwidth_is_silvermans() {
        // R 4: bw.nrd0(c(1, 2, 3, 4, 10)) is 0.973584622850636.
        let density = Density::new([1.0, 2.0, 3.0, 4.0, 10.0]);
        assert!((density.bandwidth - 0.973584622850636).abs() < 1e-14);
        // Without spread R falls back to the first value: bw.nrd0(c(3, 3, 3)) is 0.9 * 3 * 3^-0.2.
        let flat = Density::new([3.0; 3]);
        assert_eq!(flat.bandwidth, 0.9 * 3.0 * 3.0_f64.powf(-0.2));
    }

    #[test]
    fn a_density_has_an_area_of_one() {
        let curve = Density::new([1.0, 2.0, 2.5, 7.0, 7.5]).curve(400);
        let width = curve[1].0 - curve[0].0;
        let area: f64 = curve.iter().map(|point| point.1 * width).sum();
        assert!((area - 1.0).abs() < 0.01, "{area}");
    }

    #[test]
    fn a_density_adds_up_only_the_values_near() {
        let sample: Vec<f64> = (0..2000).map(|step| f64::from(step) * 0.01).collect();
        let density = Density::new(sample.iter().copied()).bandwidth(0.05);
        let peak = 1.0 / (0.05 * TAU.sqrt());
        for x in [-1.0, 0.0, 3.337, 19.99, 25.0] {
            let kernel = |value: &f64| (-0.5 * ((x - value) / 0.05_f64).powi(2)).exp();
            let every: f64 = sample.iter().map(kernel).sum();
            let exact = every / (sample.len() as f64 * 0.05 * TAU.sqrt());
            assert!((density.at(x) - exact).abs() < 2e-8 * peak, "{x}");
        }
        assert_eq!(density.at(25.0), 0.0);
        assert!(
            Density::new([1.0, 2.0])
                .bandwidth(f64::NAN)
                .at(1.0)
                .is_nan()
        );
    }

    #[test]
    fn an_empty_sample_has_no_density() {
        let density = Density::new([]);
        assert_eq!(density.at(0.0), 0.0);
        assert_eq!(density.curve(10), []);
    }
}
