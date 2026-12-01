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

/// A city's temperatures over a year, in degrees Celsius.
pub struct Climate {
    /// The city's name.
    pub city: &'static str,
    /// The mean daily low of each month, January first.
    pub lows: [f64; 12],
    /// The mean daily high of each month, January first.
    pub highs: [f64; 12],
}

/// The short names of the months, January first.
pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Returns rounded monthly temperature normals for two cities. They are sample values, not a source.
pub fn climates() -> [Climate; 2] {
    [
        Climate {
            city: "New York",
            lows: [
                -2.8, -1.7, 1.8, 7.1, 12.2, 17.6, 20.5, 19.9, 16.0, 10.0, 5.3, 0.0,
            ],
            highs: [
                3.5, 5.3, 9.8, 16.2, 21.6, 26.3, 29.1, 28.2, 24.3, 18.0, 12.1, 6.4,
            ],
        },
        Climate {
            city: "San Francisco",
            lows: [
                7.8, 8.9, 9.4, 10.0, 11.1, 12.2, 12.8, 13.3, 13.3, 12.8, 10.6, 8.3,
            ],
            highs: [
                13.9, 15.6, 16.7, 17.8, 18.9, 20.6, 20.6, 21.1, 22.8, 21.7, 17.8, 13.9,
            ],
        },
    ]
}

/// One product scored from 0 to 10 on each of [`TRAITS`].
pub struct Scores {
    /// The product's name.
    pub name: &'static str,
    /// One score for each trait, in the order of [`TRAITS`].
    pub scores: [f64; 6],
}

/// What each entry of [`Scores::scores`] rates.
pub const TRAITS: [&str; 6] = [
    "Cushioning",
    "Grip",
    "Low weight",
    "Durability",
    "Breathability",
    "Value",
];

/// Returns invented scores for three running shoes.
pub fn shoe_scores() -> [Scores; 3] {
    [
        Scores {
            name: "Trail",
            scores: [6.0, 9.5, 4.0, 9.0, 5.0, 6.5],
        },
        Scores {
            name: "Road",
            scores: [9.0, 5.0, 6.5, 7.0, 7.5, 7.0],
        },
        Scores {
            name: "Track",
            scores: [3.0, 7.0, 9.5, 4.0, 9.0, 4.5],
        },
    ]
}
