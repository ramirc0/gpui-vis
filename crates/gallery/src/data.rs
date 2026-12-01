//! Datasets for the examples.

use std::rc::Rc;

/// One trading day of Apple stock.
pub struct Stock {
    /// The calendar date, as `YYYY-MM-DD`.
    pub date: &'static str,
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
            Some(Stock {
                date,
                close: close.parse().ok()?,
            })
        })
        .collect()
}
