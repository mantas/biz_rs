use std::collections::BTreeSet;

use jiff::civil::Date;

use crate::{day_of_week::DayOfWeek, holiday::Holiday, schedule::Schedule};

/// Business-day calculations: a date is active when its weekday has
/// configured hours and it is not a holiday. Shifts play no part.
///
/// This is the counterpart of the `clavius` schedule the Ruby gem delegates
/// to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dates {
    weekdays: BTreeSet<DayOfWeek>,
    excluded: BTreeSet<Date>,
}

impl Dates {
    /// The business days of a schedule.
    pub fn new(schedule: &Schedule) -> Dates {
        Dates::from_parts(
            schedule.weekdays().iter().copied(),
            schedule.holidays().iter().map(Holiday::date),
        )
    }

    pub(crate) fn from_parts<W, E>(weekdays: W, excluded: E) -> Dates
    where
        W: IntoIterator<Item = DayOfWeek>,
        E: IntoIterator<Item = Date>,
    {
        Dates {
            weekdays: weekdays.into_iter().collect(),
            excluded: excluded.into_iter().collect(),
        }
    }

    /// The days of the week that are business days.
    pub fn weekdays(&self) -> &BTreeSet<DayOfWeek> {
        &self.weekdays
    }

    /// The dates excluded from being business days.
    pub fn excluded(&self) -> &BTreeSet<Date> {
        &self.excluded
    }

    /// Whether the date is a business day.
    pub fn is_active(&self, date: Date) -> bool {
        self.weekdays.contains(&DayOfWeek::from(date.weekday())) && !self.excluded.contains(&date)
    }

    /// The business days strictly before the date, latest first.
    pub fn before(&self, date: Date) -> impl Iterator<Item = Date> + '_ {
        std::iter::successors(date.yesterday().ok(), |date| date.yesterday().ok())
            .filter(move |date| self.is_active(*date))
    }

    /// The business days strictly after the date, earliest first.
    pub fn after(&self, date: Date) -> impl Iterator<Item = Date> + '_ {
        std::iter::successors(date.tomorrow().ok(), |date| date.tomorrow().ok())
            .filter(move |date| self.is_active(*date))
    }

    /// A calculation moving a number of business days from a date.
    pub fn days(&self, number: u64) -> DaysFrom<'_> {
        DaysFrom {
            dates: self,
            number,
        }
    }

    /// The business days from `start_date` (inclusive) to `end_date`
    /// (exclusive).
    pub fn between(&self, start_date: Date, end_date: Date) -> Vec<Date> {
        std::iter::successors(Some(start_date), |date| date.tomorrow().ok())
            .take_while(move |date| *date < end_date)
            .filter(move |date| self.is_active(*date))
            .collect()
    }
}

/// Moves a number of business days from a date.
#[derive(Clone, Copy, Debug)]
pub struct DaysFrom<'a> {
    dates: &'a Dates,
    number: u64,
}

impl DaysFrom<'_> {
    /// The business day the given number of business days before the
    /// origin; for zero days, the latest business day on or before it.
    ///
    /// `None` when no such day exists within the supported calendar range.
    pub fn before(&self, origin: Date) -> Option<Date> {
        if self.number == 0 {
            return std::iter::successors(Some(origin), |date| date.yesterday().ok())
                .find(|date| self.dates.is_active(*date));
        }

        self.dates.before(origin).take(self.take_count()).last()
    }

    /// The business day the given number of business days after the
    /// origin; for zero days, the earliest business day on or after it.
    ///
    /// `None` when no such day exists within the supported calendar range.
    pub fn after(&self, origin: Date) -> Option<Date> {
        if self.number == 0 {
            return std::iter::successors(Some(origin), |date| date.tomorrow().ok())
                .find(|date| self.dates.is_active(*date));
        }

        self.dates.after(origin).take(self.take_count()).last()
    }

    fn take_count(&self) -> usize {
        usize::try_from(self.number).unwrap_or(usize::MAX)
    }
}
