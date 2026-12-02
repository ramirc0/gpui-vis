//! After d3-shape's `pie.js`.

use std::f64::consts::TAU;

use super::Sector;

/// Divides a turn among values, in proportion to them: the angles of a pie
/// or donut chart.
///
/// # Examples
///
/// ```
/// use std::f64::consts::PI;
///
/// use gpui_vis_layout::shape::Pie;
///
/// let slices = Pie::new().slices([1.0, 3.0]);
/// assert_eq!(slices[0].end_angle, PI / 2.0);
/// assert_eq!(slices[1].end_angle, 2.0 * PI);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pie {
    start_angle: f64,
    end_angle: f64,
    pad_angle: f64,
    descending: bool,
}

/// One value's share of a [`Pie`].
///
/// Angles are in radians, zero at twelve o'clock, growing clockwise.
///
/// # Examples
///
/// ```
/// use std::f64::consts::PI;
///
/// use gpui_vis_layout::shape::Pie;
///
/// let slices = Pie::new().slices([1.0, 1.0]);
/// assert_eq!((slices[1].index, slices[1].value), (1, 1.0));
/// assert_eq!((slices[1].start_angle, slices[1].end_angle), (PI, 2.0 * PI));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    /// The position of the value in the input.
    pub index: usize,
    /// The value as given.
    pub value: f64,
    /// Where the slice starts.
    pub start_angle: f64,
    /// Where the slice ends. The pad angle is part of the slice.
    pub end_angle: f64,
    /// The gap the pie reserved between this slice and the next.
    pub pad_angle: f64,
}

impl Default for Pie {
    fn default() -> Self {
        Self::new()
    }
}

impl Pie {
    /// Creates a pie that spans a whole turn from twelve o'clock, without
    /// gaps, with its slices in input order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let slices = Pie::new().slices([2.0, 1.0, 1.0]);
    /// assert_eq!(slices.len(), 3);
    /// assert_eq!(slices[0].start_angle, 0.0);
    /// ```
    pub fn new() -> Self {
        Self {
            start_angle: 0.0,
            end_angle: TAU,
            pad_angle: 0.0,
            descending: false,
        }
    }

    /// Sets the angle at which the first slice starts.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::PI;
    ///
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let slices = Pie::new().start_angle(PI).slices([1.0, 1.0]);
    /// assert_eq!(slices[0].start_angle, PI);
    /// assert_eq!(slices[1].end_angle, 2.0 * PI);
    /// ```
    pub fn start_angle(mut self, angle: f64) -> Self {
        self.start_angle = angle;
        self
    }

    /// Sets the angle at which the last slice ends.
    ///
    /// An end below the start lays the slices out anticlockwise. The span is
    /// cut to one turn.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::PI;
    ///
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let half = Pie::new().start_angle(-PI / 2.0).end_angle(PI / 2.0);
    /// let slices = half.slices([1.0, 1.0]);
    /// assert_eq!(slices[0].end_angle, 0.0);
    /// ```
    pub fn end_angle(mut self, angle: f64) -> Self {
        self.end_angle = angle;
        self
    }

    /// Reserves a gap of `angle` radians after each slice.
    ///
    /// The slices shrink in proportion to make room. The gap is cut to the
    /// span divided by the number of values. A slice's
    /// [`sector`](Slice::sector) draws the gap.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let slices = Pie::new().pad_angle(0.1).slices([1.0, 1.0]);
    /// assert_eq!(slices[0].pad_angle, 0.1);
    /// ```
    pub fn pad_angle(mut self, angle: f64) -> Self {
        self.pad_angle = angle;
        self
    }

    /// Lays the slices out from the largest value to the smallest.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let slices = Pie::new().descending().slices([1.0, 3.0, 2.0]);
    /// let order: Vec<usize> = slices.iter().map(|slice| slice.index).collect();
    /// assert_eq!(order, [1, 2, 0]);
    /// ```
    pub fn descending(mut self) -> Self {
        self.descending = true;
        self
    }

    /// Returns one slice per value, in the order they are laid out.
    ///
    /// A value that is negative or NaN takes no room, apart from its pad
    /// angle. If no value is positive, every slice sits at the start angle.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let usage = [("Chrome", 48.0), ("Firefox", 19.0), ("Safari", 9.0)];
    /// for slice in Pie::new().slices(usage.iter().map(|browser| browser.1)) {
    ///     let (name, _) = usage[slice.index];
    ///     let path = slice.sector(40.0, 90.0).path();
    ///     assert!(!name.is_empty() && !path.is_empty());
    /// }
    /// ```
    pub fn slices(&self, values: impl IntoIterator<Item = f64>) -> Vec<Slice> {
        let values: Vec<f64> = values.into_iter().collect();
        let count = values.len() as f64;
        let span = (self.end_angle - self.start_angle).clamp(-TAU, TAU);
        let pad_angle = (span.abs() / count).min(self.pad_angle);
        let pad = if span < 0.0 { -pad_angle } else { pad_angle };
        let sum: f64 = values.iter().filter(|value| **value > 0.0).sum();
        let per_unit = if sum == 0.0 {
            0.0
        } else {
            (span - count * pad) / sum
        };

        let mut order: Vec<usize> = (0..values.len()).collect();
        if self.descending {
            let size = |index: usize| {
                if values[index].is_nan() {
                    f64::NEG_INFINITY
                } else {
                    values[index]
                }
            };
            order.sort_by(|&a, &b| size(b).total_cmp(&size(a)));
        }

        let mut angle = self.start_angle;
        let slice = |index: usize| {
            let value = values[index];
            let share = if value > 0.0 { value * per_unit } else { 0.0 };
            let slice = Slice {
                index,
                value,
                start_angle: angle,
                end_angle: angle + share + pad,
                pad_angle,
            };
            angle = slice.end_angle;
            slice
        };
        order.into_iter().map(slice).collect()
    }
}

impl Slice {
    /// Returns the slice's shape between two radii, with the pie's pad angle.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Pie;
    ///
    /// let slices = Pie::new().pad_angle(0.02).slices([1.0, 2.0]);
    /// let donut: Vec<_> = slices.iter().map(|slice| slice.sector(60.0, 100.0).path()).collect();
    /// assert_eq!(donut.len(), 2);
    /// ```
    pub fn sector(&self, inner_radius: f64, outer_radius: f64) -> Sector {
        Sector::new(inner_radius, outer_radius, self.start_angle, self.end_angle)
            .pad_angle(self.pad_angle)
    }
}
