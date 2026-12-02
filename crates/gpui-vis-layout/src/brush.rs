//! A brush along one axis: what a drag does to a selected interval.
//!
//! The behavior follows visx-brush. A drag that starts outside the selection
//! draws a new one. A drag on the selection moves it, and a drag on one of its
//! ends resizes it. A click outside clears it.

/// What a press on a brush takes hold of.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::brush::{Brush, Grip};
///
/// let brush = Brush::new((0.0, 300.0), Some((100.0, 200.0)));
/// assert_eq!(brush.grip(150.0), Grip::Selection);
/// assert_eq!(brush.grip(250.0), Grip::Outside);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    /// The selection's end at the smaller position.
    Lower,
    /// The selection's end at the larger position.
    Upper,
    /// The selection between its ends.
    Selection,
    /// The space around the selection, or all of it when nothing is selected.
    Outside,
}

/// A selected interval inside an extent, both in pixels along one axis.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::brush::Brush;
///
/// let brush = Brush::new((0.0, 300.0), None);
/// assert_eq!(brush.dragged(250.0, 120.0), Some((120.0, 250.0)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brush {
    extent: (f64, f64),
    selection: Option<(f64, f64)>,
    reach: f64,
}

impl Brush {
    /// Creates a brush over `extent` with `selection` selected.
    ///
    /// Each pair may come in either order. A selection with a non-finite end
    /// or no width counts as none. The selection may reach past the extent,
    /// as it does when the scale under it is zoomed in.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::brush::Brush;
    ///
    /// let brush = Brush::new((300.0, 0.0), Some((200.0, 100.0)));
    /// assert_eq!(brush.selection(), Some((100.0, 200.0)));
    /// assert_eq!(Brush::new((0.0, 300.0), Some((f64::NAN, 100.0))).selection(), None);
    /// ```
    pub fn new(extent: (f64, f64), selection: Option<(f64, f64)>) -> Self {
        let ascending = |(a, b): (f64, f64)| if a <= b { (a, b) } else { (b, a) };
        Self {
            extent: ascending(extent),
            selection: selection
                .filter(|(a, b)| a.is_finite() && b.is_finite() && a != b)
                .map(ascending),
            reach: 4.0,
        }
    }

    /// Sets how far from an end of the selection a press still takes hold of that end. The default is 4.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::brush::{Brush, Grip};
    ///
    /// let brush = Brush::new((0.0, 300.0), Some((100.0, 200.0)));
    /// assert_eq!(brush.grip(108.0), Grip::Selection);
    /// assert_eq!(brush.reach(10.0).grip(108.0), Grip::Lower);
    /// ```
    #[must_use]
    pub fn reach(mut self, reach: f64) -> Self {
        self.reach = reach;
        self
    }

    /// Returns the selection, smaller position first.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::brush::Brush;
    ///
    /// assert_eq!(Brush::new((0.0, 300.0), Some((250.0, 50.0))).selection(), Some((50.0, 250.0)));
    /// ```
    pub fn selection(&self) -> Option<(f64, f64)> {
        self.selection
    }

    /// Returns what a press at `position` takes hold of.
    ///
    /// An end wins over the selection within the reach. Between two ends
    /// that are both within reach, the nearer one wins.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::brush::{Brush, Grip};
    ///
    /// let brush = Brush::new((0.0, 300.0), Some((100.0, 200.0)));
    /// assert_eq!(brush.grip(97.0), Grip::Lower);
    /// assert_eq!(brush.grip(203.0), Grip::Upper);
    /// assert_eq!(brush.grip(50.0), Grip::Outside);
    /// ```
    pub fn grip(&self, position: f64) -> Grip {
        let Some((lower, upper)) = self.selection else {
            return Grip::Outside;
        };
        let (to_lower, to_upper) = ((position - lower).abs(), (position - upper).abs());
        if to_lower <= self.reach && to_lower <= to_upper {
            Grip::Lower
        } else if to_upper <= self.reach {
            Grip::Upper
        } else if lower < position && position < upper {
            Grip::Selection
        } else {
            Grip::Outside
        }
    }

    /// Returns the selection after a drag from `from` to `to`.
    ///
    /// The result depends on what the press took hold of, as [`Brush::grip`]
    /// tells. A new selection and a dragged end stop at the extent. A moved
    /// selection keeps its width and stops when it touches the extent. An end
    /// dragged past the other one flips the selection. A selection without
    /// width is none, so a click outside the selection clears it.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::brush::Brush;
    ///
    /// let brush = Brush::new((0.0, 300.0), Some((100.0, 200.0)));
    /// assert_eq!(brush.dragged(150.0, 180.0), Some((130.0, 230.0)));
    /// assert_eq!(brush.dragged(150.0, 290.0), Some((200.0, 300.0)));
    /// assert_eq!(brush.dragged(200.0, 260.0), Some((100.0, 260.0)));
    /// assert_eq!(brush.dragged(20.0, 60.0), Some((20.0, 60.0)));
    /// assert_eq!(brush.dragged(20.0, 20.0), None);
    /// ```
    pub fn dragged(&self, from: f64, to: f64) -> Option<(f64, f64)> {
        let (start, end) = self.extent;
        let (lower, upper) = self.selection.unwrap_or((from, from));
        let travel = to - from;
        let (a, b) = match self.grip(from) {
            Grip::Lower => ((lower + travel).clamp(start, end), upper),
            Grip::Upper => (lower, (upper + travel).clamp(start, end)),
            Grip::Selection => {
                // A selection that already reaches past the extent stays where it is on that side.
                let shift = travel
                    .max((start - lower).min(0.0))
                    .min((end - upper).max(0.0));
                (lower + shift, upper + shift)
            }
            Grip::Outside => (from.clamp(start, end), to.clamp(start, end)),
        };
        Self::new(self.extent, Some((a, b))).selection
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTENT: (f64, f64) = (0.0, 300.0);

    fn selected() -> Brush {
        Brush::new(EXTENT, Some((100.0, 200.0)))
    }

    #[test]
    fn a_drag_outside_the_selection_draws_a_new_one_in_either_direction() {
        assert_eq!(selected().dragged(220.0, 280.0), Some((220.0, 280.0)));
        assert_eq!(selected().dragged(80.0, 10.0), Some((10.0, 80.0)));
        assert_eq!(
            Brush::new(EXTENT, None).dragged(150.0, 120.0),
            Some((120.0, 150.0))
        );
    }

    #[test]
    fn a_new_selection_stops_at_the_extent() {
        assert_eq!(selected().dragged(250.0, 400.0), Some((250.0, 300.0)));
        assert_eq!(selected().dragged(50.0, -40.0), Some((0.0, 50.0)));
    }

    #[test]
    fn a_click_outside_clears_and_a_click_inside_keeps() {
        assert_eq!(selected().dragged(250.0, 250.0), None);
        assert_eq!(selected().dragged(150.0, 150.0), Some((100.0, 200.0)));
        assert_eq!(selected().dragged(100.0, 100.0), Some((100.0, 200.0)));
    }

    #[test]
    fn a_drag_on_the_selection_moves_it_until_it_touches_the_extent() {
        assert_eq!(selected().dragged(150.0, 120.0), Some((70.0, 170.0)));
        assert_eq!(selected().dragged(150.0, -500.0), Some((0.0, 100.0)));
        assert_eq!(selected().dragged(150.0, 500.0), Some((200.0, 300.0)));
    }

    #[test]
    fn a_drag_on_an_end_resizes_and_flips_past_the_other_end() {
        assert_eq!(selected().dragged(98.0, 48.0), Some((50.0, 200.0)));
        assert_eq!(selected().dragged(202.0, 252.0), Some((100.0, 250.0)));
        assert_eq!(selected().dragged(100.0, 260.0), Some((200.0, 260.0)));
        assert_eq!(selected().dragged(200.0, -50.0), Some((0.0, 100.0)));
        assert_eq!(selected().dragged(100.0, 200.0), None);
    }

    #[test]
    fn a_narrow_selection_gives_each_end_its_nearer_half() {
        let narrow = Brush::new(EXTENT, Some((100.0, 104.0)));
        assert_eq!(narrow.grip(101.0), Grip::Lower);
        assert_eq!(narrow.grip(103.0), Grip::Upper);
        assert_eq!(narrow.grip(107.0), Grip::Upper);
        assert_eq!(narrow.grip(109.0), Grip::Outside);
    }

    #[test]
    fn a_selection_past_the_extent_keeps_its_far_end() {
        let zoomed = Brush::new(EXTENT, Some((-50.0, 100.0)));
        assert_eq!(zoomed.selection(), Some((-50.0, 100.0)));
        assert_eq!(zoomed.dragged(50.0, 20.0), Some((-50.0, 100.0)));
        assert_eq!(zoomed.dragged(50.0, 90.0), Some((-10.0, 140.0)));
        assert_eq!(zoomed.dragged(100.0, 150.0), Some((-50.0, 150.0)));
    }

    #[test]
    fn a_reversed_extent_is_the_same_extent() {
        let reversed = Brush::new((300.0, 0.0), None);
        assert_eq!(reversed.dragged(250.0, 400.0), Some((250.0, 300.0)));
    }
}
