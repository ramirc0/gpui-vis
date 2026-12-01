//! One axis for each continuous scale, with grid columns at its ticks.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Frame, Label, Margin, axis, chart, grid,
    jiff::{Timestamp, civil::date, tz::TimeZone},
    scale::{self, Positional},
};

const ROW_HEIGHT: f64 = 66.0;
const GRID_HEIGHT: f64 = 14.0;

struct AxesExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| AxesExample).into()
}

/// Draws row number `index`: a name, a strip of grid columns and a bottom axis.
fn row<S: Positional>(frame: &mut Frame<'_>, index: usize, name: &'static str, scale: &S) {
    let top = 16.0 + index as f64 * ROW_HEIGHT;
    let below = (frame.height() - top - GRID_HEIGHT).max(0.0);
    let mut strip = frame.inset(Margin {
        top,
        right: 32.0,
        bottom: below,
        left: 96.0,
    });
    strip.draw(grid::columns(scale));
    strip.draw(axis::bottom(scale));
    strip.draw(Label::new(name).at((-12.0, GRID_HEIGHT)).left_of());
}

fn utc(year: i16, month: i8, day: i8) -> Timestamp {
    TimeZone::UTC
        .to_timestamp(date(year, month, day).at(0, 0, 0, 0))
        .expect("a date within jiff's range")
}

impl Render for AxesExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let range = (0.0, (frame.width() - 128.0).max(0.0));
            let linear = scale::Linear::new([0.0, 1250.0], range);
            let log = scale::Log::new([1.0, 100_000.0], range);
            let sqrt = scale::Pow::sqrt([0.0, 1250.0], range);
            let symlog = scale::Symlog::new([-1000.0, 1000.0], range);
            let radial = scale::Radial::new([0.0, 1250.0], range);
            let months = scale::Time::utc([utc(2024, 1, 1), utc(2024, 9, 1)], range);
            let hours = scale::Time::utc([utc(2024, 3, 9), utc(2024, 3, 11)], range);

            row(frame, 0, "Linear", &linear);
            row(frame, 1, "Log", &log);
            row(frame, 2, "Pow (sqrt)", &sqrt);
            row(frame, 3, "Symlog", &symlog);
            row(frame, 4, "Radial", &radial);
            row(frame, 5, "Time, months", &months);
            row(frame, 6, "Time, hours", &hours);
        })
    }
}
