use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    ops::BitAnd,
};

use jiff::{Timestamp, civil::Date, tz::TimeZone};

use crate::{duration::Duration, time};

/// A span of time between two instants, start inclusive and end exclusive.
///
/// A segment that belongs to a schedule (a business period, a shift, a
/// break, a holiday) carries the schedule's time zone, and so does every
/// segment cut from it. The zone decides which calendar [`date`] the segment
/// starts on; it plays no part in comparisons, which look at the two
/// instants only.
///
/// [`date`]: TimeSegment::date
#[derive(Clone, Debug)]
pub struct TimeSegment {
    start_time: Timestamp,
    end_time: Timestamp,
    time_zone: Option<TimeZone>,
    date: Date,
}

impl TimeSegment {
    /// A segment between two instants, in no particular time zone.
    pub fn new(start_time: Timestamp, end_time: Timestamp) -> TimeSegment {
        TimeSegment {
            start_time,
            end_time,
            time_zone: None,
            date: time::utc_date(start_time),
        }
    }

    /// A segment between two instants, in a time zone.
    pub fn in_zone(start_time: Timestamp, end_time: Timestamp, time_zone: TimeZone) -> TimeSegment {
        TimeSegment {
            start_time,
            end_time,
            date: time::local_date(start_time, &time_zone),
            time_zone: Some(time_zone),
        }
    }

    /// A segment in a time zone whose start is known to fall on `date` there.
    pub(crate) fn dated(
        start_time: Timestamp,
        end_time: Timestamp,
        time_zone: TimeZone,
        date: Date,
    ) -> TimeSegment {
        TimeSegment {
            start_time,
            end_time,
            time_zone: Some(time_zone),
            date,
        }
    }

    /// Everything before an instant.
    pub fn before(time: Timestamp) -> TimeSegment {
        TimeSegment::new(time::BIG_BANG, time)
    }

    /// Everything after an instant.
    pub fn after(time: Timestamp) -> TimeSegment {
        TimeSegment::new(time, time::HEAT_DEATH)
    }

    /// The start of the segment.
    pub fn start_time(&self) -> Timestamp {
        self.start_time
    }

    /// The end of the segment.
    pub fn end_time(&self) -> Timestamp {
        self.end_time
    }

    /// The time zone the segment is in, if it has one.
    pub fn time_zone(&self) -> Option<&TimeZone> {
        self.time_zone.as_ref()
    }

    /// The calendar date the segment starts on: in its time zone, or in UTC
    /// when it has none.
    pub fn date(&self) -> Date {
        self.date
    }

    /// The length of the segment; zero for an empty or disjoint segment.
    pub fn duration(&self) -> Duration {
        Duration::new(time::seconds_between(self.start_time, self.end_time).max(0))
    }

    /// The start and end of the segment.
    pub fn endpoints(&self) -> [Timestamp; 2] {
        [self.start_time, self.end_time]
    }

    /// Whether the segment starts and ends at the same instant.
    pub fn is_empty(&self) -> bool {
        self.start_time == self.end_time
    }

    /// Whether the segment ends before it starts.
    pub fn is_disjoint(&self) -> bool {
        self.start_time > self.end_time
    }

    /// Whether the instant is within the segment (start inclusive, end
    /// exclusive).
    pub fn contains(&self, time: Timestamp) -> bool {
        self.start_time <= time && time < self.end_time
    }

    /// The overlap of two segments, disjoint when they do not overlap. It
    /// is in the time zone of this segment, or of `other` when this segment
    /// has none.
    pub fn intersection(&self, other: &TimeSegment) -> TimeSegment {
        self.clone().intersect(other)
    }

    /// The parts of this segment not covered by `other`: up to two segments,
    /// in chronological order and in the time zone of this segment.
    pub fn difference(&self, other: &TimeSegment) -> Vec<TimeSegment> {
        [
            (self.start_time, other.start_time),
            (other.end_time, self.end_time),
        ]
        .into_iter()
        .filter(|(start_time, end_time)| start_time <= end_time)
        .map(|(start_time, end_time)| self.clone().clip(start_time, end_time))
        .collect()
    }

    /// Whether `other` lies wholly before or wholly after this segment
    /// without touching it, so that the [`difference`](Self::difference) is
    /// this segment unchanged.
    pub(crate) fn is_clear_of(&self, other: &TimeSegment) -> bool {
        !other.is_disjoint()
            && (other.end_time < self.start_time || other.start_time > self.end_time)
    }

    fn intersect(self, other: &TimeSegment) -> TimeSegment {
        if self.time_zone.is_none() && other.time_zone.is_some() {
            other.clone().clip(self.start_time, self.end_time)
        } else {
            self.clip(other.start_time, other.end_time)
        }
    }

    /// The segment with its start no earlier than `start_time` and its end
    /// no later than `end_time`.
    pub(crate) fn clip(mut self, start_time: Timestamp, end_time: Timestamp) -> TimeSegment {
        if start_time > self.start_time {
            self.date = match &self.time_zone {
                Some(time_zone) => time::local_date(start_time, time_zone),
                None => time::utc_date(start_time),
            };
            self.start_time = start_time;
        }
        self.end_time = self.end_time.min(end_time);

        self
    }
}

impl PartialEq for TimeSegment {
    fn eq(&self, other: &TimeSegment) -> bool {
        self.endpoints() == other.endpoints()
    }
}

impl Eq for TimeSegment {}

impl PartialOrd for TimeSegment {
    fn partial_cmp(&self, other: &TimeSegment) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TimeSegment {
    fn cmp(&self, other: &TimeSegment) -> Ordering {
        self.endpoints().cmp(&other.endpoints())
    }
}

impl Hash for TimeSegment {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.endpoints().hash(state);
    }
}

impl BitAnd for TimeSegment {
    type Output = TimeSegment;

    fn bitand(self, other: TimeSegment) -> TimeSegment {
        self.intersect(&other)
    }
}

impl BitAnd<&TimeSegment> for TimeSegment {
    type Output = TimeSegment;

    fn bitand(self, other: &TimeSegment) -> TimeSegment {
        self.intersect(other)
    }
}

impl BitAnd<&TimeSegment> for &TimeSegment {
    type Output = TimeSegment;

    fn bitand(self, other: &TimeSegment) -> TimeSegment {
        self.intersection(other)
    }
}
