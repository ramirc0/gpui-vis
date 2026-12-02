//! Two cities' temperatures, with the space between the lines colored by which city is warmer.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{
    Curve, Legend, Margin, Stroke, Theme, axis, chart, grid, jiff::tz::TimeZone, scale, shape,
};

use crate::data::{CITIES, CityDay, city_temperatures};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 40.0,
    left: 56.0,
};

struct ThresholdExample {
    days: Rc<[CityDay]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| ThresholdExample {
        days: city_temperatures(),
    })
    .into()
}

impl Render for ThresholdExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let days = self.days.clone();
        let palette = Theme::default().palette;
        let (warmer, cooler) = (palette[1], palette[0]);
        let legend = Legend::new([
            (format!("{} warmer", CITIES[0]), warmer.opacity(0.5)),
            (format!("{} warmer", CITIES[1]), cooler.opacity(0.5)),
        ]);
        let temperatures = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let dates: Vec<_> = days
                .iter()
                .filter_map(|day| TimeZone::UTC.to_timestamp(day.date.at(0, 0, 0, 0)).ok())
                .collect();
            let x = scale::Time::utc(dates.iter().copied(), plot.x_range());
            let both = days
                .iter()
                .flat_map(|day| [day.temperatures[0], day.temperatures[1]]);
            let y = scale::Linear::new(both, plot.y_range()).nice();
            let (x, y) = (&x, &y);
            let city = |index: usize| {
                let placed = dates.iter().zip(days.iter());
                placed.map(move |(date, day)| (x.at(*date), y.at(day.temperatures[index])))
            };

            plot.draw(grid::rows(y));
            let regions = shape::difference(city(0), city(1), Curve::Basis);
            plot.fill(regions.above, warmer.opacity(0.5));
            plot.fill(regions.below, cooler.opacity(0.5));
            plot.stroke(
                shape::line(city(0), Curve::Basis),
                Stroke::new(plot.theme().text).width(1.5),
            );
            plot.stroke(
                shape::line(city(1), Curve::Basis),
                Stroke::new(plot.theme().text).dashed(4.0, 2.0),
            );
            plot.draw(axis::bottom(x));
            plot.draw(axis::left(y).title("Temperature (°F)"));
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(div().px_4().pt_3().child(legend))
            .child(temperatures.flex_1())
    }
}
