use std::cmp::Ordering;

use jiff::{Timestamp, civil::Date, tz::TimeZone};

use crate::{day_time::DayTime, time_segment::TimeSegment, zone};

/// A whole day without business hours, in a time zone.
#[derive(Clone, Debug)]
pub struct Holiday {
    date: Date,
    time_zone: TimeZone,
    time_segment: TimeSegment,
}

impl Holiday {
    /// A holiday on the date in the time zone.
    pub fn new(date: Date, time_zone: TimeZone) -> Holiday {
        let (start_time, start_date) = zone::resolve(&time_zone, date, DayTime::MIDNIGHT);
        let (end_time, _) = zone::resolve(&time_zone, date, DayTime::ENDNIGHT);

        Holiday {
            date,
            time_segment: TimeSegment::dated(start_time, end_time, time_zone.clone(), start_date),
            time_zone,
        }
    }

    /// Whether the instant falls on the holiday.
    pub fn contains(&self, time: Timestamp) -> bool {
        self.time_segment.contains(time)
    }

    /// The day as a span of instants.
    pub fn to_time_segment(&self) -> TimeSegment {
        self.time_segment.clone()
    }

    /// The date of the holiday.
    pub fn to_date(&self) -> Date {
        self.date
    }

    /// The date of the holiday.
    pub fn date(&self) -> Date {
        self.date
    }

    /// The time zone the holiday is observed in.
    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    fn key(&self) -> (Date, Option<&str>, Option<i32>) {
        (
            self.date,
            self.time_zone.iana_name(),
            self.time_zone
                .to_fixed_offset()
                .ok()
                .map(|offset| offset.seconds()),
        )
    }
}

impl PartialEq for Holiday {
    fn eq(&self, other: &Holiday) -> bool {
        self.date == other.date && self.time_zone == other.time_zone
    }
}

impl Eq for Holiday {}

impl PartialOrd for Holiday {
    fn partial_cmp(&self, other: &Holiday) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Holiday {
    fn cmp(&self, other: &Holiday) -> Ordering {
        self.key().cmp(&other.key())
    }
}
