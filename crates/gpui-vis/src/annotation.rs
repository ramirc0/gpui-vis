//! A note tied to a point: a subject, a connector and a label.

use gpui::{Hsla, SharedString};
use kurbo::{BezPath, Circle, Line, Point, Vec2};

use crate::{Draw, Frame, Label, Stroke};

/// The space between the connector's end and the text.
const LABEL_GAP: f64 = 6.0;
/// The distance between the title's line and the subtitle's, in font sizes.
const LINE_HEIGHT: f64 = 1.35;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Subject {
    Point,
    Circle(f64),
    HorizontalRule,
    VerticalRule,
}

/// A title beside a point of interest, joined to it by a line.
///
/// It follows visx's `Annotation`. The subject marks the point: nothing, a
/// circle or a rule across the frame. The connector runs from the subject to
/// the label, which sits at an offset from the point. The text lies on the
/// far side of the connector's end.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{Annotation, chart};
///
/// let element = chart(|frame| {
///     let peak = (240.0, 60.0);
///     frame.draw(
///         Annotation::new("Record high")
///             .subtitle("May 2012")
///             .at(peak)
///             .offset(50.0, -30.0)
///             .circled(8.0),
///     );
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Annotation {
    title: SharedString,
    subtitle: Option<SharedString>,
    at: Point,
    offset: Vec2,
    subject: Subject,
    elbow: bool,
    color: Option<Hsla>,
}

impl Annotation {
    /// Creates an annotation at the frame's origin, with its label up and to the right.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Launch").at((120.0, 40.0));
    /// ```
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            at: Point::ZERO,
            offset: Vec2::new(30.0, -30.0),
            subject: Subject::Point,
            elbow: false,
            color: None,
        }
    }

    /// Adds a second, fainter line of text under the title.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Launch").subtitle("3 March");
    /// ```
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the point the annotation is about.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Launch").at((120.0, 40.0));
    /// ```
    pub fn at(mut self, point: impl Into<Point>) -> Self {
        self.at = point.into();
        self
    }

    /// Sets where the connector ends and the label starts, relative to the point. The default is `(30, -30)`.
    ///
    /// The text reads away from the point: to the right for a positive `dx`, to the left otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let left_and_below = Annotation::new("Dip").at((120.0, 40.0)).offset(-40.0, 25.0);
    /// ```
    pub fn offset(mut self, dx: f64, dy: f64) -> Self {
        self.offset = Vec2::new(dx, dy);
        self
    }

    /// Marks the point with a circle of `radius`. The connector starts on the circle.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Outlier").at((120.0, 40.0)).circled(10.0);
    /// ```
    pub fn circled(mut self, radius: f64) -> Self {
        self.subject = Subject::Circle(radius);
        self
    }

    /// Marks the point's y with a dashed rule across the frame, such as a target level.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Target").at((300.0, 80.0)).horizontal_rule();
    /// ```
    pub fn horizontal_rule(mut self) -> Self {
        self.subject = Subject::HorizontalRule;
        self
    }

    /// Marks the point's x with a dashed rule down the frame, such as the date of an event.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Release").at((300.0, 80.0)).vertical_rule();
    /// ```
    pub fn vertical_rule(mut self) -> Self {
        self.subject = Subject::VerticalRule;
        self
    }

    /// Bends the connector: it leaves the point at 45 degrees, then runs straight to the label.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Peak").at((120.0, 40.0)).offset(80.0, -20.0).elbow();
    /// ```
    pub fn elbow(mut self) -> Self {
        self.elbow = true;
        self
    }

    /// Sets the color of the subject, the connector and the text. The default is the theme's text color.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::Annotation;
    ///
    /// let note = Annotation::new("Peak").color(gpui::red());
    /// ```
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Returns the connector's corners, from the subject to the label.
    fn connector(&self) -> Vec<Point> {
        let Vec2 { x: dx, y: dy } = self.offset;
        let diagonal = dx.abs().min(dy.abs());
        let leaves = if self.elbow {
            Vec2::new(dx.signum(), dy.signum()) * diagonal
        } else {
            self.offset
        };
        let start = match self.subject {
            Subject::Circle(radius) if leaves.hypot() > 0.0 => {
                self.at + leaves.normalize() * radius.min(leaves.hypot())
            }
            _ => self.at,
        };
        let mut corners = vec![start, self.at + leaves, self.at + self.offset];
        corners.dedup();
        corners
    }
}

impl Draw for Annotation {
    fn draw(self, frame: &mut Frame<'_>) {
        if !(self.at.is_finite() && self.offset.is_finite()) {
            return;
        }
        let color = self.color.unwrap_or(frame.theme().text);
        let size = frame.theme().font_size;
        let (x, y) = (frame.x_range(), frame.y_range());
        let dashed = Stroke::new(color).dashed(4.0, 3.0);
        match self.subject {
            Subject::Point => {}
            Subject::Circle(radius) => frame.stroke(Circle::new(self.at, radius), color),
            Subject::HorizontalRule => {
                frame.stroke(Line::new((x.0, self.at.y), (x.1, self.at.y)), dashed);
            }
            Subject::VerticalRule => {
                frame.stroke(Line::new((self.at.x, y.0), (self.at.x, y.1)), dashed);
            }
        }

        let corners = self.connector();
        if let [start, rest @ ..] = &corners[..]
            && !rest.is_empty()
        {
            let mut connector = BezPath::new();
            connector.move_to(*start);
            for corner in rest {
                connector.line_to(*corner);
            }
            frame.stroke(connector, color);
        }

        let end = self.at + self.offset;
        let reads_right = self.offset.x >= 0.0;
        let gap = if reads_right { LABEL_GAP } else { -LABEL_GAP };
        let line = size * LINE_HEIGHT;
        let lines = [
            (Some(self.title), color),
            (self.subtitle.clone(), color.opacity(0.7)),
        ];
        let first = if self.subtitle.is_some() {
            -line / 2.0
        } else {
            0.0
        };
        for (row, (text, color)) in lines.into_iter().enumerate() {
            let Some(text) = text else { continue };
            let at = end + Vec2::new(gap, first + row as f64 * line);
            let label = Label::new(text).at(at).color(color);
            frame.draw(if reads_right {
                label.right_of()
            } else {
                label.left_of()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use kurbo::Rect;

    use super::*;
    use crate::frame::record;

    #[test]
    fn a_straight_connector_starts_on_the_circle() {
        let note = Annotation::new("a")
            .at((100.0, 50.0))
            .offset(30.0, -40.0)
            .circled(10.0);
        assert_eq!(
            note.connector(),
            [Point::new(106.0, 42.0), Point::new(130.0, 10.0)]
        );
    }

    #[test]
    fn an_elbow_leaves_at_45_degrees_then_runs_straight() {
        let note = Annotation::new("a")
            .at((100.0, 50.0))
            .offset(-80.0, 20.0)
            .elbow();
        assert_eq!(
            note.connector(),
            [
                Point::new(100.0, 50.0),
                Point::new(80.0, 70.0),
                Point::new(20.0, 70.0)
            ]
        );
    }

    #[test]
    fn a_label_on_the_point_has_no_connector() {
        let note = Annotation::new("a").at((100.0, 50.0)).offset(0.0, 0.0);
        assert_eq!(note.connector(), [Point::new(100.0, 50.0)]);
    }

    #[gpui::test]
    fn the_text_reads_away_from_the_point(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let note = Annotation::new("Peak").subtitle("May").at((100.0, 50.0));
            frame.draw(note.clone().offset(20.0, -10.0));
            frame.draw(note.offset(-20.0, -10.0));
        });
        let texts = recording.texts();
        let names: Vec<&str> = texts.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(names, ["Peak", "May", "Peak", "May"]);
        assert!(texts[..2].iter().all(|(_, middle)| *middle > 126.0));
        assert!(texts[2..].iter().all(|(_, middle)| *middle < 74.0));
    }

    #[gpui::test]
    fn a_rule_spans_the_frame_in_dashes(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(
                Annotation::new("Target")
                    .at((100.0, 50.0))
                    .offset(0.0, 0.0)
                    .horizontal_rule(),
            );
        });
        let dashes = recording.quads();
        assert_eq!(dashes[0], Rect::new(0.0, 49.5, 4.0, 50.5));
        assert_eq!(dashes.last().unwrap().x1, 200.0);
    }

    #[gpui::test]
    fn a_non_finite_point_draws_nothing(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(Annotation::new("Lost").at((f64::NAN, 50.0)).circled(5.0));
        });
        assert!(recording.quads().is_empty() && recording.texts().is_empty());
    }
}
