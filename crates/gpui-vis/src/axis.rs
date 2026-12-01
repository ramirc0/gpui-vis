//! Axes: a line along one edge of a frame, with ticks, labels and a title.

use gpui::SharedString;
use gpui_vis_layout::scale::Positional;
use kurbo::Line;

use crate::{Draw, Frame, Label};

const TICK_LENGTH: f64 = 6.0;
const LABEL_GAP: f64 = 3.0;

/// Returns an axis along the bottom edge of the frame it is drawn into.
pub fn bottom<S: Positional>(scale: &S) -> Axis<'_, S> {
    Axis::new(scale, Edge::Bottom)
}

/// Returns an axis along the left edge of the frame it is drawn into.
pub fn left<S: Positional>(scale: &S) -> Axis<'_, S> {
    Axis::new(scale, Edge::Left)
}

/// An axis for one scale. Create it with [`bottom`] or [`left`], then pass it to [`Frame::draw`].
pub struct Axis<'a, S: Positional> {
    scale: &'a S,
    edge: Edge,
    ticks: Option<usize>,
    title: Option<SharedString>,
}

#[derive(Clone, Copy)]
enum Edge {
    Bottom,
    Left,
}

impl<'a, S: Positional> Axis<'a, S> {
    fn new(scale: &'a S, edge: Edge) -> Self {
        Self {
            scale,
            edge,
            ticks: None,
            title: None,
        }
    }

    /// Asks for about `count` ticks. By default the count follows the axis length.
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = Some(count);
        self
    }

    /// Sets the axis title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl<S: Positional> Draw for Axis<'_, S> {
    fn draw(self, frame: &mut Frame<'_>) {
        let (start, end) = self.scale.range();
        let (color, font_size) = (frame.theme().axis, frame.theme().font_size);
        let spacing = match self.edge {
            Edge::Bottom => 80.0,
            Edge::Left => 40.0,
        };
        let count = self
            .ticks
            .unwrap_or_else(|| ((end - start).abs() / spacing).round().clamp(2.0, 10.0) as usize);
        let ticks = self.scale.ticks(count);
        let label_offset = TICK_LENGTH + LABEL_GAP;
        match self.edge {
            Edge::Bottom => {
                let y = frame.height();
                frame.stroke(Line::new((start, y), (end, y)), color);
                for tick in ticks {
                    let x = tick.position;
                    frame.stroke(Line::new((x, y), (x, y + TICK_LENGTH)), color);
                    frame.draw(Label::new(tick.label).at((x, y + label_offset)).below());
                }
                if let Some(title) = self.title {
                    let below_labels = y + label_offset + font_size + LABEL_GAP * 2.0;
                    frame.draw(
                        Label::new(title)
                            .at(((start + end) / 2.0, below_labels))
                            .below(),
                    );
                }
            }
            Edge::Left => {
                frame.stroke(Line::new((0.0, start), (0.0, end)), color);
                let mut widest = 0.0f64;
                for tick in ticks {
                    let y = tick.position;
                    let label = SharedString::from(tick.label);
                    widest = widest.max(frame.measure(&label, font_size));
                    frame.stroke(Line::new((-TICK_LENGTH, y), (0.0, y)), color);
                    frame.draw(Label::new(label).at((-label_offset, y)).left_of());
                }
                if let Some(title) = self.title {
                    let above_axis = start.min(end) - font_size - LABEL_GAP;
                    frame.draw(Label::new(title).at((-label_offset - widest, above_axis)));
                }
            }
        }
    }
}
