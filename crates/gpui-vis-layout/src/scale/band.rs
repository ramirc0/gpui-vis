//! The band scale, after d3-scale's `band.js`.

use std::{borrow::Borrow, collections::HashMap, fmt::Display, hash::Hash};

use super::{Positional, Tick};
use crate::javascript;

/// Divides a range into one band per key, for bars and other categorical marks.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Band;
///
/// let x = Band::new(["Mon", "Tue", "Wed"], (0.0, 120.0)).padding(0.2);
/// assert_eq!(x.at("Tue"), 45.0);
/// assert_eq!(x.bandwidth(), 30.0);
/// assert_eq!(x.center("Tue"), 60.0);
/// ```
#[derive(Clone, Debug)]
pub struct Band<K> {
    keys: Vec<K>,
    indexes: HashMap<K, usize>,
    range: (f64, f64),
    padding_inner: f64,
    padding_outer: f64,
    align: f64,
    rounded: bool,
    /// Whether this is a point scale, where `padding` sets the outer padding only.
    points: bool,
}

impl<K: PartialEq> PartialEq for Band<K> {
    /// Compares everything but `indexes`, which follows from the keys.
    fn eq(&self, other: &Self) -> bool {
        self.keys == other.keys
            && self.range == other.range
            && self.padding_inner == other.padding_inner
            && self.padding_outer == other.padding_outer
            && self.align == other.align
            && self.rounded == other.rounded
            && self.points == other.points
    }
}

impl<K: Clone + Eq + Hash> Band<K> {
    /// Creates a scale with one band per distinct key, in the order the keys first appear.
    ///
    /// The first key's band starts at `range.0`. Bands touch until a padding is set.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b", "a", "c"], (0.0, 120.0));
    /// assert_eq!(x.domain(), ["a", "b", "c"]);
    /// assert_eq!(x.at("b"), 40.0);
    /// ```
    pub fn new(keys: impl IntoIterator<Item = K>, range: (f64, f64)) -> Self {
        let mut distinct = Vec::new();
        let mut indexes = HashMap::new();
        for key in keys {
            if !indexes.contains_key(&key) {
                indexes.insert(key.clone(), distinct.len());
                distinct.push(key);
            }
        }
        Self {
            keys: distinct,
            indexes,
            range,
            padding_inner: 0.0,
            padding_outer: 0.0,
            align: 0.5,
            rounded: false,
            points: false,
        }
    }

    /// Creates a point scale: bands of zero width, spread from one end of the range to the other.
    ///
    /// Use it for dots and lines over categories. On a point scale,
    /// [`Band::padding`] sets only the space before the first point and after the last.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::points(["low", "mid", "high"], (0.0, 100.0));
    /// assert_eq!(x.at("mid"), 50.0);
    /// assert_eq!(x.bandwidth(), 0.0);
    /// assert_eq!(x.padding(0.5).at("low"), 16.666666666666664);
    /// ```
    pub fn points(keys: impl IntoIterator<Item = K>, range: (f64, f64)) -> Self {
        Self {
            padding_inner: 1.0,
            points: true,
            ..Self::new(keys, range)
        }
    }

    /// Sets the gap between bands and the gap at both ends, as a share of the step.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b"], (0.0, 100.0)).padding(0.5);
    /// assert_eq!(x.step(), 40.0);
    /// assert_eq!(x.bandwidth(), 20.0);
    /// assert_eq!(x.at("a"), 20.0);
    /// ```
    pub fn padding(mut self, share: f64) -> Self {
        if !self.points {
            self.padding_inner = share.min(1.0);
        }
        self.padding_outer = share;
        self
    }

    /// Sets the gap between bands, as a share of the step. Values above 1 count as 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b"], (0.0, 100.0)).padding_inner(0.5);
    /// assert_eq!(x.at("a"), 0.0);
    /// assert_eq!(x.bandwidth(), 33.333333333333336);
    /// ```
    pub fn padding_inner(mut self, share: f64) -> Self {
        self.padding_inner = share.min(1.0);
        self
    }

    /// Sets the gap before the first band and after the last, as a share of the step.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b"], (0.0, 120.0)).padding_outer(0.5);
    /// assert_eq!(x.at("a"), 20.0);
    /// assert_eq!(x.bandwidth(), x.step());
    /// ```
    pub fn padding_outer(mut self, share: f64) -> Self {
        self.padding_outer = share;
        self
    }

    /// Sets how leftover space is split between the two ends, from 0 to 1.
    ///
    /// The default, 0.5, centers the bands. 0 moves them to the start of the range.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b"], (0.0, 120.0)).padding_outer(0.5);
    /// assert_eq!(x.clone().align(0.0).at("a"), 0.0);
    /// assert_eq!(x.align(1.0).at("a"), 40.0);
    /// ```
    pub fn align(mut self, align: f64) -> Self {
        self.align = align.clamp(0.0, 1.0);
        self
    }

    /// Makes the start and the width of each band a whole number.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b", "c"], (0.0, 100.0)).rounded();
    /// assert_eq!(x.at("b"), 34.0);
    /// assert_eq!(x.bandwidth(), 33.0);
    /// ```
    pub fn rounded(mut self) -> Self {
        self.rounded = true;
        self
    }

    /// Returns the distinct keys, in order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// assert_eq!(Band::new([3, 1, 3, 2], (0.0, 1.0)).domain(), [3, 1, 2]);
    /// ```
    pub fn domain(&self) -> &[K] {
        &self.keys
    }

    /// Returns the two ends of the range. The first key sits nearest the first end.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// assert_eq!(Band::new(["a"], (300.0, 0.0)).range(), (300.0, 0.0));
    /// ```
    pub fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Returns the width of each band.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// assert_eq!(Band::new(["a", "b", "c"], (0.0, 120.0)).bandwidth(), 40.0);
    /// ```
    pub fn bandwidth(&self) -> f64 {
        self.layout().2
    }

    /// Returns the distance between the starts of adjacent bands.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// assert_eq!(Band::new(["a", "b"], (0.0, 960.0)).padding(0.5).step(), 384.0);
    /// ```
    pub fn step(&self) -> f64 {
        self.layout().1
    }

    /// Returns where the band of `key` starts: its smaller coordinate. A key outside the domain gives NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let y = Band::new(["a", "b"], (100.0, 0.0));
    /// assert_eq!(y.at("a"), 50.0);
    /// assert_eq!(y.at("b"), 0.0);
    /// assert!(y.at("c").is_nan());
    /// ```
    pub fn at<Q>(&self, key: &Q) -> f64
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let Some(&index) = self.indexes.get(key) else {
            return f64::NAN;
        };
        let (start, step, _) = self.layout();
        start + step * self.slot(index) as f64
    }

    /// Returns the middle of the band of `key`. A key outside the domain gives NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// assert_eq!(Band::new(["a", "b"], (0.0, 100.0)).center("b"), 75.0);
    /// ```
    pub fn center<Q>(&self, key: &Q) -> f64
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.at(key) + self.bandwidth() / 2.0
    }

    /// Returns the key whose band is nearest to `position`, or `None` outside the bands.
    ///
    /// Each band also owns half of the gap on either side of it. d3 has no counterpart.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Band;
    ///
    /// let x = Band::new(["a", "b", "c"], (0.0, 120.0)).padding_inner(0.5);
    /// assert_eq!(x.invert(50.0), Some(&"b"));
    /// assert_eq!(x.invert(119.0), Some(&"c"));
    /// assert_eq!(x.invert(-20.0), None);
    /// ```
    pub fn invert(&self, position: f64) -> Option<&K> {
        let (start, step, bandwidth) = self.layout();
        let slot = ((position - start + (step - bandwidth) / 2.0) / step).floor();
        if !(slot >= 0.0 && slot < self.keys.len() as f64) {
            return None;
        }
        self.keys.get(self.slot(slot as usize))
    }

    /// Maps a key's index to its place counted from the low end of the range, and back.
    fn slot(&self, index: usize) -> usize {
        if self.range.1 < self.range.0 {
            self.keys.len() - 1 - index
        } else {
            index
        }
    }

    /// Returns the start of the lowest band, the step and the bandwidth.
    fn layout(&self) -> (f64, f64, f64) {
        let count = self.keys.len() as f64;
        let (low, high) = if self.range.1 < self.range.0 {
            (self.range.1, self.range.0)
        } else {
            self.range
        };
        let mut step =
            (high - low) / (count - self.padding_inner + self.padding_outer * 2.0).max(1.0);
        if self.rounded {
            step = step.floor();
        }
        let mut start = low + (high - low - step * (count - self.padding_inner)) * self.align;
        let mut bandwidth = step * (1.0 - self.padding_inner);
        if self.rounded {
            start = javascript::round(start);
            bandwidth = javascript::round(bandwidth);
        }
        (start, step, bandwidth)
    }
}

impl<K: Clone + Eq + Hash + Display> Positional for Band<K> {
    type Value = K;

    fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Returns one tick per key, at the middle of its band. `count` is ignored.
    fn ticks(&self, _count: usize) -> Vec<Tick<K>> {
        let (start, step, bandwidth) = self.layout();
        self.keys
            .iter()
            .enumerate()
            .map(|(index, key)| Tick {
                value: key.clone(),
                position: start + step * self.slot(index) as f64 + bandwidth / 2.0,
                label: key.to_string(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invert_gives_each_band_half_of_the_gaps_beside_it() {
        let x = Band::new(["a", "b", "c"], (0.0, 120.0)).padding_inner(0.5);
        assert_eq!(x.step(), 48.0);
        assert_eq!(x.bandwidth(), 24.0);
        assert_eq!(x.invert(-12.1), None);
        assert_eq!(x.invert(-11.9), Some(&"a"));
        assert_eq!(x.invert(35.9), Some(&"a"));
        assert_eq!(x.invert(36.1), Some(&"b"));
        assert_eq!(x.invert(131.9), Some(&"c"));
        assert_eq!(x.invert(132.1), None);
        assert_eq!(x.invert(f64::NAN), None);
    }

    #[test]
    fn invert_follows_a_descending_range() {
        let y = Band::new(["a", "b", "c"], (120.0, 0.0));
        assert_eq!(y.invert(10.0), Some(&"c"));
        assert_eq!(y.invert(110.0), Some(&"a"));
        assert_eq!(Band::<&str>::new([], (0.0, 1.0)).invert(0.5), None);
    }

    #[test]
    fn keys_can_be_looked_up_by_a_borrowed_form() {
        let x = Band::new([String::from("a"), String::from("b")], (0.0, 10.0));
        assert_eq!(x.at("b"), 5.0);
        assert_eq!(x.at(&String::from("b")), 5.0);
    }

    #[test]
    fn ticks_sit_at_band_centers_in_key_order() {
        let x = Band::new(["a", "b"], (100.0, 0.0));
        let ticks = Positional::ticks(&x, 10);
        assert_eq!(ticks[0].position, 75.0);
        assert_eq!(ticks[1].position, 25.0);
        assert_eq!(ticks[1].label, "b");
        assert_eq!(ticks[1].value, "b");
    }
}
