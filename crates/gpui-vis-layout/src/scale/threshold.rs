//! Scales from numbers to a few discrete values, after d3-scale's `threshold.js`, `quantize.js` and `quantile.js`.

/// Maps numbers to discrete values by cutting the number line into intervals.
///
/// The three constructors differ in where the cuts come from: given
/// ([`new`](Threshold::new)), evenly spaced over a domain
/// ([`quantize`](Threshold::quantize)), or at the quantiles of a sample
/// ([`quantile`](Threshold::quantile)). They are d3's `scaleThreshold`,
/// `scaleQuantize` and `scaleQuantile`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Threshold;
///
/// let grade = Threshold::new([60.0, 80.0], ["fail", "pass", "merit"]);
/// assert_eq!(grade.get(59.9), Some(&"fail"));
/// assert_eq!(grade.get(80.0), Some(&"merit"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Threshold<V> {
    cuts: Vec<f64>,
    values: Vec<V>,
    /// The lower end of the first extent and the upper end of the last.
    bounds: (f64, f64),
}

impl<V> Threshold<V> {
    /// Creates a scale that changes value at each of `cuts`.
    ///
    /// `cuts` must ascend. A number below the first cut maps to the first
    /// value, and a number at or above the last cut to the last. With n
    /// values, cuts after the first n − 1 are dropped, and with n cuts,
    /// values after the first n + 1 are dropped.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// let size = Threshold::new([10.0, 100.0], ["small", "medium", "large"]);
    /// assert_eq!(size.get(10.0), Some(&"medium"));
    /// assert_eq!(size.extent(2), Some((100.0, f64::INFINITY)));
    /// ```
    pub fn new(cuts: impl IntoIterator<Item = f64>, values: impl IntoIterator<Item = V>) -> Self {
        Self::cut_at(
            cuts.into_iter().collect(),
            values.into_iter().collect(),
            (f64::NEG_INFINITY, f64::INFINITY),
        )
    }

    /// Creates a scale that splits the extent of `data` into one interval of equal width per value.
    ///
    /// Non-finite numbers are ignored. Without any finite number the extent is `(0, 1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// let shade = Threshold::quantize([0.0, 100.0], ["light", "mid", "dark", "black"]);
    /// assert_eq!(shade.cuts(), [25.0, 50.0, 75.0]);
    /// assert_eq!(shade.get(60.0), Some(&"dark"));
    /// ```
    pub fn quantize(
        data: impl IntoIterator<Item = f64>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        let mut extent: Option<(f64, f64)> = None;
        for number in data.into_iter().filter(|number| number.is_finite()) {
            extent = Some(match extent {
                Some((low, high)) => (low.min(number), high.max(number)),
                None => (number, number),
            });
        }
        let (low, high) = extent.unwrap_or((0.0, 1.0));
        let values: Vec<V> = values.into_iter().collect();
        let intervals = values.len() as f64;
        let cuts = (1..values.len())
            .map(|cut| {
                let cut = cut as f64;
                (cut * high + (intervals - cut) * low) / intervals
            })
            .collect();
        Self::cut_at(cuts, values, (low, high))
    }

    /// Creates a scale that gives each value about the same share of `sample`.
    ///
    /// The cuts are the sample's quantiles, by the R-7 method. NaN is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// let incomes = [12.0, 18.0, 25.0, 31.0, 40.0, 52.0, 75.0, 240.0];
    /// let half = Threshold::quantile(incomes, ["lower", "upper"]);
    /// assert_eq!(half.cuts(), [35.5]);
    /// assert_eq!(half.get(75.0), Some(&"upper"));
    /// ```
    pub fn quantile(
        sample: impl IntoIterator<Item = f64>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        let mut sorted: Vec<f64> = sample
            .into_iter()
            .filter(|number| !number.is_nan())
            .collect();
        sorted.sort_by(f64::total_cmp);
        let values: Vec<V> = values.into_iter().collect();
        let (Some(&low), Some(&high)) = (sorted.first(), sorted.last()) else {
            return Self::cut_at(Vec::new(), values, (f64::NAN, f64::NAN));
        };
        let intervals = values.len() as f64;
        let cuts = (1..values.len())
            .map(|cut| {
                // d3-array's `quantileSorted`.
                let rank = (sorted.len() - 1) as f64 * (cut as f64 / intervals);
                let below = sorted[rank.floor() as usize];
                let above = sorted[(rank.floor() as usize + 1).min(sorted.len() - 1)];
                below + (above - below) * (rank - rank.floor())
            })
            .collect();
        Self::cut_at(cuts, values, (low, high))
    }

    fn cut_at(mut cuts: Vec<f64>, mut values: Vec<V>, bounds: (f64, f64)) -> Self {
        cuts.truncate(values.len().saturating_sub(1));
        values.truncate(cuts.len() + 1);
        Self {
            cuts,
            values,
            bounds,
        }
    }

    /// Returns the value for `number`, or `None` for NaN and for a scale without values.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// let sign = Threshold::new([0.0], ["negative", "positive"]);
    /// assert_eq!(sign.get(-3.0), Some(&"negative"));
    /// assert_eq!(sign.get(0.0), Some(&"positive"));
    /// assert_eq!(sign.get(f64::NAN), None);
    /// ```
    pub fn get(&self, number: f64) -> Option<&V> {
        if number.is_nan() {
            return None;
        }
        self.values
            .get(self.cuts.partition_point(|cut| *cut <= number))
    }

    /// Returns the numbers at which the value changes, ascending.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// assert_eq!(Threshold::quantize([0.0, 9.0], ["a", "b", "c"]).cuts(), [3.0, 6.0]);
    /// ```
    pub fn cuts(&self) -> &[f64] {
        &self.cuts
    }

    /// Returns the interval of numbers that map to the value at `index`, or `None` past the last value.
    ///
    /// The lower end belongs to the interval and the upper end to the next one.
    /// The outer ends are infinite for [`new`](Threshold::new), the domain for
    /// [`quantize`](Threshold::quantize), and the smallest and largest sample
    /// for [`quantile`](Threshold::quantile).
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// let third = Threshold::quantize([0.0, 9.0], ["a", "b", "c"]);
    /// assert_eq!(third.extent(1), Some((3.0, 6.0)));
    /// assert_eq!(third.extent(3), None);
    /// ```
    pub fn extent(&self, index: usize) -> Option<(f64, f64)> {
        if index >= self.values.len() {
            return None;
        }
        let low = match index.checked_sub(1) {
            Some(before) => self.cuts[before],
            None => self.bounds.0,
        };
        Some((low, self.cuts.get(index).copied().unwrap_or(self.bounds.1)))
    }

    /// Returns each value with its extent, in ascending order. A legend is drawn from these.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Threshold;
    ///
    /// let half = Threshold::quantize([0.0, 10.0], ["low", "high"]);
    /// let labels: Vec<String> = half
    ///     .entries()
    ///     .map(|((from, to), name)| format!("{name}: {from} to {to}"))
    ///     .collect();
    /// assert_eq!(labels, ["low: 0 to 5", "high: 5 to 10"]);
    /// ```
    pub fn entries(&self) -> impl Iterator<Item = ((f64, f64), V)> + '_
    where
        V: Clone,
    {
        let extents = (0..self.values.len()).filter_map(|index| self.extent(index));
        extents.zip(self.values.iter().cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_cuts_and_extra_values_are_dropped() {
        let short = Threshold::new([1.0, 2.0, 3.0], ["a", "b"]);
        assert_eq!(short.cuts(), [1.0]);
        assert_eq!(short.get(5.0), Some(&"b"));
        let long = Threshold::new([1.0], ["a", "b", "c"]);
        assert_eq!(long.entries().count(), 2);
        assert_eq!(long.extent(2), None);
    }

    #[test]
    fn a_scale_without_values_maps_nothing() {
        let empty = Threshold::<i32>::new([1.0], []);
        assert_eq!(empty.get(0.0), None);
        assert!(empty.cuts().is_empty());
    }

    #[test]
    fn one_value_covers_the_whole_domain() {
        let one = Threshold::quantize([2.0, 4.0], ["all"]);
        assert_eq!(one.extent(0), Some((2.0, 4.0)));
        assert_eq!(one.get(-9.0), Some(&"all"));
    }

    #[test]
    fn quantize_without_finite_data_covers_the_unit_interval() {
        let s = Threshold::quantize([f64::NAN, f64::INFINITY], [0, 1]);
        assert_eq!(s.cuts(), [0.5]);
    }

    #[test]
    fn quantile_of_an_empty_sample_maps_every_number_to_the_first_value() {
        let s = Threshold::quantile([], ["a", "b"]);
        assert_eq!(s.get(7.0), Some(&"a"));
        assert!(s.cuts().is_empty());
    }

    #[test]
    fn quantile_of_one_number_cuts_at_that_number() {
        let s = Threshold::quantile([5.0], ["a", "b", "c"]);
        assert_eq!(s.cuts(), [5.0, 5.0]);
        assert_eq!(s.get(4.9), Some(&"a"));
        assert_eq!(s.get(5.0), Some(&"c"));
    }
}
