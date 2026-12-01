//! A year of temperatures around a circle: radial bands, a closed radial line and turned labels.

use std::f64::consts::TAU;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Curve, Label, Line, Stroke, chart, scale, shape};

use crate::data::{MONTHS, climates};

const CURVE: Curve = Curve::CatmullRomClosed { alpha: 0.5 };

struct RadialExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| RadialExample).into()
}

impl Render for RadialExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let climates = climates();
            let center = frame.center().to_vec2();
            let outer = (frame.width().min(frame.height()) / 2.0 - 36.0).max(0.0);
            let radius = scale::Linear::new([-5.0, 30.0], (outer * 0.2, outer));
            let angle = |month: usize| month as f64 / 12.0 * TAU;
            let at = |month: usize, degrees: f64| {
                shape::polar(angle(month), radius.at(degrees)) + center
            };
            let (grid, axis) = (frame.theme().grid, frame.theme().axis);

            for tick in radius.ticks(4) {
                frame.stroke(Circle::new(center.to_point(), tick.position), grid);
            }
            for (month, name) in MONTHS.into_iter().enumerate() {
                let turn = angle(month);
                frame.stroke(
                    Line::new(
                        shape::polar(turn + TAU / 24.0, outer * 0.2) + center,
                        shape::polar(turn + TAU / 24.0, outer) + center,
                    ),
                    grid,
                );
                let upright = turn.cos() >= -1e-9;
                let label = Label::new(name).at(shape::polar(turn, outer + 8.0) + center);
                frame.draw(if upright {
                    label.above().rotated(turn.to_degrees())
                } else {
                    label.below().rotated(turn.to_degrees() + 180.0)
                });
            }

            let cities = climates.iter().zip(frame.theme().palette.clone());
            for (index, (climate, color)) in cities.enumerate() {
                let months = 0..12;
                frame.fill(
                    shape::area_between(
                        months.clone().map(|month| at(month, climate.lows[month])),
                        months.clone().map(|month| at(month, climate.highs[month])),
                        CURVE,
                    ),
                    color.opacity(0.25),
                );
                let middle = |month: usize| (climate.lows[month] + climate.highs[month]) / 2.0;
                frame.stroke(
                    shape::line(months.map(|month| at(month, middle(month))), CURVE),
                    Stroke::new(color).width(2.0),
                );
                let row = (index as f64 - 0.5) * 18.0;
                frame.draw(
                    Label::new(climate.city)
                        .at(frame.center() + (0.0, row))
                        .color(color)
                        .centered(),
                );
            }
            for tick in radius.ticks(4) {
                frame.draw(
                    Label::new(format!("{}°C", tick.label))
                        .at(shape::polar(angle(0), tick.position) + center)
                        .size(10.0)
                        .color(axis)
                        .centered(),
                );
            }
        })
    }
}
