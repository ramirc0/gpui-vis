//! Calendar intervals for time ticks, after d3-time's `interval.js` and `ticks.js`.
//!
//! One difference from d3: days in steps of two or more count from the Unix
//! epoch in every zone, so they stay evenly spaced across a month's end. d3
//! does that for UTC only.

use jiff::{Timestamp, ToSpan, civil, tz::TimeZone};

use super::tick_step;

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const WEEK: i64 = 7 * DAY;
const MONTH: i64 = 30 * DAY;
const YEAR: i64 = 365 * DAY;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Unit {
    Millisecond,
    Second,
    Minute,
    Hour,
    Day,
    /// Weeks start on Sunday.
    Week,
    Month,
    Year,
}

/// The intervals that ticks are chosen from, with their typical lengths in milliseconds.
const LADDER: [(Unit, i64, i64); 18] = [
    (Unit::Second, 1, SECOND),
    (Unit::Second, 5, 5 * SECOND),
    (Unit::Second, 15, 15 * SECOND),
    (Unit::Second, 30, 30 * SECOND),
    (Unit::Minute, 1, MINUTE),
    (Unit::Minute, 5, 5 * MINUTE),
    (Unit::Minute, 15, 15 * MINUTE),
    (Unit::Minute, 30, 30 * MINUTE),
    (Unit::Hour, 1, HOUR),
    (Unit::Hour, 3, 3 * HOUR),
    (Unit::Hour, 6, 6 * HOUR),
    (Unit::Hour, 12, 12 * HOUR),
    (Unit::Day, 1, DAY),
    (Unit::Day, 2, 2 * DAY),
    (Unit::Week, 1, WEEK),
    (Unit::Month, 1, MONTH),
    (Unit::Month, 3, 3 * MONTH),
    (Unit::Year, 1, YEAR),
];

/// Every `step`-th boundary of a calendar unit, such as every third month.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Interval {
    unit: Unit,
    step: i64,
}

impl Interval {
    /// Returns one of every `step` boundaries of `unit`.
    ///
    /// Seconds, minutes and hours count within their minute, hour and day.
    /// Months count within their year. Days and milliseconds count from the
    /// Unix epoch, and years from year zero.
    pub(super) fn every(unit: Unit, step: f64) -> Option<Self> {
        let step = step.floor();
        (step.is_finite() && step > 0.0).then_some(Self {
            unit,
            step: step as i64,
        })
    }

    /// Returns the interval that gives about `count` ticks between two instants in epoch milliseconds.
    pub(super) fn for_ticks(start: f64, stop: f64, count: f64) -> Option<Self> {
        let target = (stop - start).abs() / count;
        let above = LADDER.partition_point(|&(_, _, length)| length as f64 <= target);
        if above == LADDER.len() {
            let year = YEAR as f64;
            return Self::every(Unit::Year, tick_step(start / year, stop / year, count));
        } else if above == 0 {
            return Self::every(Unit::Millisecond, tick_step(start, stop, count).max(1.0));
        }
        let (below_length, above_length) = (LADDER[above - 1].2 as f64, LADDER[above].2 as f64);
        let nearest = if target / below_length < above_length / target {
            above - 1
        } else {
            above
        };
        let (unit, step, _) = LADDER[nearest];
        Some(Self { unit, step })
    }

    /// Returns the latest boundary at or before `instant`. Out of jiff's range, returns `instant`.
    pub(super) fn floor(self, instant: Timestamp, zone: &TimeZone) -> Timestamp {
        let step = self.step;
        let milliseconds = instant.as_millisecond();
        let local = zone.to_datetime(instant);
        let date = local.date();
        let floored = match self.unit {
            Unit::Millisecond => at(milliseconds.div_euclid(step) * step),
            Unit::Second => at(milliseconds.div_euclid(step * SECOND) * step * SECOND),
            Unit::Minute => {
                let minute = milliseconds - milliseconds.rem_euclid(MINUTE);
                at(minute - i64::from(local.minute()) % step * MINUTE)
            }
            Unit::Hour => {
                let minute = milliseconds - milliseconds.rem_euclid(MINUTE);
                let mut hour = minute - i64::from(local.minute()) * MINUTE;
                // d3 steps back an hour at a time, which stays right when a day has 23 or 25 hours.
                while at(hour)
                    .is_some_and(|hour| i64::from(zone.to_datetime(hour).hour()) % step != 0)
                {
                    hour -= HOUR;
                }
                at(hour)
            }
            Unit::Day => {
                let day_number = i64::from(
                    date.since(civil::date(1970, 1, 1))
                        .map_or(0, |span| span.get_days()),
                );
                midnight(date.checked_sub(day_number.rem_euclid(step).days()), zone)
            }
            Unit::Week => {
                let weekday = i64::from(date.weekday().to_sunday_zero_offset());
                midnight(date.checked_sub(weekday.days()), zone)
            }
            Unit::Month => {
                let month = i64::from(date.month() - 1);
                midnight(
                    civil::Date::new(date.year(), (month - month % step) as i8 + 1, 1),
                    zone,
                )
            }
            Unit::Year => {
                let year = i64::from(date.year()).div_euclid(step) * step;
                midnight(civil::Date::new(year as i16, 1, 1), zone)
            }
        };
        floored.unwrap_or(instant)
    }

    /// Returns the boundary after `boundary`, which must be one. Out of jiff's range, returns `boundary`.
    fn next(self, boundary: Timestamp, zone: &TimeZone) -> Timestamp {
        let step = self.step;
        let milliseconds = boundary.as_millisecond();
        let date = zone.to_datetime(boundary).date();
        let next = match self.unit {
            Unit::Millisecond => at(milliseconds + step),
            Unit::Second => at(milliseconds + step * SECOND),
            Unit::Minute => at(milliseconds + step * MINUTE),
            Unit::Hour => {
                let mut hour = milliseconds + HOUR;
                while at(hour)
                    .is_some_and(|hour| i64::from(zone.to_datetime(hour).hour()) % step != 0)
                {
                    hour += HOUR;
                }
                at(hour)
            }
            Unit::Day => midnight(date.checked_add(step.days()), zone),
            Unit::Week => midnight(date.checked_add(7.days()), zone),
            Unit::Month => midnight(date.checked_add(step.months()), zone),
            Unit::Year => midnight(date.checked_add(step.years()), zone),
        };
        next.map_or(boundary, |next| self.floor(next, zone))
    }

    /// Returns the earliest boundary at or after `instant`.
    pub(super) fn ceil(self, instant: Timestamp, zone: &TimeZone) -> Timestamp {
        let before = at(instant.as_millisecond() - 1).unwrap_or(instant);
        self.next(self.floor(before, zone), zone)
    }

    /// Returns every boundary from `start` to `stop`, both inclusive.
    pub(super) fn range(
        self,
        start: Timestamp,
        stop: Timestamp,
        zone: &TimeZone,
    ) -> Vec<Timestamp> {
        let mut boundaries = Vec::new();
        let mut boundary = self.ceil(start, zone);
        while boundary <= stop {
            boundaries.push(boundary);
            let next = self.next(boundary, zone);
            if next <= boundary {
                break;
            }
            boundary = next;
        }
        boundaries
    }
}

fn at(milliseconds: i64) -> Option<Timestamp> {
    Timestamp::from_millisecond(milliseconds).ok()
}

/// Returns the first instant of `date` in `zone`. Where a clock change skips midnight, the day starts later.
fn midnight(date: Result<civil::Date, jiff::Error>, zone: &TimeZone) -> Option<Timestamp> {
    zone.to_timestamp(date.ok()?.at(0, 0, 0, 0)).ok()
}

/// Labels `instant` by the largest calendar unit it starts, after d3-scale's `time.js`.
///
/// Midnight on the first of January reads as the year, the first of another
/// month as the month name, and so on down to milliseconds.
pub(super) fn label(instant: Timestamp, zone: &TimeZone) -> String {
    let starts = |unit| Interval { unit, step: 1 }.floor(instant, zone) == instant;
    let format = if !starts(Unit::Second) {
        "%.3f"
    } else if !starts(Unit::Minute) {
        ":%S"
    } else if !starts(Unit::Hour) {
        "%I:%M"
    } else if !starts(Unit::Day) {
        "%I %p"
    } else if !starts(Unit::Month) {
        if starts(Unit::Week) { "%b %d" } else { "%a %d" }
    } else if !starts(Unit::Year) {
        "%B"
    } else {
        "%Y"
    };
    zone.to_datetime(instant).strftime(format).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(name: &str) -> TimeZone {
        TimeZone::get(name).expect("the zone is in the time zone database")
    }

    const HOURLY: Interval = Interval {
        unit: Unit::Hour,
        step: 1,
    };
    const DAILY: Interval = Interval {
        unit: Unit::Day,
        step: 1,
    };

    /// From d3-time v3.1.1 `test/test-time-zones`.
    #[test]
    fn hours_follow_zones_with_offsets_that_are_not_whole_hours() {
        let instant = at(1456279843199).unwrap();
        for (name, floor, ceil) in [
            ("Asia/Kolkata", 1456277400000, 1456281000000),
            ("Asia/Kathmandu", 1456276500000, 1456280100000),
        ] {
            let zone = zone(name);
            assert_eq!(HOURLY.floor(instant, &zone).as_millisecond(), floor);
            assert_eq!(HOURLY.ceil(instant, &zone).as_millisecond(), ceil);
        }
    }

    /// From d3-time v3.1.1 `test/test-time-zones`.
    #[test]
    fn days_follow_daylight_saving_changes_at_midnight() {
        let zone = zone("America/Sao_Paulo");
        let utc_hour = |day: i8, month: i8, hour: i8| {
            TimeZone::UTC
                .to_timestamp(civil::date(2016, month, day).at(hour, 0, 0, 0))
                .unwrap()
        };
        let floor = |instant| DAILY.floor(instant, &zone).as_millisecond();
        let ceil = |instant| DAILY.ceil(instant, &zone).as_millisecond();

        // Daylight saving ends: 20 February has 25 hours.
        assert_eq!(floor(utc_hour(21, 2, 1)), 1455933600000);
        assert_eq!(floor(utc_hour(21, 2, 2)), 1455933600000);
        assert_eq!(floor(utc_hour(21, 2, 3)), 1456023600000);
        assert_eq!(floor(utc_hour(21, 2, 4)), 1456023600000);
        assert_eq!(ceil(utc_hour(21, 2, 1)), 1456023600000);
        assert_eq!(ceil(utc_hour(21, 2, 3)), 1456023600000);
        assert_eq!(ceil(utc_hour(21, 2, 4)), 1456110000000);
        let days = DAILY.range(
            at(1455847200000).unwrap(),
            at(1456110000000).unwrap(),
            &zone,
        );
        assert_eq!(
            days.iter()
                .map(|day| day.as_millisecond())
                .collect::<Vec<_>>(),
            [1455847200000, 1455933600000, 1456023600000, 1456110000000]
        );

        // Daylight saving begins: 16 October starts at one o'clock.
        assert_eq!(floor(utc_hour(16, 10, 1)), 1476500400000);
        assert_eq!(floor(utc_hour(16, 10, 2)), 1476500400000);
        assert_eq!(floor(utc_hour(16, 10, 3)), 1476586800000);
        assert_eq!(floor(utc_hour(16, 10, 4)), 1476586800000);
        assert_eq!(ceil(utc_hour(16, 10, 1)), 1476586800000);
        assert_eq!(ceil(utc_hour(16, 10, 3)), 1476586800000);
        assert_eq!(ceil(utc_hour(16, 10, 4)), 1476669600000);
        let days = DAILY.range(
            at(1476414000000).unwrap(),
            at(1476669600000).unwrap(),
            &zone,
        );
        assert_eq!(
            days.iter()
                .map(|day| day.as_millisecond())
                .collect::<Vec<_>>(),
            [1476414000000, 1476500400000, 1476586800000, 1476669600000]
        );
    }

    #[test]
    fn three_hour_ticks_stay_on_local_hours_across_a_clock_change() {
        let zone = zone("America/Los_Angeles");
        let three_hours = Interval {
            unit: Unit::Hour,
            step: 3,
        };
        let local = |day, hour| {
            zone.to_timestamp(civil::date(2011, 3, day).at(hour, 0, 0, 0))
                .unwrap()
        };
        let hours: Vec<i8> = three_hours
            .range(local(12, 21), local(13, 9), &zone)
            .into_iter()
            .map(|tick| zone.to_datetime(tick).hour())
            .collect();
        assert_eq!(hours, [21, 0, 3, 6, 9]);
    }

    #[test]
    fn days_in_steps_count_from_the_epoch_in_every_zone() {
        let zone = zone("America/Los_Angeles");
        let two_days = Interval {
            unit: Unit::Day,
            step: 2,
        };
        let local = |month, day| {
            zone.to_timestamp(civil::date(2011, month, day).at(0, 0, 0, 0))
                .unwrap()
        };
        let days: Vec<i8> = two_days
            .range(local(1, 28), local(2, 5), &zone)
            .into_iter()
            .map(|tick| zone.to_datetime(tick).day())
            .collect();
        assert_eq!(days, [28, 30, 1, 3, 5]);
    }
}
