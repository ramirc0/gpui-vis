//! Grouped bars: one band scale for the days and a second one inside each day's band.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{Legend, Margin, Rect, Theme, axis, chart, grid, scale};

use crate::data::{CITIES, CityDay, city_temperatures};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 24.0,
    bottom: 40.0,
    left: 64.0,
};

struct GroupedExample {
    days: Rc<[CityDay]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| GroupedExample {
        days: city_temperatures(),
    })
    .into()
}

impl Render for GroupedExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let days = self.days.clone();
        let color = scale::Ordinal::new(CITIES, Theme::default().palette);
        let legend = Legend::new(color.entries());
        let bars = chart(move |frame| {
            let days = &days[..days.len().min(8)];
            let mut plot = frame.inset(MARGIN);
            let x = scale::Band::new(days.iter().map(|day| day.date), plot.x_range()).padding(0.2);
            let city = scale::Band::new(CITIES, (0.0, x.bandwidth())).padding(0.1);
            let temperatures = days.iter().flat_map(|day| day.temperatures);
            let y = scale::Linear::new(temperatures, plot.y_range())
                .including(0.0)
                .nice();

            plot.draw(grid::rows(&y));
            for day in days.iter() {
                for (name, temperature) in CITIES.iter().zip(day.temperatures) {
                    let left = x.at(&day.date) + city.at(name);
                    let bar =
                        Rect::new(left, y.at(temperature), left + city.bandwidth(), y.at(0.0));
                    plot.fill(bar, color[name]);
                }
            }
            plot.draw(axis::bottom(&x).format(|date| date.strftime("%b %-d").to_string()));
            plot.draw(axis::left(&y).title("Temperature (°F)"));
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(legend.pt_4().pl_16())
            .child(bars.flex_1())
    }
}
