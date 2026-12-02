//! A chart of named series over shared axes. It works out its scales, margins and axes from the data.

use std::panic::Location;

use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement as _, Refineable as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, px,
};
use gpui_vis_layout::{
    format::{Format, Notation, Specifier, precision_fixed},
    jiff::tz::TimeZone,
    scale::{Band, Linear, Positional, Tick, Time, tick_step},
    shape::{self, Curve},
};
use kurbo::{Circle, Line, Point, Rect};

use crate::{
    Frame, Margin, Stroke, Theme,
    axis::{self, Axis},
    chart, grid,
    series::{Mark, Series, XValue},
};

/// The space between the outermost labels and the chart's edge.
const PADDING: f64 = 8.0;
const LINE_WIDTH: f64 = 1.5;
const DOT_RADIUS: f64 = 3.0;
const AREA_OPACITY: f32 = 0.25;
/// The share of the range that a scale of names keeps free at each end, in steps.
const NAME_PADDING: f64 = 0.5;
/// The share of the distance between two x values that their bars leave free.
const BAR_PADDING: f64 = 0.2;
/// The share of a bar's room that separates it from the next series' bar at the same x.
const GROUP_PADDING: f64 = 0.1;
const HOVERED_DOT_RADIUS: f64 = 4.0;
/// How strongly the text color tints the room of the bars under the pointer.
const HOVERED_BARS_OPACITY: f32 = 0.08;

/// A GPUI element that draws [`Series`] over a bottom and a left axis.
///
/// The x scale follows the x values of the first series: time for
/// timestamps, linear for numbers, and one position per name for strings.
/// The y scale is linear and rounded outward to tick values. It includes zero
/// when a series is an area or bars. Grid rows are drawn, and the margins fit
/// the tick labels and titles. Each series takes the next color of the
/// theme's palette.
///
/// Under the pointer, the chart marks the nearest x value and lists each
/// series' value there in a tooltip.
///
/// Bars over timestamps or numbers are as wide as the closest two x values allow.
///
/// For anything else, draw with [`chart`], which this element is built on.
///
/// # Examples
///
/// ```
/// use gpui::Styled;
/// use gpui_vis::{Curve, Series, XyChart};
///
/// let closes = [(1.0, 93.2), (2.0, 95.4), (3.0, 98.8), (4.0, 99.9)];
/// let element = XyChart::new()
///     .series(Series::area("Close", closes).curve(Curve::MonotoneX))
///     .y_title("Close")
///     .size_full();
/// ```
#[derive(IntoElement)]
pub struct XyChart {
    series: Vec<Series>,
    x_title: Option<SharedString>,
    y_title: Option<SharedString>,
    y_format: Option<Format>,
    time_zone: Option<TimeZone>,
    stacked: bool,
    theme: Option<Theme>,
    id: ElementId,
    style: StyleRefinement,
}

impl XyChart {
    /// Creates a chart without series. It fills its parent unless sized with GPUI's style methods.
    ///
    /// Charts built in a loop share one call site. Give each its own [`XyChart::id`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let element = XyChart::new().series(Series::line("Level", [(0.0, 1.0), (1.0, 3.0)]));
    /// ```
    #[track_caller]
    pub fn new() -> Self {
        Self {
            series: Vec::new(),
            x_title: None,
            y_title: None,
            y_format: None,
            time_zone: None,
            stacked: false,
            theme: None,
            id: ElementId::CodeLocation(*Location::caller()),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a series. Series are drawn in the order they are added, so a later one covers an earlier one.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let element = XyChart::new()
    ///     .series(Series::area("Capacity", [(0.0, 8.0), (1.0, 8.0), (2.0, 12.0)]))
    ///     .series(Series::dots("Load", [(0.0, 3.0), (1.0, 7.5), (2.0, 6.0)]));
    /// ```
    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    /// Sets the title under the bottom axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let element = XyChart::new()
    ///     .series(Series::line("Speed", [(0.0, 0.0), (10.0, 27.0)]))
    ///     .x_title("Seconds");
    /// ```
    pub fn x_title(mut self, title: impl Into<SharedString>) -> Self {
        self.x_title = Some(title.into());
        self
    }

    /// Sets the title beside the left axis. It reads upward, with the limits that [`Label::rotated`](crate::Label::rotated) lists.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let element = XyChart::new()
    ///     .series(Series::line("Speed", [(0.0, 0.0), (10.0, 27.0)]))
    ///     .y_title("Meters per second");
    /// ```
    pub fn y_title(mut self, title: impl Into<SharedString>) -> Self {
        self.y_title = Some(title.into());
        self
    }

    /// Sets how y values read on the left axis and in the tooltip.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let element = XyChart::new()
    ///     .series(Series::bars("Revenue", [("Q1", 1200.0), ("Q2", 1850.0)]))
    ///     .y_format("$,.0f".parse()?);
    /// # Ok::<(), gpui_vis::format::InvalidSpecifier>(())
    /// ```
    pub fn y_format(mut self, format: Format) -> Self {
        self.y_format = Some(format);
        self
    }

    /// Sets the time zone that a time axis reads in. The default is the system's zone.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{
    ///     Series, XyChart,
    ///     jiff::{Timestamp, tz::TimeZone},
    /// };
    ///
    /// let launch: Timestamp = "2024-03-01T00:00:00Z".parse()?;
    /// let landing: Timestamp = "2024-03-04T12:00:00Z".parse()?;
    /// let element = XyChart::new()
    ///     .series(Series::line("Altitude", [(launch, 0.0), (landing, 408.0)]))
    ///     .time_zone(TimeZone::UTC);
    /// # Ok::<(), gpui_vis::jiff::Error>(())
    /// ```
    pub fn time_zone(mut self, zone: TimeZone) -> Self {
        self.time_zone = Some(zone);
        self
    }

    /// Stacks the bar series on each other, and the area series on each other, instead of drawing each from zero.
    ///
    /// Values are added by position, so the stacked series MUST list the same x values in the same order.
    /// Lines and dots stay where they are.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let element = XyChart::new()
    ///     .series(Series::bars("Desktop", [("Mon", 120.0), ("Tue", 95.0)]))
    ///     .series(Series::bars("Mobile", [("Mon", 80.0), ("Tue", 130.0)]))
    ///     .stacked();
    /// ```
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    /// Sets the theme. By default the chart follows the window's light or dark appearance.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, Theme, XyChart};
    ///
    /// let element = XyChart::new()
    ///     .series(Series::line("Level", [(0.0, 1.0), (1.0, 3.0)]))
    ///     .theme(Theme::dark());
    /// ```
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Sets the identity that keeps the chart's pointer state between frames.
    ///
    /// The default is the call site of [`XyChart::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Series, XyChart};
    ///
    /// let rooms = [("Kitchen", [19.0, 21.5]), ("Attic", [14.0, 25.0])];
    /// let elements = rooms.map(|(room, temperatures)| {
    ///     let hours = temperatures.into_iter().zip([6.0, 18.0]).map(|(degrees, hour)| (hour, degrees));
    ///     XyChart::new().id(room).series(Series::line(room, hours))
    /// });
    /// ```
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    fn draw(&self, frame: &mut Frame<'_>) {
        let spans = self.spans();
        let x_scale = |range| XScale::new(self, range);
        let y_scale = |range| {
            let ends = self.series.iter().zip(&spans).flat_map(|(series, spans)| {
                let from_zero = matches!(series.mark, Mark::Area | Mark::Bars);
                let ends = move |&(lower, upper)| [if from_zero { lower } else { upper }, upper];
                spans.iter().flat_map(ends)
            });
            Linear::new(ends, range).nice()
        };

        // The y labels set the left margin, and the plot's height sets which labels there are.
        let font_size = frame.theme().font_size;
        let below = self.x_axis(&x_scale(frame.x_range())).reach(frame);
        let (top, bottom) = (font_size / 2.0 + PADDING, below.across + PADDING);
        let beside = self
            .y_axis(&y_scale((frame.height() - top - bottom, 0.0)))
            .reach(frame);
        let mut plot = frame.inset(Margin {
            top,
            bottom,
            left: beside.across.max(below.along) + PADDING,
            right: below.along + PADDING,
        });
        let (x, y) = (x_scale(plot.x_range()), y_scale(plot.y_range()));

        let bar_series = self
            .series
            .iter()
            .filter(|series| series.mark == Mark::Bars);
        let groups = if self.stacked { 1 } else { bar_series.count() };
        let room = x.bar_room(self, plot.width());
        let group_step = room / (groups as f64 - GROUP_PADDING);
        let bar_width = group_step * (1.0 - GROUP_PADDING);
        let mut bar_group = 0.0;

        plot.draw(grid::rows(&y));
        let palette = plot.theme().palette.clone();
        let text = plot.theme().text;
        let mut tops = Vec::new();
        for (index, (series, spans)) in self.series.iter().zip(&spans).enumerate() {
            let next = palette.get(index % palette.len().max(1));
            let color = series.color.or(next.copied()).unwrap_or(text);
            let ends = series.points.iter().zip(spans);
            let lowers = ends.clone().map(|((at, _), span)| (x.at(at), y.at(span.0)));
            let uppers = ends.map(|((at, _), span)| Point::new(x.at(at), y.at(span.1)));
            tops.push((color, uppers.clone().collect::<Vec<Point>>()));
            let line = Stroke::new(color).width(LINE_WIDTH);
            // A straight line through many points per pixel looks the same through a few.
            let edge = |points: Vec<Point>| match series.curve {
                Curve::Linear => shape::thinned(points),
                _ => points,
            };
            match series.mark {
                Mark::Line => plot.stroke(shape::line(edge(uppers.collect()), series.curve), line),
                Mark::Area => {
                    let top = edge(uppers.clone().collect());
                    let area = if self.stacked {
                        shape::area_between(lowers, uppers.clone(), series.curve)
                    } else {
                        shape::area(top.iter().copied(), y.at(0.0), series.curve)
                    };
                    plot.fill(area, color.opacity(AREA_OPACITY));
                    plot.stroke(shape::line(top, series.curve), line);
                }
                Mark::Dots => {
                    let centers = uppers.filter(|center| center.is_finite());
                    let dots = shape::merged(centers.map(|center| Circle::new(center, DOT_RADIUS)));
                    plot.fill(dots, color);
                }
                Mark::Bars => {
                    let from_x = group_step * bar_group - room / 2.0;
                    for (lower, upper) in lowers.zip(uppers) {
                        let left = upper.x + from_x;
                        plot.fill(Rect::new(left, upper.y, left + bar_width, lower.1), color);
                    }
                    if !self.stacked {
                        bar_group += 1.0;
                    }
                }
            }
        }
        plot.draw(self.x_axis(&x));
        plot.draw(self.y_axis(&y));

        let value_format = self.y_format.unwrap_or_else(|| readout(y.domain()));
        self.hover(
            &mut plot,
            &tops,
            room,
            |x_value| x.readout(self, x_value),
            value_format,
        );
    }

    /// Marks the x value nearest the pointer, and lists each series' value there in a tooltip.
    ///
    /// `tops` holds each series' color and where its points were drawn.
    fn hover(
        &self,
        plot: &mut Frame<'_>,
        tops: &[(Hsla, Vec<Point>)],
        bar_room: f64,
        x_readout: impl Fn(&XValue) -> SharedString,
        value_format: Format,
    ) {
        let Some(pointer) = plot.pointer() else {
            return;
        };
        let away = |point: &&Point| (point.x - pointer.x).abs();
        let drawn = tops.iter().flat_map(|(_, points)| points);
        let drawn = drawn.filter(|point| point.is_finite());
        let Some(nearest) = drawn.min_by(|first, second| away(first).total_cmp(&away(second)))
        else {
            return;
        };
        let at = nearest.x;
        if self.has_bars() {
            let room = Rect::new(at - bar_room / 2.0, 0.0, at + bar_room / 2.0, plot.height());
            plot.fill(room, plot.theme().text.opacity(HOVERED_BARS_OPACITY));
        } else {
            plot.stroke(Line::new((at, 0.0), (at, plot.height())), plot.theme().axis);
        }

        let mut list = div().flex().flex_col().gap(px(2.));
        let mut highest = f64::INFINITY;
        for (series, (color, points)) in self.series.iter().zip(tops) {
            // Pixel positions of one x value agree to within rounding.
            let here = |point: &Point| point.is_finite() && (point.x - at).abs() < 0.5;
            let Some(index) = points.iter().position(here) else {
                continue;
            };
            let (x_value, value) = &series.points[index];
            if highest.is_infinite() {
                list = list.child(x_readout(x_value));
            }
            highest = highest.min(points[index].y);
            if series.mark != Mark::Bars {
                plot.fill(Circle::new(points[index], HOVERED_DOT_RADIUS), *color);
            }
            let swatch = div().flex_none().size(px(8.)).rounded_full().bg(*color);
            let value = div().ml_auto().pl(px(12.)).child(value_format.text(*value));
            let row = div().flex().items_center().gap(px(6.));
            list = list.child(row.child(swatch).child(series.name.clone()).child(value));
        }
        plot.tooltip((at, highest), list);
    }

    /// Returns where each point of each series starts and ends along y.
    ///
    /// A point runs from zero to its value, or from the top of the stack below it.
    fn spans(&self) -> Vec<Vec<(f64, f64)>> {
        let (mut bar_tops, mut area_tops) = (Vec::new(), Vec::new());
        let spans = |series: &Series| {
            let tops: &mut Vec<f64> = match series.mark {
                Mark::Bars if self.stacked => &mut bar_tops,
                Mark::Area if self.stacked => &mut area_tops,
                _ => return series.points.iter().map(|(_, y)| (0.0, *y)).collect(),
            };
            tops.resize(tops.len().max(series.points.len()), 0.0);
            let stacked = |((_, y), top): (&(XValue, f64), &mut f64)| {
                let lower = *top;
                if y.is_finite() {
                    *top += y;
                }
                (lower, lower + y)
            };
            series.points.iter().zip(tops).map(stacked).collect()
        };
        self.series.iter().map(spans).collect()
    }

    fn zone(&self) -> TimeZone {
        self.time_zone.clone().unwrap_or_else(TimeZone::system)
    }

    fn has_bars(&self) -> bool {
        self.series.iter().any(|series| series.mark == Mark::Bars)
    }

    fn x_axis<'a>(&'a self, x: &'a XScale) -> Axis<'a, XScale> {
        let axis = axis::bottom(x);
        match &self.x_title {
            Some(title) => axis.title(title.clone()),
            None => axis,
        }
    }

    fn y_axis<'a>(&'a self, y: &'a Linear) -> Axis<'a, Linear> {
        let mut axis = axis::left(y);
        if let Some(format) = &self.y_format {
            axis = axis.format(|value| format.text(*value));
        }
        match &self.y_title {
            Some(title) => axis.title(title.clone()),
            None => axis,
        }
    }
}

impl Default for XyChart {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for XyChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for XyChart {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (id, theme) = (self.id.clone(), self.theme.take());
        let style = std::mem::take(&mut self.style);
        let mut element = chart(move |frame| self.draw(frame)).id(id);
        if let Some(theme) = theme {
            element = element.theme(theme);
        }
        element.style().refine(&style);
        element
    }
}

/// Returns the finite values in ascending order, each once.
fn distinct(values: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut values: Vec<f64> = values.filter(|value| value.is_finite()).collect();
    values.sort_by(f64::total_cmp);
    values.dedup();
    values
}

/// Returns the least distance between two neighbors in ascending `values`.
fn least_gap(values: &[f64]) -> Option<f64> {
    let gaps = values.windows(2).map(|pair| pair[1] - pair[0]);
    gaps.min_by(f64::total_cmp)
}

/// Returns a format that tells apart two values a thousandth of a tick step apart, on a scale over `domain`.
fn readout(domain: (f64, f64)) -> Format {
    let step = tick_step(domain.0, domain.1, 10.0);
    Format::new(Specifier {
        comma: true,
        precision: precision_fixed(step / 1000.0),
        trim: true,
        notation: Notation::Fixed,
        ..Specifier::default()
    })
}

/// The x scale of a chart, picked by the kind of its first x value. It gives NaN for a value of another kind.
enum XScale {
    Time(Time),
    Number(Linear),
    Name(Band<SharedString>),
}

impl XScale {
    fn new(chart: &XyChart, range: (f64, f64)) -> Self {
        let values = || chart.series.iter().flat_map(|series| &series.points);
        let values = || values().map(|(x, _)| x);
        // On a continuous scale, the first and last bars reach half their room past their x values.
        let inset = if chart.has_bars() {
            let numbers = distinct(values().map(XValue::number));
            let share = match numbers[..] {
                [first, .., last] => least_gap(&numbers).map_or(1.0, |gap| gap / (last - first)),
                _ => 1.0,
            };
            (range.1 - range.0) * share / (1.0 + share) / 2.0
        } else {
            0.0
        };
        let inset_range = (range.0 + inset, range.1 - inset);
        match values().next() {
            Some(XValue::Time(_)) => {
                let instants = values().filter_map(|x| match x {
                    XValue::Time(instant) => Some(*instant),
                    _ => None,
                });
                Self::Time(Time::utc(instants, inset_range).time_zone(chart.zone()))
            }
            Some(XValue::Category(_)) => {
                let names = values().filter_map(|x| match x {
                    XValue::Category(name) => Some(name.clone()),
                    _ => None,
                });
                Self::Name(if chart.has_bars() {
                    Band::new(names, range).padding(BAR_PADDING)
                } else {
                    Band::points(names, range).padding(NAME_PADDING)
                })
            }
            Some(XValue::Number(_)) | None => {
                let scale = Linear::new(values().map(XValue::number), inset_range);
                let scattered = chart.series.iter().all(|series| series.mark == Mark::Dots);
                Self::Number(if scattered { scale.nice() } else { scale })
            }
        }
    }

    /// Returns the width along x that the bars at one x value share, on a plot `width` wide. It is zero without bars.
    fn bar_room(&self, chart: &XyChart, width: f64) -> f64 {
        if !chart.has_bars() {
            return 0.0;
        }
        if let Self::Name(scale) = self {
            return scale.bandwidth();
        }
        let points = chart.series.iter().flat_map(|series| &series.points);
        let positions = distinct(points.map(|(x, _)| self.at(x)));
        least_gap(&positions).unwrap_or(width / 2.0) * (1.0 - BAR_PADDING)
    }

    /// Returns `value` as text for the tooltip. An instant at midnight reads as its date.
    fn readout(&self, chart: &XyChart, value: &XValue) -> SharedString {
        match (self, value) {
            (Self::Number(scale), XValue::Number(number)) => {
                readout(scale.domain()).text(*number).into()
            }
            (_, XValue::Time(instant)) => {
                let local = chart.zone().to_datetime(*instant);
                let pattern = if local.time() == Default::default() {
                    "%b %-d, %Y"
                } else {
                    "%b %-d, %Y %H:%M"
                };
                local.strftime(pattern).to_string().into()
            }
            (_, XValue::Number(number)) => number.to_string().into(),
            (_, XValue::Category(name)) => name.clone(),
        }
    }

    fn at(&self, value: &XValue) -> f64 {
        match (self, value) {
            (Self::Time(scale), XValue::Time(instant)) => scale.at(*instant),
            (Self::Number(scale), XValue::Number(number)) => scale.at(*number),
            (Self::Name(scale), XValue::Category(name)) => scale.center(name),
            _ => f64::NAN,
        }
    }
}

impl Positional for XScale {
    type Value = XValue;

    fn range(&self) -> (f64, f64) {
        match self {
            Self::Time(scale) => scale.range(),
            Self::Number(scale) => scale.range(),
            Self::Name(scale) => scale.range(),
        }
    }

    fn ticks(&self, count: usize) -> Vec<Tick<XValue>> {
        fn wrapped<V: Into<XValue>>(ticks: Vec<Tick<V>>) -> Vec<Tick<XValue>> {
            let wrap = |tick: Tick<V>| Tick {
                value: tick.value.into(),
                position: tick.position,
                label: tick.label,
            };
            ticks.into_iter().map(wrap).collect()
        }
        match self {
            Self::Time(scale) => wrapped(scale.ticks(count)),
            Self::Number(scale) => wrapped(scale.ticks(count)),
            Self::Name(scale) => wrapped(Positional::ticks(scale, count)),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use gpui_vis_layout::jiff::Timestamp;

    use super::*;
    use crate::frame::{Recording, record};

    fn drawn(cx: &mut TestAppContext, chart: XyChart) -> Recording {
        record(cx, |frame| chart.draw(frame))
    }

    fn labels(recording: &Recording) -> Vec<String> {
        recording
            .texts()
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    }

    fn has_label(recording: &Recording, label: &str) -> bool {
        labels(recording).iter().any(|text| text == label)
    }

    #[gpui::test]
    fn timestamps_get_a_time_axis_in_the_chosen_zone(cx: &mut TestAppContext) {
        let instant = |text: &str| text.parse::<Timestamp>().expect("a timestamp");
        let days = [
            (instant("2024-03-01T00:00:00Z"), 1.0),
            (instant("2024-03-03T00:00:00Z"), 2.0),
        ];
        let chart = XyChart::new().series(Series::line("Level", days));
        let recording = drawn(cx, chart.time_zone(TimeZone::UTC));
        assert!(has_label(&recording, "March"), "{:?}", labels(&recording));
        assert!(has_label(&recording, "Sat 02"));
    }

    /// Returns the middle of the label that reads `label`.
    fn position(recording: &Recording, label: &str) -> f64 {
        let texts = recording.texts();
        let found = texts.iter().find(|(text, _)| text == label);
        found.unwrap_or_else(|| panic!("no {label} in {texts:?}")).1
    }

    fn near(first: f64, second: f64) -> bool {
        (first - second).abs() < 1e-9
    }

    #[gpui::test]
    fn numbers_get_a_linear_axis_that_ends_at_the_data(cx: &mut TestAppContext) {
        let chart = XyChart::new().series(Series::line("Level", [(0.5, 1.0), (4.5, 2.0)]));
        let recording = drawn(cx, chart);
        let (left, right) = (recording.quads()[0].x0, recording.quads()[0].x1);
        let one_unit = (right - left) / 4.0;
        assert!(near(position(&recording, "2"), left + one_unit * 1.5));
        assert!(near(position(&recording, "4"), right - one_unit * 0.5));
    }

    #[gpui::test]
    fn dots_alone_get_an_x_axis_rounded_outward(cx: &mut TestAppContext) {
        let chart = XyChart::new().series(Series::dots("Trials", [(0.3, 1.0), (4.6, 2.0)]));
        let recording = drawn(cx, chart);
        let (left, right) = (recording.quads()[0].x0, recording.quads()[0].x1);
        assert!(near(position(&recording, "0"), left));
        assert!(near(position(&recording, "4"), left + (right - left) * 0.8));
    }

    #[gpui::test]
    fn names_get_one_position_each_in_order_of_appearance(cx: &mut TestAppContext) {
        let first = Series::line("First", [("Mon", 1.0), ("Tue", 2.0)]);
        let second = Series::line("Second", [("Tue", 1.0), ("Wed", 2.0)]);
        let recording = drawn(cx, XyChart::new().series(first).series(second));
        let (left, right) = (recording.quads()[0].x0, recording.quads()[0].x1);
        let step = (right - left) / 3.0;
        assert_eq!(labels(&recording)[..3], ["Mon", "Tue", "Wed"]);
        assert!(near(position(&recording, "Mon"), left + step * 0.5));
        assert!(near(position(&recording, "Tue"), left + step * 1.5));
        assert!(near(position(&recording, "Wed"), left + step * 2.5));
    }

    #[gpui::test]
    fn an_area_includes_zero_and_a_line_does_not(cx: &mut TestAppContext) {
        let points = [(0.0, 10.0), (1.0, 12.0)];
        let line = drawn(cx, XyChart::new().series(Series::line("Level", points)));
        assert!(!has_label(&line, "0"), "{:?}", labels(&line));
        assert!(has_label(&line, "10") && has_label(&line, "12"));

        let area = drawn(cx, XyChart::new().series(Series::area("Level", points)));
        assert!(has_label(&area, "0") && has_label(&area, "10"));
        let rows = area.quads();
        let [fill, outline, ..] = area.paths()[..] else {
            panic!("expected a fill and its outline");
        };
        assert_eq!(fill.y1, rows[0].center().y);
        assert!(outline.y1 < fill.y1);
        assert_eq!((fill.x0, fill.x1), (rows[0].x0, rows[0].x1));
    }

    #[gpui::test]
    fn the_margins_fit_the_tick_labels_and_the_titles(cx: &mut TestAppContext) {
        let chart =
            |top: f64| XyChart::new().series(Series::line("Level", [(0.0, 0.0), (1.0, top)]));
        let width = |frame: &mut Frame<'_>, label: &str| frame.text_width(label.to_owned(), 12.0);
        let mut widths = (0.0, 0.0, 0.0);
        record(cx, |frame| {
            widths = (
                width(frame, "10"),
                width(frame, "100,000"),
                width(frame, "0.8"),
            );
        });
        let (short, long, last) = widths;

        let narrow = plot(&drawn(cx, chart(10.0)));
        assert_eq!(narrow.0, 9.0 + short + PADDING);
        assert_eq!(narrow.1, 6.0 + PADDING);
        assert!(near(narrow.2, 200.0 - last / 2.0 - PADDING));
        assert_eq!(narrow.3, 100.0 - 21.0 - PADDING);

        let wide = plot(&drawn(cx, chart(100_000.0)));
        assert_eq!(wide.0, 9.0 + long + PADDING);

        let dollars = "$,.0f".parse().expect("a valid specifier");
        let formatted = plot(&drawn(cx, chart(10.0).y_format(dollars)));
        assert!(formatted.0 > narrow.0);

        let titled = plot(&drawn(cx, chart(10.0).x_title("Hours").y_title("Level")));
        assert_eq!(titled.0, narrow.0 + 21.0);
        assert_eq!(titled.3, narrow.3 - 18.0);
    }

    #[gpui::test]
    fn the_dots_of_a_series_share_one_path_that_skips_gaps(cx: &mut TestAppContext) {
        let dots = Series::dots("Trials", [(0.0, 1.0), (1.0, f64::NAN), (2.0, 3.0)]);
        let line = Series::line("Level", [(0.0, 1.0), (1.0, 2.0), (2.0, 3.0)]);
        let recording = drawn(cx, XyChart::new().series(line).series(dots));
        let rows = recording.quads();
        let [line, dots, ..] = recording.paths()[..] else {
            panic!("expected one path per series");
        };
        assert_eq!((line.x0, line.x1), (rows[0].x0, rows[0].x1));
        assert_eq!(dots.x0, line.x0 - DOT_RADIUS);
        assert_eq!(dots.x1, line.x1 + DOT_RADIUS);
    }

    /// Returns the first `count` quads after the grid rows.
    fn bars(recording: &Recording, count: usize) -> Vec<Rect> {
        let quads = recording.quads();
        let rows = quads.iter().take_while(|quad| quad.x1 == quads[0].x1);
        quads[rows.count()..][..count].to_vec()
    }

    /// Returns the left, top, right and bottom of the plot area, from the first grid row and the left axis line.
    fn plot(recording: &Recording) -> (f64, f64, f64, f64) {
        let quads = recording.quads();
        let (left, right) = (quads[0].x0, quads[0].x1);
        // A tick of the bottom axis can stand on the left edge too. It is 6 high.
        let on_left_edge = |quad: &&Rect| quad.center().x == left && quad.height() > 6.0;
        let axis = quads.iter().find(on_left_edge).expect("a left axis line");
        (left, axis.y0, right, axis.y1)
    }

    #[gpui::test]
    fn bar_series_sit_side_by_side_in_the_band_of_their_name(cx: &mut TestAppContext) {
        let first = Series::bars("First", [("Mon", 2.0), ("Tue", 4.0)]);
        let second = Series::bars("Second", [("Mon", 4.0), ("Tue", 2.0)]);
        let recording = drawn(cx, XyChart::new().series(first).series(second));
        let (left, top, right, bottom) = plot(&recording);
        let [first_mon, first_tue, second_mon, second_tue] = bars(&recording, 4)[..] else {
            panic!("expected four bars");
        };
        let step = (right - left) / (2.0 + BAR_PADDING);
        assert!(near(first_mon.x0, left + step * BAR_PADDING));
        assert!(near(
            second_mon.x1,
            first_mon.x0 + step * (1.0 - BAR_PADDING)
        ));
        assert!(near(first_tue.x0, first_mon.x0 + step));
        assert!(first_mon.x1 < second_mon.x0 && second_mon.x0 < first_tue.x0);
        assert!(near(first_mon.width(), second_tue.width()));
        assert_eq!((first_tue.y0, first_tue.y1), (top, bottom));
        assert_eq!(
            (second_tue.y0, second_tue.y1),
            ((top + bottom) / 2.0, bottom)
        );
    }

    #[gpui::test]
    fn stacked_bars_start_where_the_series_before_ends(cx: &mut TestAppContext) {
        let first = Series::bars("First", [("Mon", 2.0), ("Tue", 4.0)]);
        let second = Series::bars("Second", [("Mon", 6.0), ("Tue", f64::NAN)]);
        let line = Series::line("Mean", [("Mon", 1.0), ("Tue", 1.0)]);
        let chart = XyChart::new().series(first).series(second).series(line);
        let recording = drawn(cx, chart.stacked());
        let (left, top, right, bottom) = plot(&recording);
        let [first_mon, first_tue, second_mon] = bars(&recording, 3)[..] else {
            panic!("expected three bars");
        };
        let step = (right - left) / (2.0 + BAR_PADDING);
        assert!(near(first_mon.width(), step * (1.0 - BAR_PADDING)));
        assert_eq!((first_mon.x0, first_mon.x1), (second_mon.x0, second_mon.x1));
        assert_eq!((first_mon.y0, first_mon.y1), (second_mon.y1, bottom));
        assert_eq!(second_mon.y0, top);
        assert_eq!(first_tue.y0, (top + bottom) / 2.0);
        assert!(near(recording.paths()[0].y0, bottom - (bottom - top) / 8.0));
    }

    #[gpui::test]
    fn bars_over_numbers_are_as_wide_as_the_closest_two_allow(cx: &mut TestAppContext) {
        let chart =
            XyChart::new().series(Series::bars("Count", [(1.0, 2.0), (2.0, 4.0), (4.0, 1.0)]));
        let recording = drawn(cx, chart);
        let (left, _, right, _) = plot(&recording);
        let [first, second, last] = bars(&recording, 3)[..] else {
            panic!("expected three bars");
        };
        let room = (right - left) / 4.0;
        assert!(near(first.width(), room * (1.0 - BAR_PADDING)));
        assert!(near(first.center().x, left + room / 2.0));
        assert!(near(second.center().x, left + room * 1.5));
        assert!(near(last.center().x, right - room / 2.0));

        let alone = drawn(
            cx,
            XyChart::new().series(Series::bars("Count", [(1.0, 2.0)])),
        );
        let (left, _, right, _) = plot(&alone);
        let bar = bars(&alone, 1)[0];
        assert!(near(bar.center().x, (left + right) / 2.0));
        assert!(near(
            bar.width(),
            (right - left) / 2.0 * (1.0 - BAR_PADDING)
        ));
    }

    #[gpui::test]
    fn a_straight_series_keeps_a_few_points_per_pixel_column(cx: &mut TestAppContext) {
        let wave = |step: u32| (f64::from(step), f64::from(step * 7919 % 101));
        let dense = || (0..50_000).map(wave);
        let longest = |recording: &Recording| recording.path_lengths().into_iter().max();

        // The frame is 200 wide, and a column keeps four points at most.
        let line = drawn(cx, XyChart::new().series(Series::line("Wave", dense())));
        assert!(longest(&line) <= Some(800), "{:?}", longest(&line));
        // The fill adds two corners on the baseline and the closing element.
        let area = drawn(cx, XyChart::new().series(Series::area("Wave", dense())));
        assert!(longest(&area) <= Some(1700), "{:?}", longest(&area));

        let smooth = Series::line("Wave", dense()).curve(Curve::MonotoneX);
        let smooth = drawn(cx, XyChart::new().series(smooth));
        assert_eq!(longest(&smooth), Some(50_000));
    }

    #[gpui::test]
    fn stacked_areas_rest_on_the_area_before(cx: &mut TestAppContext) {
        let first = Series::area("First", [(0.0, 2.0), (1.0, 4.0)]);
        let second = Series::area("Second", [(0.0, 2.0), (1.0, 4.0)]);
        let recording = drawn(cx, XyChart::new().series(first).series(second).stacked());
        let (_, top, _, bottom) = plot(&recording);
        let [first_fill, first_line, second_fill, second_line, ..] = recording.paths()[..] else {
            panic!("expected two fills and two outlines");
        };
        assert_eq!(
            (first_fill.y0, first_fill.y1),
            ((top + bottom) / 2.0, bottom)
        );
        assert_eq!((second_fill.y0, second_fill.y1), (top, first_line.y1));
        assert_eq!(second_line.y1, first_line.y0);
    }

    #[gpui::test]
    fn the_x_value_nearest_the_pointer_gets_a_rule_and_a_tooltip(cx: &mut TestAppContext) {
        let line = Series::line("Level", [(0.0, 0.0), (1.0, 8.0), (2.0, 4.0)]);
        let mut recording = drawn(cx, XyChart::new().series(line));
        let (left, top, _, bottom) = plot(&recording);
        assert!(left < 30.0, "the pointer of `record` is at (30, 40)");
        let rule = Rect::new(left - 0.5, top, left + 0.5, bottom);
        let [.., rule_drawn, dot] = recording.quads()[..] else {
            panic!("expected a rule and a dot on the hovered point");
        };
        assert_eq!(rule_drawn, rule);
        assert_eq!(dot.center(), Point::new(left, bottom));
        let [tooltip] = &recording.tooltips()[..] else {
            panic!("expected one tooltip");
        };
        assert_eq!(tooltip.at, Point::new(left, bottom));
    }

    #[gpui::test]
    fn the_bars_nearest_the_pointer_get_a_band_and_a_tooltip(cx: &mut TestAppContext) {
        let first = Series::bars("First", [("Mon", 2.0), ("Tue", 4.0)]);
        let second = Series::bars("Second", [("Mon", 6.0), ("Tue", 1.0)]);
        let chart = XyChart::new().series(first).series(second).stacked();
        let mut recording = drawn(cx, chart);
        let (left, top, right, bottom) = plot(&recording);
        let step = (right - left) / (2.0 + BAR_PADDING);
        let band = *recording.quads().last().expect("a band");
        assert!(near(band.x0, left + step * BAR_PADDING));
        assert!(near(band.width(), step * (1.0 - BAR_PADDING)));
        assert_eq!((band.y0, band.y1), (top, bottom));
        assert!(recording.paths().is_empty());
        let [tooltip] = &recording.tooltips()[..] else {
            panic!("expected one tooltip");
        };
        assert_eq!(tooltip.at, Point::new(band.center().x, top));
    }

    #[gpui::test]
    fn readouts_follow_the_scale(cx: &mut TestAppContext) {
        assert_eq!(readout((0.0, 700.0)).text(93.24), "93.24");
        assert_eq!(readout((0.0, 700.0)).text(1293.0), "1,293");
        assert_eq!(readout((0.0, 0.01)).text(0.00123456), "0.001235");

        let instant = |text: &str| XValue::Time(text.parse::<Timestamp>().expect("a timestamp"));
        let chart = XyChart::new().time_zone(TimeZone::UTC);
        let x = XScale::new(&chart, (0.0, 1.0));
        assert_eq!(
            x.readout(&chart, &instant("2024-03-05T00:00:00Z")),
            "Mar 5, 2024"
        );
        assert_eq!(
            x.readout(&chart, &instant("2024-03-05T09:30:00Z")),
            "Mar 5, 2024 09:30"
        );
        assert_eq!(x.readout(&chart, &XValue::Number(0.25)), "0.25");
        assert_eq!(x.readout(&chart, &XValue::Category("Mon".into())), "Mon");
        let _ = cx;
    }

    #[gpui::test]
    fn a_chart_without_series_draws_its_axes(cx: &mut TestAppContext) {
        let recording = drawn(cx, XyChart::new());
        assert!(has_label(&recording, "0.0") && has_label(&recording, "1.0"));
        assert!(recording.paths().is_empty());
    }
}
