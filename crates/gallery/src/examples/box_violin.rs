//! A year of daily temperatures in three cities, each as a violin with a box plot inside.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Circle, Curve, Line, Margin, Rect, Stroke, axis, chart, grid, scale, shape,
    stats::{BoxSummary, Density},
};

use crate::data::{CITIES, CityDay, city_temperatures};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 56.0,
};
/// Half the width of each box, in pixels.
const BOX: f64 = 9.0;

struct BoxViolinExample {
    days: Rc<[CityDay]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| BoxViolinExample {
        days: city_temperatures(),
    })
    .into()
}

impl Render for BoxViolinExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let days = self.days.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let (palette, text) = (plot.theme().palette.clone(), plot.theme().text);
            let surface = plot.theme().surface;
            let temperatures = |city: usize| days.iter().map(move |day| day.temperatures[city]);
            let curves = [0, 1, 2].map(|city| Density::new(temperatures(city)).curve(80));
            let x = scale::Band::new(CITIES, plot.x_range()).padding(0.25);
            let reached = curves.iter().flatten().map(|point| point.0);
            let y = scale::Linear::new(reached, plot.y_range()).nice();

            plot.draw(grid::rows(&y));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y).title("Temperature (°F)"));
            for (city, name) in CITIES.iter().enumerate() {
                let (middle, color, curve) = (x.center(name), palette[city], &curves[city]);

                let peak = curve.iter().map(|point| point.1).fold(0.0, f64::max);
                let reach = |density: f64| density / peak * x.bandwidth() / 2.0;
                let side = |sign: f64| {
                    curve
                        .iter()
                        .map(move |&(value, density)| (middle + sign * reach(density), y.at(value)))
                };
                let violin = shape::area_between(side(-1.0), side(1.0), Curve::Basis);
                plot.fill(violin, color.opacity(0.35));

                let Some(summary) = BoxSummary::of(temperatures(city)) else {
                    continue;
                };
                let whisker = Line::new((middle, y.at(summary.low)), (middle, y.at(summary.high)));
                plot.stroke(whisker, Stroke::new(text).width(1.5));
                let quartiles = Rect::new(
                    middle - BOX,
                    y.at(summary.q3),
                    middle + BOX,
                    y.at(summary.q1),
                );
                plot.fill(quartiles, color);
                let median = y.at(summary.median);
                let median = Line::new((middle - BOX, median), (middle + BOX, median));
                plot.stroke(median, Stroke::new(surface).width(2.0));
                for outlier in &summary.outliers {
                    plot.stroke(Circle::new((middle, y.at(*outlier)), 2.5), text);
                }
                let is_hovered = plot
                    .pointer()
                    .is_some_and(|pointer| (pointer.x - middle).abs() < x.bandwidth() / 2.0);
                if is_hovered {
                    let tip = format!(
                        "{name}  median {:.1}°F, quartiles {:.1} to {:.1}",
                        summary.median, summary.q1, summary.q3
                    );
                    plot.tooltip((middle, y.at(summary.q3)), tip);
                }
            }
        })
    }
}
