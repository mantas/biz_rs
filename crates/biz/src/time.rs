//! Time constants and the bounds of the calculable timeline.

use jiff::{SignedDuration, Timestamp, civil::Date, tz::TimeZone};

/// Seconds in a minute.
pub const MINUTE_SECONDS: i64 = 60;
/// Minutes in an hour.
pub const HOUR_MINUTES: i64 = 60;
/// Hours in a day.
pub const DAY_HOURS: i64 = 24;
/// Days in a week.
pub const WEEK_DAYS: i64 = 7;

/// Seconds in an hour.
pub const HOUR_SECONDS: i64 = HOUR_MINUTES * MINUTE_SECONDS;
/// Seconds in a day.
pub const DAY_SECONDS: i64 = DAY_HOURS * HOUR_SECONDS;

/// Minutes in a day.
pub const DAY_MINUTES: i64 = DAY_HOURS * HOUR_MINUTES;
/// Minutes in a week.
pub const WEEK_MINUTES: i64 = WEEK_DAYS * DAY_MINUTES;

/// The beginning of time: the earliest instant `jiff` can represent.
///
/// The Ruby gem uses the year -100,000,000; `jiff` timestamps are bounded to
/// roughly the years -9999 through 9999, so this port uses those bounds.
pub const BIG_BANG: Timestamp = Timestamp::MIN;
/// The end of time: the latest instant `jiff` can represent.
pub const HEAT_DEATH: Timestamp = Timestamp::MAX;

/// Adds whole seconds to an instant, clamping at the bounds of time.
pub(crate) fn add_seconds(time: Timestamp, seconds: i64) -> Timestamp {
    time.checked_add(SignedDuration::from_secs(seconds))
        .unwrap_or(if seconds < 0 { BIG_BANG } else { HEAT_DEATH })
}

/// Whole seconds from `start` to `end`, truncated towards zero.
pub(crate) fn seconds_between(start: Timestamp, end: Timestamp) -> i64 {
    end.duration_since(start).as_secs()
}

/// The calendar date of an instant in UTC.
pub(crate) fn utc_date(time: Timestamp) -> Date {
    time.to_zoned(TimeZone::UTC).date()
}

/// The calendar date of an instant in a time zone.
pub(crate) fn local_date(time: Timestamp, time_zone: &TimeZone) -> Date {
    time_zone.to_offset(time).to_datetime(time).date()
}
