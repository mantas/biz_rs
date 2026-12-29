//! Time calculations using business hours.
//!
//! A port of Zendesk's [`biz`](https://github.com/zendesk/biz) Ruby gem,
//! built on [`jiff`] for dates, instants and time zones.
//!
//! # Configuration
//!
//! ```
//! use biz::{DayOfWeek::*, Schedule};
//! use jiff::civil::date;
//!
//! let schedule = Schedule::builder()
//!     .hours(Mon, [("09:00", "17:00")])
//!     .hours(Tue, [("00:00", "24:00")])
//!     .hours(Wed, [("09:00", "17:00")])
//!     .hours(Thu, [("09:00", "12:00"), ("13:00", "17:00")])
//!     .hours(Sat, [("10:00", "14:00")])
//!     .shifts(date(2006, 1, 1), [("09:00", "12:00")])
//!     .shifts(date(2006, 1, 7), [("08:00", "10:00"), ("12:00", "14:00")])
//!     .breaks(date(2006, 1, 2), [("10:00", "11:30")])
//!     .breaks(date(2006, 1, 3), [("14:15", "14:30"), ("15:40", "15:50")])
//!     .holidays([date(2016, 1, 1), date(2016, 12, 25)])
//!     .time_zone("America/Los_Angeles")
//!     .build()?;
//! # Ok::<(), biz::Error>(())
//! ```
//!
//! Shifts replace the weekly hours on their date, in the schedule's time
//! zone. Periods on holidays are disregarded, and any part of a period
//! overlapping a break is inactive.
//! Times use the 24-hour clock and time zones are IANA identifiers.
//!
//! # Usage
//!
//! ```
//! use biz::{Duration, Schedule, Unit};
//! use jiff::{Timestamp, civil::date};
//!
//! let schedule = Schedule::default(); // Monday to Friday, 09:00 to 17:00, UTC
//! let time = |s: &str| s.parse::<Timestamp>().unwrap();
//!
//! // Business time before or after an instant.
//! assert_eq!(schedule.time(30, Unit::Minutes).before(time("2015-01-01T11:45:00Z")), time("2015-01-01T11:15:00Z"));
//! assert_eq!(schedule.time(2, Unit::Hours).after(time("2015-12-25T09:30:00Z")), time("2015-12-25T11:30:00Z"));
//! assert_eq!(schedule.time(1, Unit::Days).after(time("2015-01-08T10:00:00Z")), time("2015-01-09T10:00:00Z"));
//!
//! // The previous and the next moment of business time.
//! assert_eq!(schedule.time(0, Unit::Hours).before(time("2016-01-08T06:00:00Z")), time("2016-01-07T17:00:00Z"));
//! assert_eq!(schedule.time(0, Unit::Hours).after(time("2016-01-08T20:00:00Z")), time("2016-01-11T09:00:00Z"));
//!
//! // Business time between two instants.
//! assert_eq!(schedule.within(time("2015-03-07T00:00:00Z"), time("2015-03-14T00:00:00Z")), Duration::hours(40));
//!
//! // The business periods on a date, and predicates on an instant.
//! let first = schedule.periods().on(date(2015, 1, 5)).next().unwrap();
//! assert_eq!(first.start_time(), time("2015-01-05T09:00:00Z"));
//! assert!(schedule.in_hours(time("2015-01-05T09:00:00Z")));
//! assert!(!schedule.on_holiday(time("2015-01-05T09:00:00Z")));
//! ```
//!
//! All instants are [`jiff::Timestamp`]s, which are in UTC; convert a
//! [`jiff::Zoned`] with its `timestamp()` method.
//!
//! # Day calculation semantics
//!
//! Unlike seconds, minutes or hours, a "day" is ambiguous across the many
//! possible schedules, so the day calculation keeps to one simple rule:
//!
//! > Find the next day that contains business hours. Starting from the same
//! > time on that day as the specified time, look forward (or back) to find
//! > the next moment in time that is in business hours.
//!
//! # Global schedule
//!
//! Like the gem, the crate keeps one process-wide schedule for the
//! [`configure`], [`time()`], [`within`], [`in_hours`] and related free
//! functions, and for the [`ext`] traits. Prefer passing a [`Schedule`]
//! around; it is cheap to clone.
//!
//! # Differences from the Ruby gem
//!
//! - A shift replaces the weekly hours of its date in the schedule's time
//!   zone, where the gem (1.8.2 and 2.0.0) compares the two dates in UTC
//!   and so, far enough from UTC, keeps the hours of the shift's own date
//!   or drops those of a neighbouring one. To that end every
//!   [`TimeSegment`] a schedule produces carries the schedule's time zone,
//!   and [`TimeSegment::date`] is the date it starts on in that zone.
//! - Instants are bounded by `jiff`'s range (roughly years -9999 to 9999),
//!   so [`time::BIG_BANG`] and [`time::HEAT_DEATH`] are its minimum and
//!   maximum timestamps. A calculation that runs out of business time
//!   before that bound returns the bound instead of failing.
//! - A local time that occurs twice always resolves to its earlier
//!   occurrence. The gem prefers the occurrence its zone data flags as
//!   daylight saving time, which is the same instant except in zones whose
//!   data uses a negative saving (Europe/Dublin, Africa/Casablanca in the
//!   main form of the tz database, as shipped by `tzinfo-data` and most
//!   Linux distributions), where the gem takes the later one; data compiled
//!   in the rearguard form, as on macOS, flags the other period and the gem
//!   takes the earlier one there too.
//! - The global schedule is shared by all threads rather than thread-local.
//! - Day-of-week keys, units and time zones are typed, so the argument
//!   errors the gem raises for them cannot occur.

pub mod calculation;
mod configuration;
pub mod date;
mod dates;
mod day_of_week;
mod day_time;
mod duration;
mod error;
pub mod ext;
mod holiday;
mod interval;
mod periods;
mod schedule;
pub mod time;
mod time_segment;
pub mod timeline;
pub mod validation;
mod week;
mod week_time;
mod zone;

use std::sync::{PoisonError, RwLock};

pub use jiff;

pub use calculation::{ForDuration, Unit};
pub use configuration::{Builder, Configuration, DateHours, Hours};
pub use dates::{Dates, DaysFrom};
pub use day_of_week::DayOfWeek;
pub use day_time::DayTime;
pub use duration::Duration;
pub use error::Error;
pub use holiday::Holiday;
pub use interval::Interval;
pub use periods::{PeriodIter, Periods};
pub use schedule::Schedule;
pub use time_segment::TimeSegment;
pub use timeline::{Direction, Timeline};
pub use week::Week;
pub use week_time::{WeekTime, WeekTimeKind};
pub use zone::Zone;

use jiff::{Timestamp, tz::TimeZone};

static SCHEDULE: RwLock<Option<Schedule>> = RwLock::new(None);

/// Builds a schedule and installs it as the global schedule.
pub fn configure<F>(configure: F) -> Result<Schedule, Error>
where
    F: FnOnce(Builder) -> Builder,
{
    let schedule = Schedule::configure(configure)?;
    set_schedule(schedule.clone());
    Ok(schedule)
}

/// Installs a schedule as the global schedule.
pub fn set_schedule(schedule: Schedule) {
    *SCHEDULE.write().unwrap_or_else(PoisonError::into_inner) = Some(schedule);
}

/// Removes the global schedule.
pub fn clear_schedule() {
    *SCHEDULE.write().unwrap_or_else(PoisonError::into_inner) = None;
}

/// The global schedule, or a configuration error when none is installed.
pub fn schedule() -> Result<Schedule, Error> {
    SCHEDULE
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .ok_or_else(|| Error::configuration("biz not configured"))
}

/// The weekly business hours of the global schedule.
pub fn intervals() -> Result<Vec<Interval>, Error> {
    Ok(schedule()?.intervals().to_vec())
}

/// The shifts of the global schedule.
pub fn shifts() -> Result<Vec<TimeSegment>, Error> {
    Ok(schedule()?.shifts().to_vec())
}

/// The breaks of the global schedule.
pub fn breaks() -> Result<Vec<TimeSegment>, Error> {
    Ok(schedule()?.breaks().to_vec())
}

/// The holidays of the global schedule.
pub fn holidays() -> Result<Vec<Holiday>, Error> {
    Ok(schedule()?.holidays().to_vec())
}

/// The time zone of the global schedule.
pub fn time_zone() -> Result<TimeZone, Error> {
    Ok(schedule()?.time_zone().clone())
}

/// The business periods of the global schedule.
pub fn periods() -> Result<Periods, Error> {
    Ok(schedule()?.periods())
}

/// The business days of the global schedule.
pub fn dates() -> Result<Dates, Error> {
    Ok(schedule()?.dates().clone())
}

/// A business-time calculation on the global schedule; see
/// [`Schedule::time`].
pub fn time(scalar: u64, unit: Unit) -> Result<ForDuration, Error> {
    Ok(schedule()?.time(scalar, unit))
}

/// The business time between two instants on the global schedule.
pub fn within(origin: Timestamp, terminus: Timestamp) -> Result<Duration, Error> {
    Ok(schedule()?.within(origin, terminus))
}

/// Whether the instant is in business hours on the global schedule.
pub fn in_hours(time: Timestamp) -> Result<bool, Error> {
    Ok(schedule()?.in_hours(time))
}

/// Whether the instant is in business hours on the global schedule.
pub fn business_hours(time: Timestamp) -> Result<bool, Error> {
    in_hours(time)
}

/// Whether the instant falls within a break of the global schedule.
pub fn on_break(time: Timestamp) -> Result<bool, Error> {
    Ok(schedule()?.on_break(time))
}

/// Whether the instant falls on a holiday of the global schedule.
pub fn on_holiday(time: Timestamp) -> Result<bool, Error> {
    Ok(schedule()?.on_holiday(time))
}
