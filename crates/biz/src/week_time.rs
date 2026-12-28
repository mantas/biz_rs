use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
};

use jiff::{Zoned, civil::DateTime};

use crate::{day_of_week::DayOfWeek, day_time::DayTime, time};

/// Whether a [`WeekTime`] marks the start or the end of an interval.
///
/// The two differ only on a day boundary: minute `1440` is Monday `00:00`
/// for a start and Sunday `24:00` for an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeekTimeKind {
    Start,
    End,
}

/// A minute of the week, from Sunday `00:00` (`0`) to the following Sunday
/// `00:00` (`10_080`).
///
/// Week times compare by their minute alone; the kind does not take part in
/// equality or ordering.
#[derive(Clone, Copy, Debug)]
pub struct WeekTime {
    week_minute: i64,
    kind: WeekTimeKind,
}

impl WeekTime {
    /// A week time marking the start of an interval.
    pub const fn start(week_minute: i64) -> WeekTime {
        WeekTime {
            week_minute,
            kind: WeekTimeKind::Start,
        }
    }

    /// A week time marking the end of an interval.
    pub const fn end(week_minute: i64) -> WeekTime {
        WeekTime {
            week_minute,
            kind: WeekTimeKind::End,
        }
    }

    /// A start week time; the same as [`WeekTime::start`].
    pub const fn build(week_minute: i64) -> WeekTime {
        WeekTime::start(week_minute)
    }

    /// The start week time of a civil date-time, ignoring seconds.
    pub fn from_datetime(datetime: DateTime) -> WeekTime {
        let wday = i64::from(datetime.weekday().to_sunday_zero_offset());

        WeekTime::start(
            wday * time::DAY_MINUTES
                + i64::from(datetime.hour()) * time::HOUR_MINUTES
                + i64::from(datetime.minute()),
        )
    }

    /// The start week time of a zoned time, read in its own time zone.
    pub fn from_zoned(time: &Zoned) -> WeekTime {
        WeekTime::from_datetime(time.datetime())
    }

    /// The minute of the week.
    pub const fn week_minute(self) -> i64 {
        self.week_minute
    }

    /// Whether this marks the start or the end of an interval.
    pub const fn kind(self) -> WeekTimeKind {
        self.kind
    }

    /// The day of the week the time falls on.
    pub fn day_of_week(self) -> DayOfWeek {
        let by_start = || {
            let wday = (self.week_minute / time::DAY_MINUTES).rem_euclid(time::WEEK_DAYS);
            DayOfWeek::from_wday(wday).expect("wday is within 0..=6 after wrapping")
        };

        match self.kind {
            WeekTimeKind::Start => by_start(),
            WeekTimeKind::End => DayOfWeek::ALL
                .into_iter()
                .find(|day| day.contains(self.week_minute))
                .unwrap_or_else(by_start),
        }
    }

    /// The time of day.
    pub fn day_time(self) -> DayTime {
        let day_minute = match self.kind {
            WeekTimeKind::Start => self.week_minute.rem_euclid(time::DAY_MINUTES),
            WeekTimeKind::End => self.day_of_week().day_minute(self.week_minute),
        };

        DayTime::from_minute(day_minute).expect("a day minute is within a day")
    }

    /// The Sunday-based number of the day of the week.
    pub fn wday(self) -> i64 {
        self.day_of_week().wday()
    }

    /// The three-letter name of the day of the week.
    pub fn wday_symbol(self) -> &'static str {
        self.day_of_week().symbol()
    }

    /// The hour of the day.
    pub fn hour(self) -> i64 {
        self.day_time().hour()
    }

    /// The minute of the hour.
    pub fn minute(self) -> i64 {
        self.day_time().minute()
    }

    /// The second of the minute, always zero.
    pub fn second(self) -> i64 {
        self.day_time().second()
    }

    /// Minutes since midnight.
    pub fn day_minute(self) -> i64 {
        self.day_time().day_minute()
    }

    /// Seconds since midnight.
    pub fn day_second(self) -> i64 {
        self.day_time().day_second()
    }

    /// The `HH:MM` representation of the time of day.
    pub fn timestamp(self) -> String {
        self.day_time().timestamp()
    }
}

impl PartialEq for WeekTime {
    fn eq(&self, other: &WeekTime) -> bool {
        self.week_minute == other.week_minute
    }
}

impl Eq for WeekTime {}

impl PartialOrd for WeekTime {
    fn partial_cmp(&self, other: &WeekTime) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for WeekTime {
    fn cmp(&self, other: &WeekTime) -> Ordering {
        self.week_minute.cmp(&other.week_minute)
    }
}

impl Hash for WeekTime {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.week_minute.hash(state);
    }
}
