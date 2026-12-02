//! `XyChart` pages: charts that work out their own scales, margins, axes and tooltip.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{
    Curve, Legend, Series, Swatch, Theme, XyChart,
    jiff::{Timestamp, tz::TimeZone},
    scale,
};

use crate::data::{
    BROWSERS, BrowserMonth, CITIES, CityDay, MONTHS, Stock, apple_stock, city_temperatures,
    climates, clustered_points, monthly_browser_usage,
};

struct AreaExample {
    stock: Rc<[Stock]>,
}

/// Opens the page with a stock's closing price as an area over time.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| AreaExample {
        stock: apple_stock(),
    })
    .into()
}

impl Render for AreaExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let closes = self.stock.iter().map(|day| (day.date, day.close));
        XyChart::new()
            .series(Series::area("Close", closes).curve(Curve::MonotoneX))
            .y_title("Close (USD)")
            .time_zone(TimeZone::UTC)
            .size_full()
    }
}

/// Puts a legend with one entry per name above `chart`. The colors are the ones the chart gives its series.
fn with_legend(
    names: impl IntoIterator<Item = &'static str>,
    swatch: Swatch,
    chart: XyChart,
) -> impl IntoElement {
    let color = scale::Ordinal::new(names, Theme::default().palette);
    let legend = Legend::new(color.entries()).swatch(swatch);
    div()
        .flex()
        .flex_col()
        .size_full()
        .child(legend.pt_4().pl_16())
        .child(chart.flex_1())
}

struct GroupedExample {
    days: Rc<[CityDay]>,
}

/// Opens the page with one bar per city for each day.
pub fn open_grouped(cx: &mut App) -> AnyView {
    cx.new(|_| GroupedExample {
        days: city_temperatures(),
    })
    .into()
}

impl Render for GroupedExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let days = &self.days[..self.days.len().min(8)];
        let mut chart = XyChart::new().y_title("Temperature (°F)");
        for (index, city) in CITIES.into_iter().enumerate() {
            let temperatures = days.iter().map(|day| {
                let date = day.date.strftime("%b %-d").to_string();
                (date, day.temperatures[index])
            });
            chart = chart.series(Series::bars(city, temperatures));
        }
        with_legend(CITIES, Swatch::Square, chart)
    }
}

struct StackedExample {
    months: Rc<[BrowserMonth]>,
}

/// Opens the page with each month's browser shares stacked into one bar.
pub fn open_stacked(cx: &mut App) -> AnyView {
    cx.new(|_| StackedExample {
        months: monthly_browser_usage(),
    })
    .into()
}

impl Render for StackedExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut chart = XyChart::new()
            .y_title("Share of page views (%)")
            .time_zone(TimeZone::UTC)
            .stacked();
        for (index, browser) in BROWSERS.into_iter().enumerate() {
            let shares = self.months.iter().filter_map(|month| {
                let midnight = month.first_day.at(0, 0, 0, 0);
                let start: Timestamp = TimeZone::UTC.to_timestamp(midnight).ok()?;
                Some((start, month.shares[index]))
            });
            chart = chart.series(Series::bars(browser, shares));
        }
        with_legend(BROWSERS, Swatch::Square, chart)
    }
}

struct LinesExample;

/// Opens the page with a line per city, over the months by name.
pub fn open_lines(cx: &mut App) -> AnyView {
    cx.new(|_| LinesExample).into()
}

impl Render for LinesExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let climates = climates();
        let mut chart = XyChart::new()
            .x_title("Month")
            .y_title("Mean daily high (°C)");
        for climate in &climates {
            let highs = MONTHS.into_iter().zip(climate.highs);
            let curve = Curve::CatmullRom { alpha: 0.5 };
            chart = chart.series(Series::line(climate.city, highs).curve(curve));
        }
        with_legend(climates.map(|climate| climate.city), Swatch::Line, chart)
    }
}

struct DotsExample {
    points: Rc<[(f64, f64)]>,
}

/// Opens the page with a scatter of points over two number axes.
pub fn open_dots(cx: &mut App) -> AnyView {
    cx.new(|_| DotsExample {
        points: clustered_points(300),
    })
    .into()
}

impl Render for DotsExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        XyChart::new()
            .series(Series::dots("Sample", self.points.iter().copied()))
            .x_title("x")
            .y_title("y")
            .size_full()
    }
}
