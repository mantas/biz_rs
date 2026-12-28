use jiff::Timestamp;

use crate::schedule::Schedule;

/// Whether an instant is in business hours.
#[derive(Clone, Copy, Debug)]
pub struct Active<'a> {
    schedule: &'a Schedule,
    time: Timestamp,
}

impl<'a> Active<'a> {
    /// A calculation for the instant on the schedule.
    pub fn new(schedule: &'a Schedule, time: Timestamp) -> Active<'a> {
        Active { schedule, time }
    }

    /// Whether the instant is in business hours: within an interval or a
    /// shift, and neither on a holiday nor during a break.
    pub fn result(&self) -> bool {
        if self.schedule.shifts().is_empty() {
            return self.in_hours() && self.active();
        }

        self.schedule
            .periods()
            .after(self.time)
            .next()
            .is_some_and(|period| period.contains(self.time))
    }

    fn in_hours(&self) -> bool {
        self.schedule
            .intervals()
            .iter()
            .any(|interval| interval.contains(self.time))
    }

    fn active(&self) -> bool {
        !self
            .schedule
            .holidays()
            .iter()
            .any(|holiday| holiday.contains(self.time))
            && !self
                .schedule
                .breaks()
                .iter()
                .any(|break_period| break_period.contains(self.time))
    }
}
