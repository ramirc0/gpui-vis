//! Axes on all four edges of one plot, with formats, explicit marks and an offset.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Curve, Margin, Stroke, axis, chart,
    format::Format,
    grid,
    scale::{self, Tick},
    shape,
};

const MARGIN: Margin = Margin {
    top: 56.0,
    right: 72.0,
    bottom: 56.0,
    left: 72.0,
};

/// Water's boiling point in degrees Celsius at an altitude in meters.
fn boiling_point(altitude: f64) -> f64 {
    100.0 - altitude / 300.0
}

struct EdgesExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| EdgesExample).into()
}

impl Render for EdgesExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let mut plot = frame.inset(MARGIN);
            let meters = scale::Linear::new([0.0, 9000.0], plot.x_range());
            let celsius = scale::Linear::new([70.0, 100.0], plot.y_range());
            let fahrenheit = scale::Linear::new([158.0, 212.0], plot.y_range());
            let degrees: Format = ".0f".parse().expect("a valid specifier");
            let summits = [
                ("Mont Blanc", 4806.0),
                ("Denali", 6190.0),
                ("Everest", 8849.0),
            ]
            .map(|(label, altitude)| Tick {
                value: altitude,
                position: meters.at(altitude),
                label: label.into(),
            });

            let dots = Stroke::new(plot.theme().grid).dashed(1.0, 3.0);
            plot.draw(grid::rows(&celsius).stroke(dots));
            plot.draw(
                grid::columns(&meters)
                    .marks(summits.to_vec())
                    .stroke(plot.theme().axis),
            );

            let curve = (0..=90).map(|step| {
                let altitude = f64::from(step) * 100.0;
                (meters.at(altitude), celsius.at(boiling_point(altitude)))
            });
            plot.stroke(
                shape::line(curve, Curve::Linear),
                Stroke::new(plot.theme().palette[2]).width(2.0),
            );

            plot.draw(axis::bottom(&meters).offset(8.0).title("Altitude (m)"));
            plot.draw(axis::top(&meters).marks(summits.into()));
            plot.draw(
                axis::left(&celsius)
                    .offset(8.0)
                    .format(|value| format!("{}°C", degrees.text(*value))),
            );
            plot.draw(
                axis::right(&fahrenheit)
                    .offset(8.0)
                    .format(|value| format!("{}°F", degrees.text(*value))),
            );
        })
    }
}
