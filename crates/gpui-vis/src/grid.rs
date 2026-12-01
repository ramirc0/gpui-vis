//! Grid lines: one rule across the frame for each tick of a scale.

use gpui_vis_layout::scale::{Positional, Tick};
use kurbo::Line;

use crate::{Draw, Frame, Stroke, axis};

/// Returns horizontal grid lines at the ticks of a vertical scale.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{axis, chart, grid, scale};
///
/// let element = chart(|frame| {
///     let y = scale::Linear::new([0.0, 80.0], frame.y_range());
///     frame.draw(grid::rows(&y));
///     frame.draw(axis::left(&y));
/// });
/// ```
pub fn rows<S: Positional>(scale: &S) -> Grid<'_, S> {
    Grid::new(scale, Direction::Rows)
}

/// Returns vertical grid lines at the ticks of a horizontal scale.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{axis, chart, grid, scale};
///
/// let element = chart(|frame| {
///     let x = scale::Log::new([1.0, 1000.0], frame.x_range());
///     frame.draw(grid::columns(&x));
///     frame.draw(axis::bottom(&x));
/// });
/// ```
pub fn columns<S: Positional>(scale: &S) -> Grid<'_, S> {
    Grid::new(scale, Direction::Columns)
}

/// Grid lines for one scale. Create it with [`rows`] or [`columns`], then pass it to [`Frame::draw`].
///
/// Draw the grid before the marks, so the marks cover it. The lines take the
/// theme's grid color unless [`Grid::stroke`] sets another.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{Stroke, chart, grid, scale};
///
/// let element = chart(|frame| {
///     let y = scale::Linear::new([0.0, 80.0], frame.y_range());
///     let dashes = Stroke::new(frame.theme().grid).dashed(2.0, 3.0);
///     frame.draw(grid::rows(&y).ticks(4).stroke(dashes));
/// });
/// ```
pub struct Grid<'a, S: Positional> {
    scale: &'a S,
    direction: Direction,
    ticks: Option<usize>,
    marks: Option<Vec<Tick<S::Value>>>,
    stroke: Option<Stroke>,
}

#[derive(Clone, Copy)]
enum Direction {
    Rows,
    Columns,
}

impl<'a, S: Positional> Grid<'a, S> {
    fn new(scale: &'a S, direction: Direction) -> Self {
        Self {
            scale,
            direction,
            ticks: None,
            marks: None,
            stroke: None,
        }
    }

    /// Asks for about `count` lines. By default the count follows the frame's size, as an axis does.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, grid, scale};
    ///
    /// let element = chart(|frame| {
    ///     let x = scale::Linear::new([0.0, 1.0], frame.x_range());
    ///     frame.draw(grid::columns(&x).ticks(4));
    /// });
    /// ```
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = Some(count);
        self
    }

    /// Draws a line at each of `marks` instead of at the scale's ticks.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, grid, scale};
    ///
    /// let element = chart(|frame| {
    ///     let x = scale::Log::new([1.0, 1000.0], frame.x_range());
    ///     let decades = x.ticks(3).into_iter().filter(|tick| tick.value.log10().fract() == 0.0);
    ///     frame.draw(grid::columns(&x).marks(decades.collect()));
    /// });
    /// ```
    pub fn marks(mut self, marks: Vec<Tick<S::Value>>) -> Self {
        self.marks = Some(marks);
        self
    }

    /// Sets how the lines are stroked.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Stroke, chart, grid, scale};
    ///
    /// let element = chart(|frame| {
    ///     let y = scale::Linear::new([0.0, 1.0], frame.y_range());
    ///     frame.draw(grid::rows(&y).stroke(Stroke::new(gpui::black().opacity(0.1)).dashed(1.0, 3.0)));
    /// });
    /// ```
    pub fn stroke(mut self, stroke: impl Into<Stroke>) -> Self {
        self.stroke = Some(stroke.into());
        self
    }
}

impl<S: Positional> Draw for Grid<'_, S> {
    fn draw(self, frame: &mut Frame<'_>) {
        let stroke = self.stroke.unwrap_or_else(|| frame.theme().grid.into());
        let ((left, right), (bottom, top)) = (frame.x_range(), frame.y_range());
        let marks = self.marks.unwrap_or_else(|| {
            let count = self.ticks.unwrap_or_else(|| match self.direction {
                Direction::Rows => axis::vertical_tick_count(self.scale.range()),
                Direction::Columns => axis::horizontal_tick_count(self.scale.range()),
            });
            self.scale.ticks(count)
        });
        for mark in marks {
            let at = mark.position;
            frame.stroke(
                match self.direction {
                    Direction::Rows => Line::new((left, at), (right, at)),
                    Direction::Columns => Line::new((at, top), (at, bottom)),
                },
                stroke,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, red};
    use gpui_vis_layout::scale::Linear;
    use kurbo::Rect;

    use super::*;
    use crate::frame::record;

    #[gpui::test]
    fn rows_cross_the_frame_at_each_tick(cx: &mut TestAppContext) {
        let y = Linear::new([0.0, 10.0], (100.0, 0.0));
        let recording = record(cx, |frame| frame.draw(rows(&y).ticks(2)));
        assert_eq!(
            recording.quads(),
            [
                Rect::new(0.0, 99.5, 200.0, 100.5),
                Rect::new(0.0, 49.5, 200.0, 50.5),
                Rect::new(0.0, -0.5, 200.0, 0.5),
            ]
        );
    }

    #[gpui::test]
    fn columns_cross_the_frame_at_each_tick(cx: &mut TestAppContext) {
        let x = Linear::new([0.0, 10.0], (0.0, 200.0));
        let recording = record(cx, |frame| frame.draw(columns(&x).ticks(1)));
        assert_eq!(
            recording.quads(),
            [
                Rect::new(-0.5, 0.0, 0.5, 100.0),
                Rect::new(199.5, 0.0, 200.5, 100.0),
            ]
        );
    }

    #[gpui::test]
    fn the_stroke_and_the_marks_can_be_set(cx: &mut TestAppContext) {
        let y = Linear::new([0.0, 10.0], (100.0, 0.0));
        let recording = record(cx, |frame| {
            let middle = y.ticks(2).swap_remove(1);
            let dashes = Stroke::new(red()).width(2.0).dashed(120.0, 40.0);
            frame.draw(rows(&y).marks(vec![middle]).stroke(dashes));
        });
        assert_eq!(
            recording.quads(),
            [
                Rect::new(0.0, 49.0, 120.0, 51.0),
                Rect::new(160.0, 49.0, 200.0, 51.0),
            ]
        );
    }
}
