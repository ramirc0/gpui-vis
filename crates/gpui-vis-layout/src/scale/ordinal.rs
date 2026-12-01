//! The ordinal scale, after d3-scale's `ordinal.js`.

use std::{borrow::Borrow, collections::HashMap, hash::Hash, ops::Index};

/// Distinct keys in the order they first appeared, with the index of each.
#[derive(Clone, Debug)]
pub(super) struct Domain<K> {
    keys: Vec<K>,
    indexes: HashMap<K, usize>,
}

impl<K: PartialEq> PartialEq for Domain<K> {
    fn eq(&self, other: &Self) -> bool {
        self.keys == other.keys
    }
}

impl<K: Clone + Eq + Hash> Domain<K> {
    pub(super) fn new(keys: impl IntoIterator<Item = K>) -> Self {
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
        }
    }

    pub(super) fn keys(&self) -> &[K] {
        &self.keys
    }

    pub(super) fn index_of<Q>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.indexes.get(key).copied()
    }
}

/// Maps each key to a value, such as a category to its color.
///
/// The values repeat from the start when there are more keys than values.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Ordinal;
///
/// let color = Ordinal::new(["apples", "pears", "plums"], ["red", "green"]);
/// assert_eq!(color["pears"], "green");
/// assert_eq!(color["plums"], "red");
/// assert_eq!(color.get("figs"), None);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Ordinal<K, V> {
    domain: Domain<K>,
    values: Vec<V>,
    unknown: Option<V>,
}

impl<K: Clone + Eq + Hash, V> Ordinal<K, V> {
    /// Creates a scale that pairs the distinct `keys`, in order of first appearance, with `values`.
    ///
    /// Unlike d3's, the scale does not grow when it is asked for a new key.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Ordinal;
    ///
    /// let size = Ordinal::new(["s", "m", "s", "l"], [4.0, 6.0, 9.0]);
    /// assert_eq!(size.domain(), ["s", "m", "l"]);
    /// assert_eq!(size["l"], 9.0);
    /// ```
    pub fn new(keys: impl IntoIterator<Item = K>, values: impl IntoIterator<Item = V>) -> Self {
        Self {
            domain: Domain::new(keys),
            values: values.into_iter().collect(),
            unknown: None,
        }
    }

    /// Sets the value for keys outside the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Ordinal;
    ///
    /// let color = Ordinal::new(["yes", "no"], ["green", "red"]).unknown("gray");
    /// assert_eq!(color["maybe"], "gray");
    /// ```
    pub fn unknown(mut self, value: V) -> Self {
        self.unknown = Some(value);
        self
    }

    /// Returns the distinct keys, in order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Ordinal;
    ///
    /// assert_eq!(Ordinal::new([2, 1, 2], ["a", "b"]).domain(), [2, 1]);
    /// ```
    pub fn domain(&self) -> &[K] {
        self.domain.keys()
    }

    /// Returns the values, as given.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Ordinal;
    ///
    /// assert_eq!(Ordinal::new([1], ["a", "b"]).values(), ["a", "b"]);
    /// ```
    pub fn values(&self) -> &[V] {
        &self.values
    }

    /// Returns the value of `key`.
    ///
    /// A key outside the domain gives the [`unknown`](Ordinal::unknown) value,
    /// or `None` without one. A scale without values gives `None` for every key in the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Ordinal;
    ///
    /// let rank = Ordinal::new(["gold", "silver"], [1, 2]);
    /// assert_eq!(rank.get("silver"), Some(&2));
    /// assert_eq!(rank.get("bronze"), None);
    /// ```
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        match self.domain.index_of(key) {
            Some(_) if self.values.is_empty() => None,
            Some(index) => Some(&self.values[index % self.values.len()]),
            None => self.unknown.as_ref(),
        }
    }

    /// Returns each key with its value, in key order. A legend is drawn from these.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Ordinal;
    ///
    /// let color = Ordinal::new(["a", "b", "c"], ["red", "blue"]);
    /// let entries: Vec<_> = color.entries().collect();
    /// assert_eq!(entries, [("a", "red"), ("b", "blue"), ("c", "red")]);
    /// ```
    pub fn entries(&self) -> impl Iterator<Item = (K, V)> + '_
    where
        V: Clone,
    {
        let values = self.values.iter().cycle().cloned();
        self.domain.keys().iter().cloned().zip(values)
    }
}

impl<K, V, Q> Index<&Q> for Ordinal<K, V>
where
    K: Borrow<Q> + Clone + Eq + Hash,
    Q: Eq + Hash + ?Sized,
{
    type Output = V;

    /// Returns the value of `key`, as [`Ordinal::get`] does.
    ///
    /// # Panics
    ///
    /// Panics when `get` returns `None`: the key is outside the domain and the
    /// scale has no `unknown` value, or the scale has no values.
    fn index(&self, key: &Q) -> &V {
        self.get(key)
            .expect("the key is in the domain, or the scale has an unknown value")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_without_values_maps_nothing() {
        let s = Ordinal::<&str, i32>::new(["a"], []);
        assert_eq!(s.get("a"), None);
        assert_eq!(s.entries().count(), 0);
    }

    #[test]
    #[should_panic(expected = "the key is in the domain")]
    fn indexing_an_unknown_key_panics() {
        let s = Ordinal::new(["a"], [1]);
        let _ = s["b"];
    }

    #[test]
    fn owned_keys_can_be_looked_up_by_a_borrowed_form() {
        let s = Ordinal::new([String::from("a")], [1]);
        assert_eq!(s["a"], 1);
        assert_eq!(s[&String::from("a")], 1);
    }
}
