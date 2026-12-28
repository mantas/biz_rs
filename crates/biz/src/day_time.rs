use std::fmt;

use jiff::civil::Time;

use crate::{error::Error, time};

/// A time of day with second precision, from midnight (`0`) up to and
/// including the following midnight (`86_400`, "endnight").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DayTime {
    day_second: i64,
}

impl DayTime {
    /// The start of the day.
    pub const MIDNIGHT: DayTime = DayTime { day_second: 0 };
    /// The end of the day, rendered as `24:00`.
    pub const ENDNIGHT: DayTime = DayTime {
        day_second: time::DAY_SECONDS,
    };

    /// A time of day from the number of seconds since midnight.
    ///
    /// Fails with [`Error::Argument`] unless the value is in `0..=86_400`.
    pub fn new(day_second: i64) -> Result<DayTime, Error> {
        if (0..=time::DAY_SECONDS).contains(&day_second) {
            Ok(DayTime { day_second })
        } else {
            Err(Error::argument("second not within a day"))
        }
    }

    /// The time of day of a civil time, ignoring sub-second precision.
    pub fn from_time(time: Time) -> DayTime {
        DayTime {
            day_second: i64::from(time.hour()) * time::HOUR_SECONDS
                + i64::from(time.minute()) * time::MINUTE_SECONDS
                + i64::from(time.second()),
        }
    }

    /// A time of day from the number of minutes since midnight.
    pub fn from_minute(minute: i64) -> Result<DayTime, Error> {
        DayTime::new(minute.saturating_mul(time::MINUTE_SECONDS))
    }

    /// A time of day from the number of hours since midnight.
    pub fn from_hour(hour: i64) -> Result<DayTime, Error> {
        DayTime::new(hour.saturating_mul(time::HOUR_SECONDS))
    }

    /// Parses a `HH:MM` or `HH:MM:SS` timestamp.
    ///
    /// A malformed timestamp fails with [`Error::Configuration`]; a well
    /// formed one past `24:00:00` fails with [`Error::Argument`].
    pub fn from_timestamp(timestamp: &str) -> Result<DayTime, Error> {
        let (hour, minute, second) = parse_timestamp(timestamp).ok_or_else(|| {
            Error::configuration("invalid timestamp: must be in `HH:MM` or `HH:MM:SS` format")
        })?;

        DayTime::new(hour * time::HOUR_SECONDS + minute * time::MINUTE_SECONDS + second)
    }

    /// The start of the day.
    pub fn midnight() -> DayTime {
        Self::MIDNIGHT
    }

    /// The end of the day.
    pub fn endnight() -> DayTime {
        Self::ENDNIGHT
    }

    /// Seconds since midnight.
    pub fn day_second(self) -> i64 {
        self.day_second
    }

    /// The hour, `24` for endnight.
    pub fn hour(self) -> i64 {
        self.day_second / time::HOUR_SECONDS
    }

    /// The minute within the hour.
    pub fn minute(self) -> i64 {
        self.day_second % time::HOUR_SECONDS / time::MINUTE_SECONDS
    }

    /// The second within the minute.
    pub fn second(self) -> i64 {
        self.day_second % time::MINUTE_SECONDS
    }

    /// Whole minutes since midnight.
    pub fn day_minute(self) -> i64 {
        self.hour() * time::HOUR_MINUTES + self.minute()
    }

    /// The time one hour later, wrapping past endnight into the next day.
    pub fn for_dst(self) -> DayTime {
        DayTime {
            day_second: (self.day_second + time::HOUR_SECONDS) % time::DAY_SECONDS,
        }
    }

    /// The `HH:MM` representation.
    pub fn timestamp(self) -> String {
        format!("{:02}:{:02}", self.hour(), self.minute())
    }
}

impl fmt::Display for DayTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02}:{:02}:{:02}",
            self.hour(),
            self.minute(),
            self.second()
        )
    }
}

/// Matches `\A(\d{2}):(\d{2}):?(\d{2})?\z`, the pattern the Ruby gem accepts.
fn parse_timestamp(timestamp: &str) -> Option<(i64, i64, i64)> {
    let bytes = timestamp.as_bytes();

    let hour = two_digits(bytes.get(0..2)?)?;
    if bytes.get(2) != Some(&b':') {
        return None;
    }
    let minute = two_digits(bytes.get(3..5)?)?;

    let mut rest = &bytes[5..];
    if rest.first() == Some(&b':') {
        rest = &rest[1..];
    }

    let second = match rest {
        [] => 0,
        digits => two_digits(digits)?,
    };

    Some((hour, minute, second))
}

fn two_digits(bytes: &[u8]) -> Option<i64> {
    match bytes {
        [tens, ones] if tens.is_ascii_digit() && ones.is_ascii_digit() => {
            Some(i64::from(tens - b'0') * 10 + i64::from(ones - b'0'))
        }
        _ => None,
    }
}
