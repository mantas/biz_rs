use jiff::Timestamp;

use crate::schedule::Schedule;

/// Whether an instant falls on a holiday.
#[derive(Clone, Copy, Debug)]
pub struct OnHoliday<'a> {
    schedule: &'a Schedule,
    time: Timestamp,
}

impl<'a> OnHoliday<'a> {
    /// A calculation for the instant on the schedule.
    pub fn new(schedule: &'a Schedule, time: Timestamp) -> OnHoliday<'a> {
        OnHoliday { schedule, time }
    }

    /// Whether the instant falls on a holiday.
    pub fn result(&self) -> bool {
        self.schedule
            .holidays()
            .iter()
            .any(|holiday| holiday.contains(self.time))
    }
}
