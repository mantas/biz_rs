use std::{
    fmt,
    iter::Sum,
    ops::{Add, AddAssign, Sub, SubAssign},
};

use jiff::SignedDuration;

use crate::time;

/// An amount of business time, in whole seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration {
    seconds: i64,
}

impl Duration {
    /// No time at all.
    pub const ZERO: Duration = Duration { seconds: 0 };

    /// A duration of the given number of seconds.
    pub const fn new(seconds: i64) -> Duration {
        Duration { seconds }
    }

    /// A duration of the given number of seconds.
    pub const fn seconds(seconds: i64) -> Duration {
        Duration::new(seconds)
    }

    /// A duration of the given number of minutes.
    pub const fn minutes(minutes: i64) -> Duration {
        Duration::new(minutes.saturating_mul(time::MINUTE_SECONDS))
    }

    /// A duration of the given number of hours.
    pub const fn hours(hours: i64) -> Duration {
        Duration::new(hours.saturating_mul(time::HOUR_SECONDS))
    }

    /// The duration in seconds.
    pub const fn in_seconds(self) -> i64 {
        self.seconds
    }

    /// The duration in whole minutes, rounded towards negative infinity.
    pub const fn in_minutes(self) -> i64 {
        self.seconds.div_euclid(time::MINUTE_SECONDS)
    }

    /// The duration in whole hours, rounded towards negative infinity.
    pub const fn in_hours(self) -> i64 {
        self.seconds.div_euclid(time::HOUR_SECONDS)
    }

    /// Whether the duration is longer than zero.
    pub const fn is_positive(self) -> bool {
        self.seconds > 0
    }

    /// The duration with its sign removed.
    pub const fn abs(self) -> Duration {
        Duration::new(self.seconds.saturating_abs())
    }

    /// The equivalent `jiff` duration.
    pub const fn to_signed_duration(self) -> SignedDuration {
        SignedDuration::from_secs(self.seconds)
    }
}

impl Add for Duration {
    type Output = Duration;

    fn add(self, other: Duration) -> Duration {
        Duration::new(self.seconds.saturating_add(other.seconds))
    }
}

impl AddAssign for Duration {
    fn add_assign(&mut self, other: Duration) {
        *self = *self + other;
    }
}

impl Sub for Duration {
    type Output = Duration;

    fn sub(self, other: Duration) -> Duration {
        Duration::new(self.seconds.saturating_sub(other.seconds))
    }
}

impl SubAssign for Duration {
    fn sub_assign(&mut self, other: Duration) {
        *self = *self - other;
    }
}

impl Sum for Duration {
    fn sum<I: Iterator<Item = Duration>>(iter: I) -> Duration {
        iter.fold(Duration::ZERO, Add::add)
    }
}

impl From<Duration> for SignedDuration {
    fn from(duration: Duration) -> Self {
        duration.to_signed_duration()
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s", self.seconds)
    }
}
