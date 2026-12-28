//! Date helpers anchored on the calculation epoch.

use jiff::{Span, civil::Date};

use crate::{day_time::DayTime, time};

/// The epoch all week numbering is relative to: Sunday, 2006-01-01.
pub const EPOCH: Date = Date::constant(2006, 1, 1);

/// Returns the epoch date.
pub fn epoch() -> Date {
    EPOCH
}

/// The date `day` days after the epoch.
pub fn from_day(day: i64) -> Date {
    add_days(EPOCH, day)
}

/// The date a time one hour later than `day_time` falls on, used to step
/// over a daylight-saving gap.
pub fn for_dst(date: Date, day_time: DayTime) -> Date {
    add_days(
        date,
        (day_time.day_second() + time::HOUR_SECONDS) / time::DAY_SECONDS,
    )
}

/// Adds days to a date, clamping at the bounds of the calendar.
pub(crate) fn add_days(date: Date, days: i64) -> Date {
    match Span::new().try_days(days) {
        Ok(span) => date.saturating_add(span),
        Err(_) if days < 0 => Date::MIN,
        Err(_) => Date::MAX,
    }
}

/// Whole days from the epoch to `date`, negative before the epoch.
pub(crate) fn days_since_epoch(date: Date) -> i64 {
    date.duration_since(EPOCH)
        .as_secs()
        .div_euclid(time::DAY_SECONDS)
}
