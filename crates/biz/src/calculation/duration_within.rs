use crate::{duration::Duration, schedule::Schedule, time_segment::TimeSegment};

/// The amount of business time within a span of time.
#[derive(Clone, Copy, Debug)]
pub struct DurationWithin<'a> {
    schedule: &'a Schedule,
    calculation_period: TimeSegment,
}

impl<'a> DurationWithin<'a> {
    /// A calculation over the span on the schedule.
    pub fn new(schedule: &'a Schedule, calculation_period: TimeSegment) -> DurationWithin<'a> {
        DurationWithin {
            schedule,
            calculation_period,
        }
    }

    /// The business time within the span; zero when it ends before it starts.
    pub fn result(&self) -> Duration {
        self.schedule
            .periods()
            .after(self.calculation_period.start_time())
            .timeline()
            .until(self.calculation_period.end_time())
            .map(|period| period.duration())
            .sum()
    }
}
