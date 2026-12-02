//! Summaries of a sample of numbers.
//!
//! After d3-array's `quantile.js`, `variance.js` and `deviation.js`.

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
