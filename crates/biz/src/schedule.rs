use std::sync::Arc;

use jiff::{Timestamp, tz::TimeZone};

use crate::{
    calculation::{Active, DurationWithin, ForDuration, OnBreak, OnHoliday, Unit},
    configuration::{Builder, Configuration},
    dates::Dates,
    day_of_week::DayOfWeek,
    duration::Duration,
    error::Error,
    holiday::Holiday,
    interval::Interval,
    periods::Periods,
    time_segment::TimeSegment,
    zone::Zone,
};

/// A configured set of business hours, holidays, breaks and shifts in a time
/// zone, and the calculations on them.
///
/// Cloning a schedule is cheap: clones share one compiled configuration.
#[derive(Clone, Debug)]
pub struct Schedule {
    configuration: Arc<Configuration>,
}

impl Schedule {
    /// A builder with every setting at its default.
    pub fn builder() -> Builder {
        Builder::new()
    }

    /// A schedule from a compiled configuration.
    pub fn new(configuration: Configuration) -> Schedule {
        Schedule {
            configuration: Arc::new(configuration),
        }
    }

    /// Builds a schedule by applying settings to a builder.
    ///
    /// ```
    /// use biz::{DayOfWeek, Schedule};
    ///
    /// let schedule = Schedule::configure(|config| {
    ///     config
    ///         .hours(DayOfWeek::Mon, [("09:00", "17:00")])
    ///         .time_zone("America/Los_Angeles")
    /// })?;
    /// # Ok::<(), biz::Error>(())
    /// ```
    pub fn configure<F>(configure: F) -> Result<Schedule, Error>
    where
        F: FnOnce(Builder) -> Builder,
    {
        configure(Builder::new()).build()
    }

    /// The compiled configuration.
    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// The weekly business hours, in chronological order.
    pub fn intervals(&self) -> &[Interval] {
        self.configuration.intervals()
    }

    /// The date-based shifts, in chronological order.
    pub fn shifts(&self) -> &[TimeSegment] {
        self.configuration.shifts()
    }

    /// The breaks, in chronological order.
    pub fn breaks(&self) -> &[TimeSegment] {
        self.configuration.breaks()
    }

    /// The holidays, in chronological order.
    pub fn holidays(&self) -> &[Holiday] {
        self.configuration.holidays()
    }

    /// The time zone the hours are in.
    pub fn time_zone(&self) -> &TimeZone {
        self.configuration.time_zone()
    }

    /// The days of the week with configured hours.
    pub fn weekdays(&self) -> &[DayOfWeek] {
        self.configuration.weekdays()
    }

    /// The business periods of the schedule.
    pub fn periods(&self) -> Periods {
        Periods::new(self.clone())
    }

    /// Business-day calculations over the configured weekdays and holidays.
    pub fn dates(&self) -> &Dates {
        self.configuration.dates()
    }

    /// A calculation moving an amount of business time away from an instant.
    ///
    /// ```
    /// use biz::{Schedule, Unit};
    /// use jiff::Timestamp;
    ///
    /// let schedule = Schedule::default();
    /// let start: Timestamp = "2015-01-01T16:30:00Z".parse()?;
    ///
    /// assert_eq!(
    ///     schedule.time(2, Unit::Hours).after(start),
    ///     "2015-01-02T10:30:00Z".parse::<Timestamp>()?,
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn time(&self, scalar: u64, unit: Unit) -> ForDuration {
        ForDuration::new(self.clone(), scalar, unit)
    }

    /// The amount of business time between two instants.
    pub fn within(&self, origin: Timestamp, terminus: Timestamp) -> Duration {
        DurationWithin::new(self, TimeSegment::new(origin, terminus)).result()
    }

    /// Whether the instant is in business hours.
    pub fn in_hours(&self, time: Timestamp) -> bool {
        Active::new(self, time).result()
    }

    /// Whether the instant is in business hours.
    pub fn business_hours(&self, time: Timestamp) -> bool {
        self.in_hours(time)
    }

    /// Whether the instant falls within a break.
    pub fn on_break(&self, time: Timestamp) -> bool {
        OnBreak::new(self, time).result()
    }

    /// Whether the instant falls on a holiday.
    pub fn on_holiday(&self, time: Timestamp) -> bool {
        OnHoliday::new(self, time).result()
    }

    /// Local-time conversions for the schedule's time zone.
    pub fn in_zone(&self) -> &Zone {
        self.configuration.zone()
    }

    /// The schedule both schedules agree on; see
    /// [`Configuration::intersect`].
    pub fn intersect(&self, other: &Schedule) -> Result<Schedule, Error> {
        self.configuration
            .intersect(&other.configuration)
            .map(Schedule::new)
    }
}

impl Default for Schedule {
    fn default() -> Schedule {
        Schedule::new(Configuration::default())
    }
}
