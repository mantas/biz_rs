use std::ops::BitAnd;

use jiff::{Timestamp, civil::Date};

use crate::{duration::Duration, time};

/// A span of time between two instants, start inclusive and end exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeSegment {
    start_time: Timestamp,
    end_time: Timestamp,
    date: Date,
}

impl TimeSegment {
    /// A segment between two instants.
    pub fn new(start_time: Timestamp, end_time: Timestamp) -> TimeSegment {
        TimeSegment {
            start_time,
            end_time,
            date: time::utc_date(start_time),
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

    /// The UTC date the segment starts on.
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

    /// The overlap of two segments, disjoint when they do not overlap.
    pub fn intersection(&self, other: &TimeSegment) -> TimeSegment {
        TimeSegment::new(
            self.start_time.max(other.start_time),
            self.end_time.min(other.end_time),
        )
    }

    /// The parts of this segment not covered by `other`: up to two segments,
    /// in chronological order.
    pub fn difference(&self, other: &TimeSegment) -> Vec<TimeSegment> {
        [
            TimeSegment::new(self.start_time, other.start_time),
            TimeSegment::new(other.end_time, self.end_time),
        ]
        .into_iter()
        .filter(|potential| !potential.is_disjoint())
        .map(|potential| self.intersection(&potential))
        .collect()
    }
}

impl BitAnd for TimeSegment {
    type Output = TimeSegment;

    fn bitand(self, other: TimeSegment) -> TimeSegment {
        self.intersection(&other)
    }
}

impl BitAnd<&TimeSegment> for &TimeSegment {
    type Output = TimeSegment;

    fn bitand(self, other: &TimeSegment) -> TimeSegment {
        self.intersection(other)
    }
}
