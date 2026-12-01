//! Datasets for the examples.

use std::rc::Rc;

use gpui_vis::jiff::{Timestamp, civil::Date, tz::TimeZone};

/// One trading day of Apple stock.
pub struct Stock {
    /// The start of the trading day in UTC.
    pub date: Timestamp,
    /// The closing price in US dollars.
    pub close: f64,
}

/// Returns Apple's daily closing price from April 2007 to May 2012, oldest first.
///
/// The data comes from `@visx/mock-data`.
pub fn apple_stock() -> Rc<[Stock]> {
    include_str!("data/apple_stock.csv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (date, close) = line.split_once(',')?;
            let midnight = date.parse::<Date>().ok()?.at(0, 0, 0, 0);
            Some(Stock {
                date: TimeZone::UTC.to_timestamp(midnight).ok()?,
                close: close.parse().ok()?,
            })
        })
        .collect()
}
