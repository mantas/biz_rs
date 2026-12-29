use std::{collections::VecDeque, iter::Peekable};

use jiff::{Timestamp, civil::Date};

use crate::{
    day_time::DayTime,
    schedule::Schedule,
    time_segment::TimeSegment,
    timeline::{Direction, Timeline, Until},
    week::Week,
};

/// Entry point for the business periods of a schedule.
#[derive(Clone, Debug)]
pub struct Periods {
    schedule: Schedule,
}

impl Periods {
    pub(crate) fn new(schedule: Schedule) -> Periods {
        Periods { schedule }
    }

    /// The business periods from the origin onwards, earliest first. A
    /// period the origin falls into starts at the origin.
    pub fn after(&self, origin: Timestamp) -> PeriodIter {
        PeriodIter::new(self.schedule.clone(), origin, Direction::Forward)
    }

    /// The business periods before the origin, latest first. A period the
    /// origin falls into ends at the origin.
    pub fn before(&self, origin: Timestamp) -> PeriodIter {
        PeriodIter::new(self.schedule.clone(), origin, Direction::Backward)
    }

    /// The business periods on a date in the schedule's time zone.
    pub fn on(&self, date: Date) -> Until<PeriodIter> {
        let zone = self.schedule.in_zone();

        self.after(zone.on_date(date, DayTime::MIDNIGHT))
            .timeline()
            .until(zone.on_date(date, DayTime::ENDNIGHT))
    }
}

/// A lazy sequence of business periods running away from an origin.
///
/// Shifts replace the weekly hours on their date in the schedule's time
/// zone, breaks cut periods apart and periods starting on a holiday are
/// dropped.
#[derive(Clone, Debug)]
pub struct PeriodIter {
    schedule: Schedule,
    direction: Direction,
    boundary: TimeSegment,
    linear: Linear,
    pending: VecDeque<TimeSegment>,
}

impl PeriodIter {
    fn new(schedule: Schedule, origin: Timestamp, direction: Direction) -> PeriodIter {
        let origin_week = Week::from_zoned(&schedule.in_zone().local(origin));

        let (boundary, final_week) = match direction {
            // The outermost weeks are left out so that stepping a few days
            // past the week start never leaves the calendar.
            Direction::Forward => (
                TimeSegment::after(origin),
                Week::from_date(Date::MAX).pred(),
            ),
            Direction::Backward => (
                TimeSegment::before(origin),
                Week::from_date(Date::MIN).succ(),
            ),
        };

        let week_periods = WeekPeriods {
            schedule: schedule.clone(),
            direction,
            week: origin_week,
            final_week,
            index: 0,
        };

        let mut shifts = schedule.shifts().to_vec();
        if direction == Direction::Backward {
            shifts.reverse();
        }

        PeriodIter {
            schedule,
            direction,
            boundary,
            linear: Linear {
                periods: week_periods.peekable(),
                shifts: shifts.into_iter().peekable(),
                direction,
            },
            pending: VecDeque::new(),
        }
    }

    /// The direction the periods run in.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// A timeline over the periods, running in their direction.
    pub fn timeline(self) -> Timeline<PeriodIter> {
        let direction = self.direction;

        Timeline::new(self, direction)
    }

    fn active_periods(&self, period: TimeSegment) -> Vec<TimeSegment> {
        let mut periods = vec![period];

        for break_period in self.schedule.breaks() {
            if periods
                .iter()
                .all(|active| active.is_clear_of(break_period))
            {
                continue;
            }

            periods = periods
                .iter()
                .flat_map(|active_period| active_period.difference(break_period))
                .collect();
        }

        if self.direction == Direction::Backward {
            periods.reverse();
        }

        periods
    }
}

impl Iterator for PeriodIter {
    type Item = TimeSegment;

    fn next(&mut self) -> Option<TimeSegment> {
        loop {
            if let Some(period) = self.pending.pop_front() {
                return Some(period);
            }

            let period = self.linear.next()? & &self.boundary;

            if period.is_disjoint() {
                continue;
            }

            let active_periods = self.active_periods(period);
            let holidays = self.schedule.holidays();

            self.pending
                .extend(active_periods.into_iter().filter(|period| {
                    !holidays
                        .iter()
                        .any(|holiday| holiday.contains(period.start_time()))
                }));
        }
    }
}

/// Every occurrence of the weekly intervals, week by week.
#[derive(Clone, Debug)]
struct WeekPeriods {
    schedule: Schedule,
    direction: Direction,
    week: Week,
    final_week: Week,
    index: usize,
}

impl Iterator for WeekPeriods {
    type Item = TimeSegment;

    fn next(&mut self) -> Option<TimeSegment> {
        let intervals = self.schedule.intervals();

        if intervals.is_empty() {
            return None;
        }

        loop {
            let exhausted = match self.direction {
                Direction::Forward => self.week > self.final_week,
                Direction::Backward => self.week < self.final_week,
            };
            if exhausted {
                return None;
            }

            if self.index < intervals.len() {
                let interval = match self.direction {
                    Direction::Forward => &intervals[self.index],
                    Direction::Backward => &intervals[intervals.len() - 1 - self.index],
                };
                self.index += 1;

                return Some(interval.to_time_segment(self.week));
            }

            self.index = 0;
            self.week = match self.direction {
                Direction::Forward => self.week.succ(),
                Direction::Backward => self.week.pred(),
            };
        }
    }
}

/// Merges the weekly periods with the shifts into one ordered sequence,
/// dropping weekly periods that start on the date of a shift. Both carry the
/// schedule's time zone, so the dates compared are the schedule's own.
#[derive(Clone, Debug)]
struct Linear {
    periods: Peekable<WeekPeriods>,
    shifts: Peekable<std::vec::IntoIter<TimeSegment>>,
    direction: Direction,
}

impl Iterator for Linear {
    type Item = TimeSegment;

    fn next(&mut self) -> Option<TimeSegment> {
        loop {
            let (Some(period), Some(shift)) = (self.periods.peek(), self.shifts.peek()) else {
                return self.periods.next();
            };

            if period.date() == shift.date() {
                self.periods.next();
                continue;
            }

            let period_first = match self.direction {
                Direction::Forward => period.date() < shift.date(),
                Direction::Backward => period.date() > shift.date(),
            };

            return if period_first {
                self.periods.next()
            } else {
                self.shifts.next()
            };
        }
    }
}
