use std::{cmp::Ordering, collections::BTreeMap, ops::BitAnd};

use jiff::{Timestamp, tz::TimeZone};

use crate::{
    configuration::Hours,
    time_segment::TimeSegment,
    week::Week,
    week_time::WeekTime,
    zone::{self, Zone},
};

/// A recurring weekly span of business hours in a time zone.
#[derive(Clone, Debug)]
pub struct Interval {
    start_time: WeekTime,
    end_time: WeekTime,
    time_zone: TimeZone,
}

impl Interval {
    /// An interval between two week times.
    pub fn new(start_time: WeekTime, end_time: WeekTime, time_zone: TimeZone) -> Interval {
        Interval {
            start_time,
            end_time,
            time_zone,
        }
    }

    /// The hours configuration equivalent to the intervals.
    pub fn to_hours(intervals: &[Interval]) -> Hours {
        intervals
            .iter()
            .fold(BTreeMap::new(), |mut hours: Hours, interval| {
                hours
                    .entry(interval.start_time.day_of_week())
                    .or_default()
                    .insert(
                        interval.start_time.timestamp(),
                        interval.end_time.timestamp(),
                    );
                hours
            })
    }

    /// The start of the interval.
    pub fn start_time(&self) -> WeekTime {
        self.start_time
    }

    /// The end of the interval.
    pub fn end_time(&self) -> WeekTime {
        self.end_time
    }

    /// The time zone the week times are in.
    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    /// The three-letter name of the day the interval starts on.
    pub fn wday_symbol(&self) -> &'static str {
        self.start_time.wday_symbol()
    }

    /// The start and end of the interval.
    pub fn endpoints(&self) -> [WeekTime; 2] {
        [self.start_time, self.end_time]
    }

    /// Whether the interval covers no time at all.
    pub fn is_empty(&self) -> bool {
        self.start_time >= self.end_time
    }

    /// Whether the instant, read in the interval's time zone, falls within
    /// the interval (start inclusive, end exclusive, minute precision).
    pub fn contains(&self, time: Timestamp) -> bool {
        let week_time = WeekTime::from_zoned(&Zone::new(self.time_zone.clone()).local(time));

        self.start_time <= week_time && week_time < self.end_time
    }

    /// The concrete occurrence of the interval during a week.
    pub fn to_time_segment(&self, week: Week) -> TimeSegment {
        let (start_time, date) = zone::resolve_during_week(&self.time_zone, week, self.start_time);
        let (end_time, _) = zone::resolve_during_week(&self.time_zone, week, self.end_time);

        TimeSegment::dated(start_time, end_time, self.time_zone.clone(), date)
    }

    /// The overlap of two intervals, in this interval's time zone. When the
    /// intervals do not overlap the result is empty and starts at the later
    /// of the two start times.
    pub fn intersection(&self, other: &Interval) -> Interval {
        let lower_bound = later(self.start_time, other.start_time);
        let upper_bound = earlier(self.end_time, other.end_time);

        Interval::new(
            lower_bound,
            later(lower_bound, upper_bound),
            self.time_zone.clone(),
        )
    }

    fn key(&self) -> (WeekTime, WeekTime, Option<&str>, Option<i32>) {
        (
            self.start_time,
            self.end_time,
            self.time_zone.iana_name(),
            self.time_zone
                .to_fixed_offset()
                .ok()
                .map(|offset| offset.seconds()),
        )
    }
}

/// The later of two week times, the first on a tie.
fn later(first: WeekTime, second: WeekTime) -> WeekTime {
    if second > first { second } else { first }
}

/// The earlier of two week times, the first on a tie.
fn earlier(first: WeekTime, second: WeekTime) -> WeekTime {
    if second < first { second } else { first }
}

impl PartialEq for Interval {
    fn eq(&self, other: &Interval) -> bool {
        self.start_time == other.start_time
            && self.end_time == other.end_time
            && self.time_zone == other.time_zone
    }
}

impl Eq for Interval {}

impl PartialOrd for Interval {
    fn partial_cmp(&self, other: &Interval) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Interval {
    fn cmp(&self, other: &Interval) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl BitAnd<&Interval> for &Interval {
    type Output = Interval;

    fn bitand(self, other: &Interval) -> Interval {
        self.intersection(other)
    }
}
