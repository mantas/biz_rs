use std::fmt;

use jiff::Timestamp;

use crate::{
    day_time::DayTime, duration::Duration, schedule::Schedule, time, time_segment::TimeSegment,
};

/// The unit of an amount of business time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Seconds,
    Minutes,
    Hours,
    /// Whole business days; see the crate documentation for the semantics.
    Days,
}

impl Unit {
    /// Every supported unit.
    pub const ALL: [Unit; 4] = [Unit::Seconds, Unit::Minutes, Unit::Hours, Unit::Days];

    /// Parses a unit name in singular or plural form (`"hour"`, `"hours"`).
    pub fn from_name(name: &str) -> Option<Unit> {
        match name {
            "second" | "seconds" => Some(Unit::Seconds),
            "minute" | "minutes" => Some(Unit::Minutes),
            "hour" | "hours" => Some(Unit::Hours),
            "day" | "days" => Some(Unit::Days),
            _ => None,
        }
    }

    /// The plural name of the unit.
    pub fn name(self) -> &'static str {
        match self {
            Unit::Seconds => "seconds",
            Unit::Minutes => "minutes",
            Unit::Hours => "hours",
            Unit::Days => "days",
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Moves an amount of business time away from an instant.
///
/// For seconds, minutes and hours the business periods are walked in the
/// requested direction until the amount is used up.
///
/// A day is more ambiguous: the calculation finds the business day the given
/// number of business days away, then looks from the same time of day on that
/// day for the next (or previous) moment of business time.
#[derive(Clone, Debug)]
pub struct ForDuration {
    schedule: Schedule,
    scalar: u64,
    unit: Unit,
}

impl ForDuration {
    /// A calculation of `scalar` units of business time on the schedule.
    pub fn new(schedule: Schedule, scalar: u64, unit: Unit) -> ForDuration {
        ForDuration {
            schedule,
            scalar,
            unit,
        }
    }

    /// A calculation of business seconds.
    pub fn seconds(schedule: Schedule, scalar: u64) -> ForDuration {
        ForDuration::new(schedule, scalar, Unit::Seconds)
    }

    /// A calculation of business minutes.
    pub fn minutes(schedule: Schedule, scalar: u64) -> ForDuration {
        ForDuration::new(schedule, scalar, Unit::Minutes)
    }

    /// A calculation of business hours.
    pub fn hours(schedule: Schedule, scalar: u64) -> ForDuration {
        ForDuration::new(schedule, scalar, Unit::Hours)
    }

    /// A calculation of business days.
    pub fn days(schedule: Schedule, scalar: u64) -> ForDuration {
        ForDuration::new(schedule, scalar, Unit::Days)
    }

    /// Every supported unit.
    pub fn units() -> [Unit; 4] {
        Unit::ALL
    }

    /// The schedule calculated on.
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// The amount of units.
    pub fn scalar(&self) -> u64 {
        self.scalar
    }

    /// The unit of the amount.
    pub fn unit(&self) -> Unit {
        self.unit
    }

    /// The instant the amount of business time before `time`. With a zero
    /// amount this is the latest moment of business time on or before
    /// `time`.
    ///
    /// Returns [`BIG_BANG`](time::BIG_BANG) when the schedule runs out of
    /// business time before the amount is used up.
    pub fn before(&self, time: Timestamp) -> Timestamp {
        match self.unit {
            Unit::Days => self.day_before(time),
            _ => self.time_before(time),
        }
    }

    /// The instant the amount of business time after `time`. With a zero
    /// amount this is the earliest moment of business time on or after
    /// `time`.
    ///
    /// Returns [`HEAT_DEATH`](time::HEAT_DEATH) when the schedule runs out
    /// of business time before the amount is used up.
    pub fn after(&self, time: Timestamp) -> Timestamp {
        match self.unit {
            Unit::Days => self.day_after(time),
            _ => self.time_after(time),
        }
    }

    fn duration(&self) -> Duration {
        let scalar = i64::try_from(self.scalar).unwrap_or(i64::MAX);

        match self.unit {
            Unit::Seconds => Duration::seconds(scalar),
            Unit::Minutes => Duration::minutes(scalar),
            Unit::Hours => Duration::hours(scalar),
            Unit::Days => Duration::ZERO,
        }
    }

    fn time_before(&self, time: Timestamp) -> Timestamp {
        let duration = self.duration();
        let periods = self
            .schedule
            .periods()
            .before(time)
            .timeline()
            .for_duration(duration);

        match consume(periods, duration) {
            Some(last) => last.start_time(),
            None => time::BIG_BANG,
        }
    }

    fn time_after(&self, time: Timestamp) -> Timestamp {
        let duration = self.duration();
        let periods = self
            .schedule
            .periods()
            .after(time)
            .timeline()
            .for_duration(duration);

        match consume(periods, duration) {
            Some(last) => last.end_time(),
            None => time::HEAT_DEATH,
        }
    }

    fn day_before(&self, time: Timestamp) -> Timestamp {
        let zone = self.schedule.in_zone();
        let local = zone.local(time);

        let Some(date) = self.schedule.dates().days(self.scalar).before(local.date()) else {
            return time::BIG_BANG;
        };

        let advanced = zone.on_date(date, DayTime::from_time(local.time()));

        self.schedule
            .periods()
            .before(advanced)
            .next()
            .map_or(time::BIG_BANG, |period| period.end_time())
    }

    fn day_after(&self, time: Timestamp) -> Timestamp {
        let zone = self.schedule.in_zone();
        let local = zone.local(time);

        let Some(date) = self.schedule.dates().days(self.scalar).after(local.date()) else {
            return time::HEAT_DEATH;
        };

        let advanced = zone.on_date(date, DayTime::from_time(local.time()));

        self.schedule
            .periods()
            .after(advanced)
            .next()
            .map_or(time::HEAT_DEATH, |period| period.start_time())
    }
}

/// The last period of the walk, provided the whole duration was covered.
fn consume<I>(periods: I, duration: Duration) -> Option<TimeSegment>
where
    I: Iterator<Item = TimeSegment>,
{
    let mut covered = Duration::ZERO;
    let mut last = None;

    for period in periods {
        covered += period.duration();
        last = Some(period);
    }

    last.filter(|_| covered >= duration)
}
