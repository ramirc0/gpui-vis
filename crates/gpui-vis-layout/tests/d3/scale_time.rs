//! Ported from d3-scale v4.0.3 `test/time-test.js` and `test/utcTime-test.js`,
//! and d3-time v3.1.1 `test/ticks-test.js` and `test/utcTicks-test.js`.
//!
//! Each test runs in UTC and in America/Los_Angeles, the zone d3 tests local time in.
//!
//! Skipped: descending and piecewise domains, non-numeric ranges, `copy`,
//! explicit intervals for `ticks` and `nice`, and `%c`-style format
//! specifiers. Two-day ticks count from the Unix epoch in every zone, so the
//! local expectation is the UTC one. d3 expects the 3rd, 5th, 7th and 9th there.

use gpui_vis_layout::{
    jiff::{Timestamp, civil::DateTime, tz::TimeZone},
    scale::Time,
};

const UNIT: (f64, f64) = (0.0, 1.0);

fn zones() -> [TimeZone; 2] {
    [
        TimeZone::UTC,
        TimeZone::get("America/Los_Angeles").expect("the zone is in the time zone database"),
    ]
}

/// Returns the instant of a civil time such as `2011-01-01T12:00:04.200` in `zone`.
fn at(zone: &TimeZone, civil: &str) -> Timestamp {
    let civil: DateTime = civil.parse().expect("a civil datetime");
    zone.to_timestamp(civil).expect("an instant in range")
}

fn scale(zone: &TimeZone, start: &str, stop: &str) -> Time {
    Time::utc([at(zone, start), at(zone, stop)], UNIT).time_zone(zone.clone())
}

#[track_caller]
fn check_ticks(start: &str, stop: &str, count: usize, expected: &[&str]) {
    for zone in zones() {
        let ticks: Vec<Timestamp> = scale(&zone, start, stop)
            .ticks(count)
            .into_iter()
            .map(|tick| tick.value)
            .collect();
        let expected: Vec<Timestamp> = expected.iter().map(|civil| at(&zone, civil)).collect();
        assert_eq!(ticks, expected, "in {zone:?}");
    }
}

#[track_caller]
fn check_nice(domain: [&str; 2], count: usize, expected: [&str; 2]) {
    for zone in zones() {
        let niced = scale(&zone, domain[0], domain[1]).nice_for(count);
        assert_eq!(
            niced.domain(),
            (at(&zone, expected[0]), at(&zone, expected[1])),
            "in {zone:?}"
        );
    }
}

#[track_caller]
fn check_labels(cases: &[(&str, &str)]) {
    for zone in zones() {
        let x = Time::utc([], UNIT).time_zone(zone.clone());
        for (civil, expected) in cases {
            assert_eq!(x.label(at(&zone, civil)), *expected, "{civil} in {zone:?}");
        }
    }
}

#[test]
fn invert_rounds_to_the_nearest_millisecond() {
    let domain = ["2022-08-31T22:00:00Z", "2022-09-30T21:59:59.999Z"]
        .map(|instant| instant.parse().unwrap());
    let x = Time::utc(domain, (0.0, 946.0));
    let date: Timestamp = "2022-09-04T22:00:00Z".parse().unwrap();
    assert_eq!(x.invert(x.at(date)), date);
}

#[test]
fn nice_is_an_alias_for_nice_for_ten() {
    for zone in zones() {
        let x = scale(&zone, "2009-01-01T00:17", "2009-01-01T23:42");
        assert_eq!(x.clone().nice(), x.nice_for(10));
    }
    check_nice(
        ["2009-01-01T00:17", "2009-01-01T23:42"],
        10,
        ["2009-01-01T00:00", "2009-01-02T00:00"],
    );
}

#[test]
fn nice_can_nice_sub_second_domains() {
    check_nice(
        ["2013-01-01T12:00:00.000", "2013-01-01T12:00:00.128"],
        10,
        ["2013-01-01T12:00:00.000", "2013-01-01T12:00:00.130"],
    );
}

#[test]
fn nice_can_nice_multi_year_domains() {
    check_nice(
        ["2001-01-01T00:00", "2138-01-01T00:00"],
        10,
        ["2000-01-01T00:00", "2140-01-01T00:00"],
    );
}

#[test]
fn nice_can_nice_empty_domains() {
    check_nice(
        ["2009-01-01T00:12", "2009-01-01T00:12"],
        10,
        ["2009-01-01T00:12", "2009-01-01T00:12"],
    );
}

#[test]
fn nice_for_nices_using_the_specified_tick_count() {
    check_nice(
        ["2009-01-01T00:17", "2009-01-01T23:42"],
        100,
        ["2009-01-01T00:15", "2009-01-01T23:45"],
    );
}

#[test]
fn clamped_invert_never_returns_a_value_outside_the_domain() {
    for zone in zones() {
        let x = scale(&zone, "2009-01-01T00:00", "2010-01-01T00:00").clamped();
        let (start, stop) = x.domain();
        assert_eq!(x.invert(0.0), start);
        assert_eq!(x.invert(0.2), Time::utc([start, stop], UNIT).invert(0.2));
        assert_eq!(x.invert(1.0), stop);
        assert_eq!(x.invert(-0.2), start);
        assert_eq!(x.invert(1.2), stop);
        assert_eq!(x.at(at(&zone, "2011-01-01T00:00")), 1.0);
    }
}

#[test]
fn ticks_can_generate_sub_second_ticks() {
    check_ticks(
        "2011-01-01T12:00:00",
        "2011-01-01T12:00:01",
        4,
        &[
            "2011-01-01T12:00:00.000",
            "2011-01-01T12:00:00.200",
            "2011-01-01T12:00:00.400",
            "2011-01-01T12:00:00.600",
            "2011-01-01T12:00:00.800",
            "2011-01-01T12:00:01.000",
        ],
    );
}

#[test]
fn ticks_can_generate_1_second_ticks() {
    check_ticks(
        "2011-01-01T12:00:00",
        "2011-01-01T12:00:04",
        4,
        &[
            "2011-01-01T12:00:00",
            "2011-01-01T12:00:01",
            "2011-01-01T12:00:02",
            "2011-01-01T12:00:03",
            "2011-01-01T12:00:04",
        ],
    );
}

#[test]
fn ticks_can_generate_5_second_ticks() {
    check_ticks(
        "2011-01-01T12:00:00",
        "2011-01-01T12:00:20",
        4,
        &[
            "2011-01-01T12:00:00",
            "2011-01-01T12:00:05",
            "2011-01-01T12:00:10",
            "2011-01-01T12:00:15",
            "2011-01-01T12:00:20",
        ],
    );
}

#[test]
fn ticks_can_generate_15_second_ticks() {
    check_ticks(
        "2011-01-01T12:00:00",
        "2011-01-01T12:00:50",
        4,
        &[
            "2011-01-01T12:00:00",
            "2011-01-01T12:00:15",
            "2011-01-01T12:00:30",
            "2011-01-01T12:00:45",
        ],
    );
}

#[test]
fn ticks_can_generate_30_second_ticks() {
    check_ticks(
        "2011-01-01T12:00:00",
        "2011-01-01T12:01:50",
        4,
        &[
            "2011-01-01T12:00:00",
            "2011-01-01T12:00:30",
            "2011-01-01T12:01:00",
            "2011-01-01T12:01:30",
        ],
    );
}

#[test]
fn ticks_can_generate_1_minute_ticks() {
    check_ticks(
        "2011-01-01T12:00:27",
        "2011-01-01T12:04:12",
        4,
        &[
            "2011-01-01T12:01",
            "2011-01-01T12:02",
            "2011-01-01T12:03",
            "2011-01-01T12:04",
        ],
    );
}

#[test]
fn ticks_can_generate_5_minute_ticks() {
    check_ticks(
        "2011-01-01T12:03:27",
        "2011-01-01T12:21:12",
        4,
        &[
            "2011-01-01T12:05",
            "2011-01-01T12:10",
            "2011-01-01T12:15",
            "2011-01-01T12:20",
        ],
    );
}

#[test]
fn ticks_can_generate_15_minute_ticks() {
    check_ticks(
        "2011-01-01T12:08:27",
        "2011-01-01T13:04:12",
        4,
        &[
            "2011-01-01T12:15",
            "2011-01-01T12:30",
            "2011-01-01T12:45",
            "2011-01-01T13:00",
        ],
    );
}

#[test]
fn ticks_can_generate_30_minute_ticks() {
    check_ticks(
        "2011-01-01T12:28:27",
        "2011-01-01T14:04:12",
        4,
        &[
            "2011-01-01T12:30",
            "2011-01-01T13:00",
            "2011-01-01T13:30",
            "2011-01-01T14:00",
        ],
    );
}

#[test]
fn ticks_can_generate_1_hour_ticks() {
    check_ticks(
        "2011-01-01T12:28:27",
        "2011-01-01T16:34:12",
        4,
        &[
            "2011-01-01T13:00",
            "2011-01-01T14:00",
            "2011-01-01T15:00",
            "2011-01-01T16:00",
        ],
    );
}

#[test]
fn ticks_can_generate_3_hour_ticks() {
    check_ticks(
        "2011-01-01T14:28:27",
        "2011-01-02T01:34:12",
        4,
        &[
            "2011-01-01T15:00",
            "2011-01-01T18:00",
            "2011-01-01T21:00",
            "2011-01-02T00:00",
        ],
    );
}

#[test]
fn ticks_can_generate_6_hour_ticks() {
    check_ticks(
        "2011-01-01T16:28:27",
        "2011-01-02T14:34:12",
        4,
        &[
            "2011-01-01T18:00",
            "2011-01-02T00:00",
            "2011-01-02T06:00",
            "2011-01-02T12:00",
        ],
    );
}

#[test]
fn ticks_can_generate_12_hour_ticks() {
    check_ticks(
        "2011-01-01T16:28:27",
        "2011-01-03T21:34:12",
        4,
        &[
            "2011-01-02T00:00",
            "2011-01-02T12:00",
            "2011-01-03T00:00",
            "2011-01-03T12:00",
        ],
    );
}

#[test]
fn ticks_can_generate_1_day_ticks() {
    check_ticks(
        "2011-01-01T16:28:27",
        "2011-01-05T21:34:12",
        4,
        &[
            "2011-01-02T00:00",
            "2011-01-03T00:00",
            "2011-01-04T00:00",
            "2011-01-05T00:00",
        ],
    );
}

#[test]
fn ticks_can_generate_2_day_ticks() {
    check_ticks(
        "2011-01-02T16:28:27",
        "2011-01-09T21:34:12",
        4,
        &["2011-01-04T00:00", "2011-01-06T00:00", "2011-01-08T00:00"],
    );
}

#[test]
fn ticks_can_generate_1_week_ticks() {
    check_ticks(
        "2011-01-01T16:28:27",
        "2011-01-23T21:34:12",
        4,
        &[
            "2011-01-02T00:00",
            "2011-01-09T00:00",
            "2011-01-16T00:00",
            "2011-01-23T00:00",
        ],
    );
}

#[test]
fn ticks_can_generate_1_month_ticks() {
    check_ticks(
        "2011-01-18T00:00",
        "2011-05-02T00:00",
        4,
        &[
            "2011-02-01T00:00",
            "2011-03-01T00:00",
            "2011-04-01T00:00",
            "2011-05-01T00:00",
        ],
    );
}

#[test]
fn ticks_can_generate_3_month_ticks() {
    check_ticks(
        "2010-12-18T00:00",
        "2011-11-02T00:00",
        4,
        &[
            "2011-01-01T00:00",
            "2011-04-01T00:00",
            "2011-07-01T00:00",
            "2011-10-01T00:00",
        ],
    );
}

#[test]
fn ticks_can_generate_1_year_ticks() {
    check_ticks(
        "2010-12-18T00:00",
        "2014-03-02T00:00",
        4,
        &[
            "2011-01-01T00:00",
            "2012-01-01T00:00",
            "2013-01-01T00:00",
            "2014-01-01T00:00",
        ],
    );
}

#[test]
fn ticks_can_generate_multi_year_ticks() {
    check_ticks(
        "0000-12-18T00:00",
        "2014-03-02T00:00",
        6,
        &[
            "0500-01-01T00:00",
            "1000-01-01T00:00",
            "1500-01-01T00:00",
            "2000-01-01T00:00",
        ],
    );
}

#[test]
fn ticks_returns_one_tick_for_an_empty_domain() {
    check_ticks(
        "2014-03-02T00:00",
        "2014-03-02T00:00",
        6,
        &["2014-03-02T00:00"],
    );
}

#[test]
fn label_formats_year_on_new_years() {
    check_labels(&[
        ("2011-01-01T00:00", "2011"),
        ("2012-01-01T00:00", "2012"),
        ("2013-01-01T00:00", "2013"),
    ]);
}

#[test]
fn label_formats_month_on_the_1st_of_each_month() {
    check_labels(&[
        ("2011-02-01T00:00", "February"),
        ("2011-03-01T00:00", "March"),
        ("2011-04-01T00:00", "April"),
    ]);
}

#[test]
fn label_formats_week_on_sunday_midnight() {
    check_labels(&[
        ("2011-02-06T00:00", "Feb 06"),
        ("2011-02-13T00:00", "Feb 13"),
        ("2011-02-20T00:00", "Feb 20"),
    ]);
}

#[test]
fn label_formats_date_on_midnight() {
    check_labels(&[
        ("2011-02-02T00:00", "Wed 02"),
        ("2011-02-03T00:00", "Thu 03"),
        ("2011-02-04T00:00", "Fri 04"),
    ]);
}

#[test]
fn label_formats_hour_on_minute_zero() {
    check_labels(&[
        ("2011-02-02T11:00", "11 AM"),
        ("2011-02-02T12:00", "12 PM"),
        ("2011-02-02T13:00", "01 PM"),
    ]);
}

#[test]
fn label_formats_minute_on_second_zero() {
    check_labels(&[
        ("2011-02-02T11:59", "11:59"),
        ("2011-02-02T12:01", "12:01"),
        ("2011-02-02T12:02", "12:02"),
    ]);
}

#[test]
fn label_otherwise_formats_second() {
    check_labels(&[
        ("2011-02-02T12:01:09", ":09"),
        ("2011-02-02T12:01:10", ":10"),
        ("2011-02-02T12:01:11", ":11"),
    ]);
}

#[test]
fn label_formats_milliseconds_within_a_second() {
    check_labels(&[("2011-02-02T12:01:09.250", ".250")]);
}
