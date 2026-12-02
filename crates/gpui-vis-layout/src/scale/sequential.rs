//! Scales from numbers to an interpolated value such as a color, after
//! d3-scale's `sequential.js` and `diverging.js`.

/// Returns the smallest and largest finite value, or `(0, 1)` without one.
fn extent(values: impl IntoIterator<Item = f64>) -> (f64, f64) {
    let mut finite = values.into_iter().filter(|value| value.is_finite());
    match finite.next() {
        Some(first) => finite.fold((first, first), |(low, high), value| {
            (low.min(value), high.max(value))
        }),
        None => (0.0, 1.0),
    }
}

/// Maps a numeric domain to the values of an interpolator, such as the
/// colors of a ramp.
///
/// The interpolator receives 0 for the smallest domain value and 1 for the
/// largest.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Sequential;
///
/// let shade = |t: f64| format!("gray {:.0}%", 100.0 * t);
/// let heat = Sequential::new([20.0, 35.0, 80.0], shade);
/// assert_eq!(heat.get(50.0).as_deref(), Some("gray 50%"));
/// assert_eq!(heat.get(f64::NAN), None);
/// ```
#[derive(Clone, Copy)]
pub struct Sequential<F> {
    domain: (f64, f64),
    clamped: bool,
    interpolate: F,
}

impl<V, F: Fn(f64) -> V> Sequential<F> {
    /// Creates a scale from the extent of `values`. Values that are not
    /// finite are ignored. Without any finite value the domain is `(0, 1)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Sequential;
    ///
    /// let scale = Sequential::new([10.0, 30.0, 20.0], |t| t);
    /// assert_eq!(scale.domain(), (10.0, 30.0));
    /// assert_eq!(scale.get(15.0), Some(0.25));
    /// ```
    pub fn new(values: impl IntoIterator<Item = f64>, interpolate: F) -> Self {
        Self {
            domain: extent(values),
            clamped: false,
            interpolate,
        }
    }

    /// Keeps the interpolator's input between 0 and 1 for numbers outside
    /// the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Sequential;
    ///
    /// let scale = Sequential::new([0.0, 10.0], |t| t);
    /// assert_eq!(scale.get(15.0), Some(1.5));
    /// assert_eq!(scale.clamped().get(15.0), Some(1.0));
    /// ```
    pub fn clamped(mut self) -> Self {
        self.clamped = true;
        self
    }

    /// Returns the smallest and largest domain values.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Sequential;
    ///
    /// assert_eq!(Sequential::new([4.0, 1.0, 2.0], |t| t).domain(), (1.0, 4.0));
    /// ```
    pub fn domain(&self) -> (f64, f64) {
        self.domain
    }

    /// Returns the interpolator's value for `number`, or `None` for NaN.
    ///
    /// A domain of zero width maps every number to the interpolator's
    /// middle.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Sequential;
    ///
    /// let scale = Sequential::new([-1.2, 2.4], |t| t);
    /// assert_eq!(scale.get(0.6), Some(0.5));
    /// assert_eq!(Sequential::new([2.0], |t| t).get(7.0), Some(0.5));
    /// ```
    pub fn get(&self, number: f64) -> Option<V> {
        if number.is_nan() {
            return None;
        }
        let (low, high) = self.domain;
        let fraction = if low == high {
            0.5
        } else {
            (number - low) * (1.0 / (high - low))
        };
        Some((self.interpolate)(clamp(fraction, self.clamped)))
    }
}

/// Maps a numeric domain with a meaningful middle, such as zero, to the
/// values of an interpolator.
///
/// The interpolator receives 0 for the smallest domain value, 0.5 for the
/// middle and 1 for the largest. Each side has its own slope.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Diverging;
///
/// let change = Diverging::new([-10.0, 40.0], 0.0, |t| t);
/// assert_eq!(change.get(-5.0), Some(0.25));
/// assert_eq!(change.get(0.0), Some(0.5));
/// assert_eq!(change.get(20.0), Some(0.75));
/// ```
#[derive(Clone, Copy)]
pub struct Diverging<F> {
    domain: (f64, f64, f64),
    clamped: bool,
    interpolate: F,
}

impl<V, F: Fn(f64) -> V> Diverging<F> {
    /// Creates a scale from the extent of `values`, widened to hold
    /// `middle`. Values that are not finite are ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Diverging;
    ///
    /// let scale = Diverging::new([3.0, -1.0, 8.0], 0.0, |t| t);
    /// assert_eq!(scale.domain(), (-1.0, 0.0, 8.0));
    /// assert_eq!(Diverging::new([3.0, 8.0], 0.0, |t| t).domain(), (0.0, 0.0, 8.0));
    /// ```
    pub fn new(values: impl IntoIterator<Item = f64>, middle: f64, interpolate: F) -> Self {
        let (low, high) = extent(values.into_iter().chain([middle]));
        Self {
            domain: (low, middle, high),
            clamped: false,
            interpolate,
        }
    }

    /// Keeps the interpolator's input between 0 and 1 for numbers outside
    /// the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Diverging;
    ///
    /// let scale = Diverging::new([-1.0, 1.0], 0.0, |t| t);
    /// assert_eq!(scale.get(-3.0), Some(-1.0));
    /// assert_eq!(scale.clamped().get(-3.0), Some(0.0));
    /// ```
    pub fn clamped(mut self) -> Self {
        self.clamped = true;
        self
    }

    /// Returns the smallest, the middle and the largest domain value.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Diverging;
    ///
    /// assert_eq!(Diverging::new([-2.0, 6.0], 1.0, |t| t).domain(), (-2.0, 1.0, 6.0));
    /// ```
    pub fn domain(&self) -> (f64, f64, f64) {
        self.domain
    }

    /// Returns the interpolator's value for `number`, or `None` for NaN.
    ///
    /// A side of zero width maps every number on it to the interpolator's
    /// middle.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Diverging;
    ///
    /// let scale = Diverging::new([-1.2, 2.4], 0.0, |t| t);
    /// assert_eq!(scale.get(0.6), Some(0.625));
    /// assert_eq!(scale.get(f64::NAN), None);
    /// ```
    pub fn get(&self, number: f64) -> Option<V> {
        if number.is_nan() {
            return None;
        }
        let (low, middle, high) = self.domain;
        let slope = |from: f64, to: f64| if from == to { 0.0 } else { 0.5 / (to - from) };
        let slope = if number < middle {
            slope(low, middle)
        } else {
            slope(middle, high)
        };
        let fraction = 0.5 + (number - middle) * slope;
        Some((self.interpolate)(clamp(fraction, self.clamped)))
    }
}

fn clamp(fraction: f64, clamped: bool) -> f64 {
    if clamped {
        fraction.clamp(0.0, 1.0)
    } else {
        fraction
    }
}
