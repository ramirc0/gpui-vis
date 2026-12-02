//! Bins group data by value into consecutive intervals, as a histogram does.
//!
//! After d3-array's `bin.js` and `threshold/`.

use std::f64::consts::LN_2;

use crate::scale::{nice, tick_increment, ticks};
use crate::stats;

/// Sorts data into consecutive intervals.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::bin::Bins;
///
/// let bins = Bins::new().of([0.0, 0.0, 0.0, 10.0, 20.0, 20.0], |&value| value);
/// let counts: Vec<usize> = bins.iter().map(|bin| bin.items.len()).collect();
/// assert_eq!(counts, [3, 0, 1, 0, 2]);
/// assert_eq!((bins[0].x0, bins[0].x1), (0.0, 5.0));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bins {
    domain: Option<(f64, f64)>,
    thresholds: Thresholds,
}

/// Where the edges between bins fall.
///
/// The three rules and [`Thresholds::Count`] give a number of bins to aim
/// for. The edges are then round numbers, as the ticks of an axis are, so the
/// number of bins can differ.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::bin::{Bins, Thresholds};
///
/// let data = [0.0, 0.0, 0.0, 10.0, 30.0, 30.0];
/// let edges = |thresholds| -> Vec<f64> {
///     let bins = Bins::new().thresholds(thresholds).of(data, |&value| value);
///     bins.iter().map(|bin| bin.x1).collect()
/// };
/// assert_eq!(edges(Thresholds::Count(3)), [10.0, 20.0, 30.0, 40.0]);
/// assert_eq!(edges(Thresholds::Cuts(vec![10.0, 20.0])), [10.0, 20.0, 30.0]);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Thresholds {
    /// Sturges' formula: one bin more than the base-2 logarithm of the
    /// number of values.
    #[default]
    Sturges,
    /// Scott's rule, from the standard deviation. It suits data that is
    /// roughly normal.
    Scott,
    /// The Freedman-Diaconis rule, from the interquartile range. Outliers
    /// sway it less than they sway Scott's rule.
    FreedmanDiaconis,
    /// About this many bins.
    Count(usize),
    /// These edges, in any order. Edges outside the domain are dropped.
    Cuts(Vec<f64>),
}

/// One interval and the data that fell into it.
///
/// The interval includes `x0` and excludes `x1`. The last bin also includes
/// its `x1`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::bin::Bins;
///
/// let ages = [("Ada", 36.0), ("Alan", 41.0), ("Grace", 85.0)];
/// let bins = Bins::new().domain((0.0, 100.0)).of(ages, |person| person.1);
/// let first = &bins[0];
/// assert_eq!((first.x0, first.x1), (0.0, 50.0));
/// assert_eq!(first.items, [("Ada", 36.0), ("Alan", 41.0)]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Bin<T> {
    /// The lower edge.
    pub x0: f64,
    /// The upper edge.
    pub x1: f64,
    /// The data in the interval, in input order.
    pub items: Vec<T>,
}

impl Bins {
    /// Creates bins that span the data, with round edges, by Sturges'
    /// formula.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::bin::Bins;
    ///
    /// let bins = Bins::new().of([9.8, 10.0, 11.0, 12.0, 13.0, 13.2], |&value| value);
    /// let edges: Vec<f64> = bins.iter().map(|bin| bin.x0).collect();
    /// assert_eq!(edges, [9.0, 10.0, 11.0, 12.0, 13.0]);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the span to bin, as `(low, high)`. Data outside it is left out.
    /// Without a domain the bins span the data, widened to round numbers.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::bin::Bins;
    ///
    /// let bins = Bins::new().domain((0.0, 20.0)).of([1.0, 2.0, 2.0, 10.0, 18.0, 18.0, 25.0], |&value| value);
    /// assert_eq!(bins.len(), 4);
    /// assert_eq!(bins[3].items, [18.0, 18.0]);
    /// ```
    pub fn domain(mut self, domain: (f64, f64)) -> Self {
        self.domain = Some(domain);
        self
    }

    /// Sets where the edges between bins fall.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::bin::{Bins, Thresholds};
    ///
    /// let bins = Bins::new().domain((0.0, 1.0)).thresholds(Thresholds::Count(5));
    /// assert_eq!(bins.of([0.5], |&value| value).len(), 5);
    /// ```
    pub fn thresholds(mut self, thresholds: Thresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Returns the bins of `data`, in ascending order. `value` reads the
    /// number to bin by.
    ///
    /// A datum whose value is NaN is left out. The result is empty when
    /// there is no domain and no datum has a number.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::bin::Bins;
    ///
    /// let words = ["a", "to", "be", "or", "not", "queue"];
    /// let bins = Bins::new().of(words, |word| word.len() as f64);
    /// assert_eq!(bins[1].items, ["to", "be", "or"]);
    /// ```
    pub fn of<T>(
        &self,
        data: impl IntoIterator<Item = T>,
        value: impl Fn(&T) -> f64,
    ) -> Vec<Bin<T>> {
        let data: Vec<T> = data.into_iter().collect();
        let values: Vec<f64> = data.iter().map(value).collect();
        let numbers = || values.iter().copied().filter(|value| !value.is_nan());
        let extent = || {
            let low = numbers().reduce(f64::min)?;
            Some((low, numbers().fold(low, f64::max)))
        };
        let Some((mut x0, mut x1)) = self.domain.or_else(extent) else {
            return Vec::new();
        };

        // The increment of the edges when they are uniform and start at `x0`.
        // Values are then binned by division, which is exact where a search
        // over rounded edges is not.
        let mut increment = None;
        let mut cuts = match &self.thresholds {
            Thresholds::Cuts(cuts) => {
                let mut cuts = cuts.clone();
                cuts.sort_by(f64::total_cmp);
                cuts
            }
            rule => {
                let count = rule.count(&values, x0, x1);
                let largest = x1;
                if self.domain.is_none() {
                    (x0, x1) = nice(x0, x1, count);
                }
                let mut cuts = ticks(x0, x1, count);
                if cuts.first().is_some_and(|&first| first <= x0) {
                    increment = Some(tick_increment(x0, x1, count));
                }
                // An edge on the upper bound would leave a last bin without
                // width. Add one more step past the data, or drop the edge.
                if cuts.last().is_some_and(|&last| last >= x1) {
                    if largest >= x1 && self.domain.is_none() {
                        let step = tick_increment(x0, x1, count);
                        if step.is_finite() && step > 0.0 {
                            x1 = ((x1 / step).floor() + 1.0) * step;
                        } else if step.is_finite() && step < 0.0 {
                            x1 = ((x1 * -step).ceil() + 1.0) / -step;
                        }
                    } else {
                        cuts.pop();
                    }
                }
                cuts
            }
        };
        let inside = cuts.iter().take_while(|&&cut| cut <= x0).count();
        cuts.drain(..inside);
        while cuts.last().is_some_and(|&last| last > x1) {
            cuts.pop();
        }

        let last = cuts.len();
        let mut bins: Vec<Bin<T>> = (0..=last)
            .map(|at| Bin {
                x0: if at > 0 { cuts[at - 1] } else { x0 },
                x1: if at < last { cuts[at] } else { x1 },
                items: Vec::new(),
            })
            .collect();
        let increment = increment.filter(|step| step.is_finite() && *step != 0.0);
        for (datum, x) in data.into_iter().zip(values) {
            if !(x0 <= x && x <= x1) {
                continue;
            }
            let at = match increment {
                Some(step) if step > 0.0 => ((x - x0) / step).floor() as usize,
                Some(step) => {
                    // A negative increment is the inverse of the step. The
                    // product can round down by one bin.
                    let at = ((x0 - x) * step).floor() as usize;
                    at + usize::from(cuts.get(at).is_some_and(|&cut| cut <= x))
                }
                None => cuts.partition_point(|&cut| cut <= x),
            };
            bins[at.min(last)].items.push(datum);
        }
        bins
    }
}

impl Thresholds {
    /// Returns the number of bins to aim for between `low` and `high`. `Cuts` has none.
    fn count(&self, values: &[f64], low: f64, high: f64) -> f64 {
        let numbers = || values.iter().copied().filter(|value| !value.is_nan());
        let size = numbers().count() as f64;
        match self {
            Self::Sturges => ((size.ln() / LN_2).ceil() + 1.0).max(1.0),
            Self::Scott => match stats::deviation(numbers()) {
                Some(deviation) if deviation != 0.0 => {
                    ((high - low) * size.cbrt() / (3.49 * deviation)).ceil()
                }
                _ => 1.0,
            },
            Self::FreedmanDiaconis => {
                let sorted = stats::sorted(numbers());
                let quartile = |p| stats::quantile_sorted(&sorted, p).unwrap_or(f64::NAN);
                let range = quartile(0.75) - quartile(0.25);
                if range.is_nan() || range == 0.0 {
                    1.0
                } else {
                    ((high - low) / (2.0 * range * size.powf(-1.0 / 3.0))).ceil()
                }
            }
            Self::Count(count) => *count as f64,
            Self::Cuts(_) => f64::NAN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAN: f64 = f64::NAN;

    // d3-array v3.2.5 `test/threshold/sturges-test.js`.
    #[test]
    fn sturges_returns_the_expected_result() {
        assert_eq!(
            Thresholds::Sturges.count(&[4.0, 3.0, 2.0, 1.0, NAN], 1.0, 4.0),
            3.0
        );
        assert_eq!(Thresholds::Sturges.count(&[1.0], 1.0, 4.0), 1.0);
        assert_eq!(Thresholds::Sturges.count(&[], 1.0, 4.0), 1.0);
    }

    // d3-array v3.2.5 `test/threshold/scott-test.js` and `freedmanDiaconic-test.js`.
    #[test]
    fn scott_and_freedman_diaconis_return_the_expected_result() {
        for rule in [Thresholds::Scott, Thresholds::FreedmanDiaconis] {
            assert_eq!(rule.count(&[4.0, 3.0, 2.0, 1.0, NAN], 1.0, 4.0), 2.0);
            assert_eq!(rule.count(&[1.0, 1.0, 1.0, 1.0], 1.0, 4.0), 1.0);
            assert_eq!(rule.count(&[1.0], 1.0, 4.0), 1.0);
            assert_eq!(rule.count(&[], 1.0, 4.0), 1.0);
        }
    }

    #[test]
    fn cuts_in_any_order_give_the_bins_of_sorted_cuts() {
        let data = [1.0, 12.0, 25.0, 38.0];
        let bins = |cuts: &[f64]| {
            Bins::new()
                .thresholds(Thresholds::Cuts(cuts.to_vec()))
                .of(data, |&value| value)
        };
        assert_eq!(bins(&[30.0, 10.0, 20.0]), bins(&[10.0, 20.0, 30.0]));
        assert!(bins(&[30.0, 10.0, 20.0]).iter().all(|bin| bin.x0 < bin.x1));
    }

    #[test]
    fn data_without_a_number_has_no_bins_unless_a_domain_is_set() {
        assert_eq!(Bins::new().of([NAN], |&value| value), []);
        let bins = Bins::new().domain((0.0, 1.0)).of([NAN], |&value| value);
        assert_eq!(bins.len(), 1);
        assert!(bins.iter().all(|bin| bin.items.is_empty()));
    }

    #[test]
    fn cuts_outside_the_domain_are_dropped() {
        let cuts = Thresholds::Cuts(vec![-5.0, 0.0, 5.0, 10.0, 15.0]);
        let bins = Bins::new()
            .domain((0.0, 10.0))
            .thresholds(cuts)
            .of([7.0], |&value| value);
        let edges: Vec<(f64, f64)> = bins.iter().map(|bin| (bin.x0, bin.x1)).collect();
        assert_eq!(edges, [(0.0, 5.0), (5.0, 10.0), (10.0, 10.0)]);
    }

    #[test]
    fn rules_give_whole_bins() {
        let data: Vec<f64> = (0..100).map(|step| f64::from(step * step % 37)).collect();
        for rule in [Thresholds::Scott, Thresholds::FreedmanDiaconis] {
            let bins = Bins::new()
                .thresholds(rule)
                .of(data.clone(), |&value| value);
            assert_eq!(bins.iter().map(|bin| bin.items.len()).sum::<usize>(), 100);
            assert!(bins.len() > 2);
        }
    }
}
