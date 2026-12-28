use jiff::Timestamp;

use crate::schedule::Schedule;

/// Whether an instant falls within a break.
#[derive(Clone, Copy, Debug)]
pub struct OnBreak<'a> {
    schedule: &'a Schedule,
    time: Timestamp,
}

impl<'a> OnBreak<'a> {
    /// A calculation for the instant on the schedule.
    pub fn new(schedule: &'a Schedule, time: Timestamp) -> OnBreak<'a> {
        OnBreak { schedule, time }
    }

    /// Whether the instant falls within a break.
    pub fn result(&self) -> bool {
        self.schedule
            .breaks()
            .iter()
            .any(|break_period| break_period.contains(self.time))
    }
}
