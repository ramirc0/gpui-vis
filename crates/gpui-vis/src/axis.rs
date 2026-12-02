//! Axes: a line along one edge of a frame, with ticks, labels and a title.

use gpui::SharedString;
use gpui_vis_layout::scale::{Positional, Tick};
use kurbo::{Line, Point};

use crate::{Draw, Frame, Label};

const TICK_LENGTH: f64 = 6.0;
const UNLABELED_TICK_LENGTH: f64 = 4.0;
const LABEL_GAP: f64 = 3.0;
/// The least space between two labels along the axis. A label that would come closer is dropped.
const LABEL_SPACING: f64 = 4.0;

/// Returns an axis along the bottom edge of the frame it is drawn into.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{axis, chart, scale};
///
/// let element = chart(|frame| {
///     let x = scale::Linear::new([0.0, 60.0], frame.x_range());
///     frame.draw(axis::bottom(&x).title("Minutes"));
/// });
/// ```
pub fn bottom<S: Positional>(scale: &S) -> Axis<'_, S> {
    Axis::new(scale, Edge::Bottom)
}

/// Returns an axis along the top edge of the frame it is drawn into.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{axis, chart, scale};
///
/// let element = chart(|frame| {
///     let x = scale::Linear::new([0.0, 60.0], frame.x_range());
///     frame.draw(axis::top(&x));
/// });
/// ```
pub fn top<S: Positional>(scale: &S) -> Axis<'_, S> {
    Axis::new(scale, Edge::Top)
}

/// Returns an axis along the left edge of the frame it is drawn into.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{axis, chart, scale};
///
/// let element = chart(|frame| {
///     let y = scale::Linear::new([0.0, 100.0], frame.y_range());
///     frame.draw(axis::left(&y).title("Score"));
/// });
/// ```
pub fn left<S: Positional>(scale: &S) -> Axis<'_, S> {
    Axis::new(scale, Edge::Left)
}

/// Returns an axis along the right edge of the frame it is drawn into.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{axis, chart, scale};
///
/// let element = chart(|frame| {
///     let y = scale::Log::new([1.0, 1e6], frame.y_range());
///     frame.draw(axis::right(&y));
/// });
/// ```
pub fn right<S: Positional>(scale: &S) -> Axis<'_, S> {
    Axis::new(scale, Edge::Right)
}

/// An axis for one scale. Create it with [`bottom`], [`top`], [`left`] or [`right`], then pass it to [`Frame::draw`].
///
/// The axis draws outside the frame, so the frame needs a margin on that side.
/// Where labels would run into each other, the later one is dropped and its
/// tick drawn shorter.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{Margin, axis, chart, scale};
///
/// let element = chart(|frame| {
///     let mut plot = frame.inset(Margin { bottom: 40.0, left: 50.0, ..Margin::default() });
///     let x = scale::Linear::new([0.0, 1.0], plot.x_range());
///     plot.draw(axis::bottom(&x).ticks(5).format(|share| format!("{:.0}%", share * 100.0)));
/// });
/// ```
pub struct Axis<'a, S: Positional> {
    scale: &'a S,
    edge: Edge,
    ticks: Option<usize>,
    marks: Option<Vec<Tick<S::Value>>>,
    format: Option<Box<LabelFormat<'a, S::Value>>>,
    title: Option<SharedString>,
    offset: f64,
}

type LabelFormat<'a, V> = dyn Fn(&V) -> String + 'a;

#[derive(Clone, Copy)]
enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

/// Returns the tick count that keeps labels apart on a horizontal axis over `range`.
pub(crate) fn horizontal_tick_count(range: (f64, f64)) -> usize {
    tick_count(range, 80.0)
}

/// Returns the tick count that keeps labels apart on a vertical axis over `range`.
pub(crate) fn vertical_tick_count(range: (f64, f64)) -> usize {
    tick_count(range, 40.0)
}

fn tick_count(range: (f64, f64), spacing: f64) -> usize {
    ((range.1 - range.0).abs() / spacing)
        .round()
        .clamp(2.0, 10.0) as usize
}

impl<'a, S: Positional> Axis<'a, S> {
    fn new(scale: &'a S, edge: Edge) -> Self {
        Self {
            scale,
            edge,
            ticks: None,
            marks: None,
            format: None,
            title: None,
            offset: 0.0,
        }
    }

    /// Asks for about `count` ticks. By default the count follows the axis length.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let x = scale::Linear::new([0.0, 1.0], frame.x_range());
    ///     frame.draw(axis::bottom(&x).ticks(4));
    /// });
    /// ```
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = Some(count);
        self
    }

    /// Draws `marks` instead of the scale's ticks.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let x = scale::Linear::new([0.0, 24.0], frame.x_range());
    ///     let shifts = [0.0, 8.0, 16.0, 24.0].map(|hour| scale::Tick {
    ///         value: hour,
    ///         position: x.at(hour),
    ///         label: format!("{hour}:00"),
    ///     });
    ///     frame.draw(axis::bottom(&x).marks(shifts.into()));
    /// });
    /// ```
    pub fn marks(mut self, marks: Vec<Tick<S::Value>>) -> Self {
        self.marks = Some(marks);
        self
    }

    /// Labels each tick with `format` instead of the scale's own label.
    ///
    /// A tick whose label is empty keeps a shorter mark.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{axis, chart, format::Format, scale};
    ///
    /// let dollars: Format = "$,.0f".parse().expect("a valid specifier");
    /// let element = chart(move |frame| {
    ///     let y = scale::Linear::new([0.0, 5000.0], frame.y_range());
    ///     frame.draw(axis::left(&y).format(|price| dollars.text(*price)));
    /// });
    /// ```
    pub fn format(mut self, format: impl Fn(&S::Value) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// Sets the axis title.
    ///
    /// The title is centered along the axis, past the labels. On a left or
    /// right axis it reads upward. It is then a turned label, with the limits
    /// that [`Label::rotated`] lists.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let y = scale::Linear::new([0.0, 40.0], frame.y_range());
    ///     frame.draw(axis::left(&y).title("Temperature (°C)"));
    /// });
    /// ```
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Moves the axis `distance` pixels away from the frame's edge.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let y = scale::Linear::new([0.0, 40.0], frame.y_range());
    ///     frame.draw(axis::left(&y).offset(8.0));
    /// });
    /// ```
    pub fn offset(mut self, distance: f64) -> Self {
        self.offset = distance;
        self
    }
}

/// One tick of an axis, with its label and the label's width where the label has room.
struct Mark {
    at: f64,
    label: Option<(SharedString, f64)>,
}

/// How far an axis reaches past the frame it is drawn into.
pub(crate) struct Reach {
    /// The distance from the frame's edge to the far side of the labels and the title.
    pub(crate) across: f64,
    /// Half of the longest label, measured along the axis. A label at an end of the range sticks out that far.
    pub(crate) along: f64,
}

impl<S: Positional> Axis<'_, S> {
    fn horizontal(&self) -> bool {
        matches!(self.edge, Edge::Bottom | Edge::Top)
    }

    /// Takes the ticks, labels each, and drops the labels that would run into the one before.
    fn laid_out(&mut self, frame: &mut Frame<'_>) -> Vec<Mark> {
        let horizontal = self.horizontal();
        let font_size = frame.theme().font_size;
        let marks = self.marks.take().unwrap_or_else(|| {
            let range = self.scale.range();
            let count = self.ticks.unwrap_or_else(|| {
                if horizontal {
                    horizontal_tick_count(range)
                } else {
                    vertical_tick_count(range)
                }
            });
            self.scale.ticks(count)
        });
        let mut last_label: Option<(f64, f64)> = None;
        let mark = |mark: Tick<S::Value>| {
            let at = mark.position;
            let text = SharedString::from(match &self.format {
                Some(format) => format(&mark.value),
                None => mark.label,
            });
            let width = frame.text_width(text.clone(), font_size);
            let extent = if horizontal { width } else { font_size };
            let fits = last_label.is_none_or(|(last_at, last_extent)| {
                (at - last_at).abs() >= (extent + last_extent) / 2.0 + LABEL_SPACING
            });
            if text.is_empty() || !fits {
                return Mark { at, label: None };
            }
            last_label = Some((at, extent));
            let label = Some((text, width));
            Mark { at, label }
        };
        marks.into_iter().map(mark).collect()
    }

    /// Returns the room the title's descenders need between its baseline and the labels.
    ///
    /// The baseline faces the labels on a top axis and on a left one, where the title reads upward.
    fn title_descent(&self, font_size: f64) -> f64 {
        match self.edge {
            Edge::Top | Edge::Left => font_size / 4.0,
            Edge::Bottom | Edge::Right => 0.0,
        }
    }

    /// Returns how far the axis would reach past `frame` if it were drawn into it.
    ///
    /// Text heights are taken as the font size.
    pub(crate) fn reach(mut self, frame: &mut Frame<'_>) -> Reach {
        let font_size = frame.theme().font_size;
        let widths = self
            .laid_out(frame)
            .into_iter()
            .filter_map(|mark| mark.label);
        let widest = widths.map(|(_, width)| width).fold(0.0, f64::max);
        let (label, along) = if self.horizontal() {
            (font_size, widest / 2.0)
        } else {
            (widest, font_size / 2.0)
        };
        let title = match self.title {
            Some(_) => LABEL_GAP * 2.0 + self.title_descent(font_size) + font_size,
            None => 0.0,
        };
        Reach {
            across: self.offset + TICK_LENGTH + LABEL_GAP + label + title,
            along,
        }
    }
}

impl<S: Positional> Draw for Axis<'_, S> {
    fn draw(mut self, frame: &mut Frame<'_>) {
        let (start, end) = self.scale.range();
        let (color, font_size) = (frame.theme().axis, frame.theme().font_size);
        let horizontal = self.horizontal();
        // `across` runs away from the frame: down, up, left or right of the axis line.
        let ((left, right), (bottom, top)) = (frame.x_range(), frame.y_range());
        let (line, outward) = match self.edge {
            Edge::Bottom => (bottom + self.offset, 1.0),
            Edge::Top => (top - self.offset, -1.0),
            Edge::Left => (left - self.offset, -1.0),
            Edge::Right => (right + self.offset, 1.0),
        };
        let point = |along: f64, across: f64| {
            if horizontal {
                Point::new(along, line + outward * across)
            } else {
                Point::new(line + outward * across, along)
            }
        };
        let label_offset = TICK_LENGTH + LABEL_GAP;

        frame.stroke(Line::new(point(start, 0.0), point(end, 0.0)), color);
        let mut widest = 0.0f64;
        for Mark { at, label } in self.laid_out(frame) {
            let Some((text, width)) = label else {
                let end = point(at, UNLABELED_TICK_LENGTH);
                frame.stroke(Line::new(point(at, 0.0), end), color);
                continue;
            };
            frame.stroke(Line::new(point(at, 0.0), point(at, TICK_LENGTH)), color);
            widest = widest.max(width);
            let label = Label::new(text).at(point(at, label_offset));
            frame.draw(match self.edge {
                Edge::Bottom => label.below(),
                Edge::Top => label.above(),
                Edge::Left => label.left_of(),
                Edge::Right => label.right_of(),
            });
        }

        let Some(title) = self.title.take() else {
            return;
        };
        let middle = (start + end) / 2.0;
        let past_labels = label_offset + LABEL_GAP * 2.0 + self.title_descent(font_size);
        let title = Label::new(title);
        frame.draw(match self.edge {
            Edge::Bottom => title.at(point(middle, past_labels + font_size)).below(),
            Edge::Top => title.at(point(middle, past_labels + font_size)).above(),
            Edge::Left => title
                .at(point(middle, past_labels + widest))
                .above()
                .rotated(-90.0),
            Edge::Right => title
                .at(point(middle, past_labels + widest))
                .below()
                .rotated(-90.0),
        });
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use gpui_vis_layout::scale::{Band, Linear, Log, Tick};
    use kurbo::Rect;

    use super::*;
    use crate::frame::{load_svg_fonts, record};

    /// Three ticks, at 0, 100 and 200 along a horizontal axis.
    fn x() -> Linear {
        Linear::new([0.0, 10.0], (0.0, 200.0))
    }

    /// Three ticks, at 100, 50 and 0 down a vertical axis.
    fn y() -> Linear {
        Linear::new([0.0, 10.0], (100.0, 0.0))
    }

    fn labels(texts: &[(String, f64)]) -> Vec<&str> {
        texts.iter().map(|(text, _)| text.as_str()).collect()
    }

    #[gpui::test]
    fn a_bottom_axis_hangs_ticks_below_the_frame(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| frame.draw(bottom(&x()).ticks(2)));
        assert_eq!(
            recording.quads(),
            [
                Rect::new(0.0, 99.5, 200.0, 100.5),
                Rect::new(-0.5, 100.0, 0.5, 106.0),
                Rect::new(99.5, 100.0, 100.5, 106.0),
                Rect::new(199.5, 100.0, 200.5, 106.0),
            ]
        );
        assert_eq!(
            recording.texts(),
            [("0".into(), 0.0), ("5".into(), 100.0), ("10".into(), 200.0)]
        );
    }

    #[gpui::test]
    fn a_band_scale_gets_one_tick_per_key_at_the_middle_of_its_band(cx: &mut TestAppContext) {
        let days = Band::new(["Mon", "Tue"], (0.0, 200.0));
        let recording = record(cx, |frame| frame.draw(bottom(&days)));
        assert_eq!(
            recording.texts(),
            [("Mon".into(), 50.0), ("Tue".into(), 150.0)]
        );
        assert_eq!(recording.quads()[2], Rect::new(149.5, 100.0, 150.5, 106.0));

        let rows = Band::new(["a", "b"], (0.0, 100.0));
        let recording = record(cx, |frame| frame.draw(left(&rows)));
        assert_eq!(recording.quads()[1], Rect::new(-6.0, 24.5, 0.0, 25.5));
    }

    #[gpui::test]
    fn a_top_axis_raises_ticks_above_the_frame(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| frame.draw(top(&x()).ticks(2)));
        assert_eq!(
            recording.quads(),
            [
                Rect::new(0.0, -0.5, 200.0, 0.5),
                Rect::new(-0.5, -6.0, 0.5, 0.0),
                Rect::new(99.5, -6.0, 100.5, 0.0),
                Rect::new(199.5, -6.0, 200.5, 0.0),
            ]
        );
        assert_eq!(labels(&recording.texts()), ["0", "5", "10"]);
    }

    #[gpui::test]
    fn left_and_right_axes_point_away_from_the_frame(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(left(&y()).ticks(2));
            frame.draw(right(&y()).ticks(2));
        });
        let quads = recording.quads();
        assert_eq!(
            quads[..2],
            [
                Rect::new(-0.5, 0.0, 0.5, 100.0),
                Rect::new(-6.0, 99.5, 0.0, 100.5)
            ]
        );
        assert_eq!(
            quads[4..6],
            [
                Rect::new(199.5, 0.0, 200.5, 100.0),
                Rect::new(200.0, 99.5, 206.0, 100.5)
            ]
        );
        let texts = recording.texts();
        assert!(texts[..3].iter().all(|(_, middle)| *middle < -9.0));
        assert!(texts[3..].iter().all(|(_, middle)| *middle > 209.0));
    }

    #[gpui::test]
    fn offset_moves_the_axis_away_from_the_frame(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(bottom(&x()).ticks(2).offset(10.0));
            frame.draw(left(&y()).ticks(2).offset(10.0));
        });
        let quads = recording.quads();
        assert_eq!(quads[0], Rect::new(0.0, 109.5, 200.0, 110.5));
        assert_eq!(quads[4], Rect::new(-10.5, 0.0, -9.5, 100.0));
    }

    #[gpui::test]
    fn format_replaces_the_labels(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(bottom(&x()).ticks(2).format(|value| format!("{value} km")));
        });
        assert_eq!(labels(&recording.texts()), ["0 km", "5 km", "10 km"]);
    }

    #[gpui::test]
    fn marks_replace_the_ticks(cx: &mut TestAppContext) {
        let marks = vec![Tick {
            value: 2.5,
            position: 50.0,
            label: "quarter".into(),
        }];
        let recording = record(cx, |frame| frame.draw(bottom(&x()).marks(marks)));
        assert_eq!(
            recording.quads()[1..],
            [Rect::new(49.5, 100.0, 50.5, 106.0)]
        );
        assert_eq!(recording.texts(), [("quarter".into(), 50.0)]);
    }

    #[gpui::test]
    fn a_tick_without_a_label_is_shorter(cx: &mut TestAppContext) {
        let decade = Log::new([1.0, 10.0], (0.0, 200.0));
        let recording = record(cx, |frame| frame.draw(bottom(&decade).ticks(2)));
        let lengths: Vec<f64> = recording.quads()[1..].iter().map(Rect::height).collect();
        assert_eq!(lengths, [6.0, 6.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 4.0, 6.0]);
        assert_eq!(labels(&recording.texts()), ["1", "2", "10"]);
    }

    #[gpui::test]
    fn labels_that_would_collide_are_dropped_and_their_ticks_shortened(cx: &mut TestAppContext) {
        let crowded = Linear::new([0.0, 10.0], (0.0, 40.0));
        let recording = record(cx, |frame| frame.draw(bottom(&crowded).ticks(10)));
        assert_eq!(labels(&recording.texts()), ["0", "3", "6", "9"]);
        let lengths: Vec<f64> = recording.quads()[1..].iter().map(Rect::height).collect();
        assert_eq!(
            lengths,
            [6.0, 4.0, 4.0, 6.0, 4.0, 4.0, 6.0, 4.0, 4.0, 6.0, 4.0]
        );

        let stacked = Linear::new([0.0, 10.0], (40.0, 0.0));
        let recording = record(cx, |frame| frame.draw(left(&stacked).ticks(10)));
        assert_eq!(labels(&recording.texts()), ["0", "4", "8"]);
    }

    #[gpui::test]
    fn a_title_sits_past_the_labels(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(bottom(&x()).ticks(2).title("Distance"));
            frame.draw(top(&x()).ticks(2).title("Speed"));
        });
        let texts = recording.texts();
        assert_eq!(texts[3], ("Distance".into(), 100.0));
        assert_eq!(texts[7], ("Speed".into(), 100.0));
    }

    #[gpui::test]
    fn the_title_of_a_vertical_axis_reads_upward_past_the_labels(cx: &mut TestAppContext) {
        load_svg_fonts(cx);
        let recording = record(cx, |frame| {
            frame.draw(left(&y()).ticks(2).title("Height"));
            frame.draw(right(&y()).ticks(2).title("Depth"));
        });
        let [left_title, right_title] = recording.turned_texts()[..] else {
            panic!("expected two turned titles");
        };
        let texts = recording.texts();
        let label_width = |middle: f64, start: f64| 2.0 * (middle - start).abs();
        let left_labels = texts[..3]
            .iter()
            .map(|(_, middle)| -9.0 - label_width(*middle, -9.0));
        let right_labels = texts[3..]
            .iter()
            .map(|(_, middle)| 209.0 + label_width(*middle, 209.0));
        // The left title's descenders point at the labels. Its area holds them,
        // and reaches up to 2 px further for the image's padding and whole pixels.
        let gap = left_labels.fold(f64::INFINITY, f64::min) - left_title.x1;
        assert!(gap >= 2.0 * LABEL_GAP - 2.0, "the gap is {gap}");
        assert!(right_title.x0 > right_labels.fold(f64::NEG_INFINITY, f64::max));
        for title in [left_title, right_title] {
            assert!(title.height() > title.width());
            assert!((title.center().y - 50.0).abs() <= 1.0);
        }
    }

    #[gpui::test]
    fn reach_covers_the_ticks_the_labels_and_the_title(cx: &mut TestAppContext) {
        record(cx, |frame| {
            let widest = frame.text_width("10", 12.0);
            assert!(widest > 0.0);

            let plain = bottom(&x()).ticks(2).reach(frame);
            assert_eq!((plain.across, plain.along), (21.0, widest / 2.0));
            let titled = top(&x())
                .ticks(2)
                .title("Distance")
                .offset(10.0)
                .reach(frame);
            assert_eq!(titled.across, 52.0);

            let plain = left(&y()).ticks(2).reach(frame);
            assert_eq!((plain.across, plain.along), (9.0 + widest, 6.0));
            let titled = right(&y()).ticks(2).title("Height").reach(frame);
            assert_eq!(titled.across, 27.0 + widest);

            let crowded = Linear::new([0.0, 1000.0], (0.0, 40.0));
            let kept = frame.text_width("900", 12.0);
            assert_eq!(bottom(&crowded).ticks(10).reach(frame).along, kept / 2.0);
        });
    }
}
