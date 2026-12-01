//! The time scale, after d3-scale's `time.js`.

use jiff::{Timestamp, tz::TimeZone};

use super::{
    Continuous, Linear, Positional, Tick,
    time_ticks::{Interval, label},
};

/// Maps instants to positions, with ticks on calendar boundaries.
///
/// Positions are linear in time. The time zone decides where days, months and
/// years begin, and how labels read. Instants are kept to the millisecond.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Time;
///
/// let start: jiff::Timestamp = "2024-01-01T00:00:00Z".parse()?;
/// let end: jiff::Timestamp = "2024-01-03T00:00:00Z".parse()?;
/// let x = Time::utc([start, end], (0.0, 200.0));
///
/// let noon: jiff::Timestamp = "2024-01-02T00:00:00Z".parse()?;
/// assert_eq!(x.at(noon), 100.0);
/// assert_eq!(x.invert(100.0), noon);
///
/// let labels: Vec<String> = x.ticks(2).into_iter().map(|tick| tick.label).collect();
/// assert_eq!(labels, ["2024", "Tue 02", "Wed 03"]);
/// # Ok::<(), jiff::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Time {
    domain: (Timestamp, Timestamp),
    range: (f64, f64),
    clamped: bool,
    zone: TimeZone,
}

impl Time {
    /// Creates a scale from the extent of `instants` to `range`, in the system's time zone.
    ///
    /// The earliest instant maps to `range.0` and the latest to `range.1`.
    /// Without any instant the domain is the first day of 1970 in UTC.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let visits: Vec<jiff::Timestamp> = vec!["2024-03-01T09:30:00Z".parse()?, "2024-03-08T17:00:00Z".parse()?];
    /// let x = Time::new(visits.iter().copied(), (0.0, 640.0));
    /// assert_eq!(x.domain(), (visits[0], visits[1]));
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn new(instants: impl IntoIterator<Item = Timestamp>, range: (f64, f64)) -> Self {
        Self::utc(instants, range).time_zone(TimeZone::system())
    }

    /// Creates a scale from the extent of `instants` to `range`, in UTC.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let x = Time::utc(["2024-01-01T00:00:00Z".parse()?, "2025-01-01T00:00:00Z".parse()?], (0.0, 366.0));
    /// assert_eq!(x.at("2024-01-11T00:00:00Z".parse()?), 10.0);
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn utc(instants: impl IntoIterator<Item = Timestamp>, range: (f64, f64)) -> Self {
        let mut extent: Option<(Timestamp, Timestamp)> = None;
        for instant in instants {
            extent = Some(match extent {
                Some((earliest, latest)) => (earliest.min(instant), latest.max(instant)),
                None => (instant, instant),
            });
        }
        let first_day = (Timestamp::UNIX_EPOCH, Timestamp::constant(86_400, 0));
        Self {
            domain: extent.unwrap_or(first_day),
            range,
            clamped: false,
            zone: TimeZone::UTC,
        }
    }

    /// Sets the time zone that ticks, labels and [`Time::nice`] follow.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    /// use jiff::tz::TimeZone;
    ///
    /// let day = ["2024-07-01T00:00:00Z".parse()?, "2024-07-02T00:00:00Z".parse()?];
    /// let x = Time::utc(day, (0.0, 480.0)).time_zone(TimeZone::get("Asia/Tokyo")?);
    /// assert_eq!(x.label("2024-07-01T15:00:00Z".parse()?), "Tue 02");
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn time_zone(mut self, zone: TimeZone) -> Self {
        self.zone = zone;
        self
    }

    /// Widens the domain to calendar boundaries, for about ten ticks.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let x = Time::utc(["2009-01-01T00:17:00Z".parse()?, "2009-01-01T23:42:00Z".parse()?], (0.0, 1.0));
    /// assert_eq!(x.nice().domain(), ("2009-01-01T00:00:00Z".parse()?, "2009-01-02T00:00:00Z".parse()?));
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn nice(self) -> Self {
        self.nice_for(10)
    }

    /// Widens the domain to calendar boundaries, for about `count` ticks.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let x = Time::utc(["2009-01-01T00:17:00Z".parse()?, "2009-01-01T23:42:00Z".parse()?], (0.0, 1.0));
    /// assert_eq!(x.nice_for(100).domain(), ("2009-01-01T00:15:00Z".parse()?, "2009-01-01T23:45:00Z".parse()?));
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn nice_for(mut self, count: usize) -> Self {
        if let Some(interval) = self.interval_for(count) {
            self.domain = (
                interval.floor(self.domain.0, &self.zone),
                interval.ceil(self.domain.1, &self.zone),
            );
        }
        self
    }

    /// Confines positions to the range and inverted instants to the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let x = Time::utc(["2024-01-01T00:00:00Z".parse()?, "2024-01-02T00:00:00Z".parse()?], (0.0, 100.0)).clamped();
    /// assert_eq!(x.at("2024-06-01T00:00:00Z".parse()?), 100.0);
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn clamped(mut self) -> Self {
        self.clamped = true;
        self
    }

    /// Returns the earliest and latest instants of the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    /// use jiff::Timestamp;
    ///
    /// let (later, earlier) = (Timestamp::from_second(90)?, Timestamp::from_second(30)?);
    /// assert_eq!(Time::utc([later, earlier], (0.0, 1.0)).domain(), (earlier, later));
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn domain(&self) -> (Timestamp, Timestamp) {
        self.domain
    }

    /// Returns the positions of the earliest and latest instants of the domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// assert_eq!(Time::utc([], (0.0, 640.0)).range(), (0.0, 640.0));
    /// ```
    pub fn range(&self) -> (f64, f64) {
        self.range
    }

    /// Returns the position of `instant`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    /// use jiff::Timestamp;
    ///
    /// let x = Time::utc([Timestamp::from_second(0)?, Timestamp::from_second(60)?], (0.0, 300.0));
    /// assert_eq!(x.at(Timestamp::from_second(15)?), 75.0);
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn at(&self, instant: Timestamp) -> f64 {
        self.milliseconds().at(instant.as_millisecond() as f64)
    }

    /// Returns the instant at `position`, to the nearest millisecond.
    ///
    /// A position beyond the instants jiff can hold gives the nearest one it can.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    /// use jiff::Timestamp;
    ///
    /// let x = Time::utc([Timestamp::from_second(0)?, Timestamp::from_second(60)?], (0.0, 300.0));
    /// assert_eq!(x.invert(75.0), Timestamp::from_second(15)?);
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn invert(&self, position: f64) -> Timestamp {
        let milliseconds = self.milliseconds().invert(position).round();
        Timestamp::from_millisecond(milliseconds as i64).unwrap_or(if milliseconds < 0.0 {
            Timestamp::MIN
        } else {
            Timestamp::MAX
        })
    }

    /// Returns about `count` instants on calendar boundaries across the domain, with positions and labels.
    ///
    /// The boundaries range from milliseconds to years. Each label names the
    /// largest unit its instant starts, as [`Time::label`] describes.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let x = Time::utc(["2011-01-18T00:00:00Z".parse()?, "2011-05-02T00:00:00Z".parse()?], (0.0, 1.0));
    /// let labels: Vec<String> = x.ticks(4).into_iter().map(|tick| tick.label).collect();
    /// assert_eq!(labels, ["February", "March", "April", "May"]);
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn ticks(&self, count: usize) -> Vec<Tick<Timestamp>> {
        let Some(interval) = self.interval_for(count) else {
            return Vec::new();
        };
        interval
            .range(self.domain.0, self.domain.1, &self.zone)
            .into_iter()
            .map(|value| Tick {
                value,
                position: self.at(value),
                label: self.label(value),
            })
            .collect()
    }

    /// Returns `instant` as a tick label: the largest calendar unit that starts at it.
    ///
    /// The first instant of a year reads `2024`, of a month `March`, of a
    /// week `Mar 03`, of a day `Tue 05`, of an hour `09 AM`, of a minute
    /// `09:30`, of a second `:15`, and any other `.250`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Time;
    ///
    /// let x = Time::utc([], (0.0, 1.0));
    /// assert_eq!(x.label("2024-03-01T00:00:00Z".parse()?), "March");
    /// assert_eq!(x.label("2024-03-05T09:30:00Z".parse()?), "09:30");
    /// # Ok::<(), jiff::Error>(())
    /// ```
    pub fn label(&self, instant: Timestamp) -> String {
        label(instant, &self.zone)
    }

    fn milliseconds(&self) -> Linear {
        let domain = [self.domain.0, self.domain.1].map(|instant| instant.as_millisecond() as f64);
        let scale = Linear::new(domain, self.range);
        if self.clamped { scale.clamped() } else { scale }
    }

    fn interval_for(&self, count: usize) -> Option<Interval> {
        let (start, stop) = self.milliseconds().domain();
        Interval::for_ticks(start, stop, count as f64)
    }
}

impl Positional for Time {
    type Value = Timestamp;

    fn range(&self) -> (f64, f64) {
        self.range
    }

    fn ticks(&self, count: usize) -> Vec<Tick<Timestamp>> {
        Time::ticks(self, count)
    }
}

impl Continuous for Time {
    fn at(&self, value: &Timestamp) -> f64 {
        Time::at(self, *value)
    }

    fn invert(&self, position: f64) -> Timestamp {
        Time::invert(self, position)
    }
}
