use std::fmt;

use jiff::civil::Weekday;

use crate::time;

/// A day of the week, numbered from Sunday (`0`) to Saturday (`6`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DayOfWeek {
    Sun,
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
}

impl DayOfWeek {
    /// All days, Sunday first.
    pub const ALL: [DayOfWeek; 7] = [
        DayOfWeek::Sun,
        DayOfWeek::Mon,
        DayOfWeek::Tue,
        DayOfWeek::Wed,
        DayOfWeek::Thu,
        DayOfWeek::Fri,
        DayOfWeek::Sat,
    ];

    const SYMBOLS: [&'static str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

    /// The day with the given Sunday-based number, if it is in `0..=6`.
    pub fn from_wday(wday: i64) -> Option<DayOfWeek> {
        usize::try_from(wday)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// The day with the given three-letter lower-case name (`"mon"`).
    pub fn from_symbol(symbol: &str) -> Option<DayOfWeek> {
        Self::SYMBOLS
            .iter()
            .position(|candidate| *candidate == symbol)
            .map(|index| Self::ALL[index])
    }

    /// The Sunday-based number of the day.
    pub fn wday(self) -> i64 {
        self as i64
    }

    /// The three-letter lower-case name of the day.
    pub fn symbol(self) -> &'static str {
        Self::SYMBOLS[self as usize]
    }

    /// Whether the week minute falls on this day, both boundaries included.
    pub fn contains(self, week_minute: i64) -> bool {
        (self.start_minute()..=self.end_minute()).contains(&week_minute)
    }

    /// The first minute of the day, counted from the start of the week.
    pub fn start_minute(self) -> i64 {
        self.wday() * time::DAY_MINUTES
    }

    /// The last minute of the day, counted from the start of the week.
    pub fn end_minute(self) -> i64 {
        self.start_minute() + time::DAY_MINUTES
    }

    /// Converts a minute of this day into a minute of the week.
    pub fn week_minute(self, day_minute: i64) -> i64 {
        self.start_minute() + day_minute
    }

    /// Converts a minute of the week into a minute of the day, mapping a day
    /// boundary to the end (`1440`) rather than the start of the day.
    pub fn day_minute(self, week_minute: i64) -> i64 {
        (week_minute - 1).rem_euclid(time::DAY_MINUTES) + 1
    }

    /// Whether this day has the given Sunday-based number.
    pub fn is_wday(self, wday: i64) -> bool {
        self.wday() == wday
    }
}

impl From<Weekday> for DayOfWeek {
    fn from(weekday: Weekday) -> Self {
        Self::ALL[usize::from(weekday.to_sunday_zero_offset().unsigned_abs())]
    }
}

impl From<DayOfWeek> for Weekday {
    fn from(day: DayOfWeek) -> Self {
        Weekday::from_sunday_zero_offset(day as i8).expect("day numbers are within 0..=6")
    }
}

impl fmt::Display for DayOfWeek {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}
