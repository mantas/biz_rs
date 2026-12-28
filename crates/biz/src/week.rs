use std::ops::Add;

use jiff::{Zoned, civil::Date};

use crate::{date, time};

/// A week counted from the [epoch](crate::date::EPOCH), a Sunday.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Week {
    week: i64,
}

impl Week {
    /// The week with the given number; `0` starts on the epoch.
    pub const fn new(week: i64) -> Week {
        Week { week }
    }

    /// The week containing a date.
    pub fn from_date(date: Date) -> Week {
        Week::new(date::days_since_epoch(date).div_euclid(time::WEEK_DAYS))
    }

    /// The week containing the local date of a zoned time.
    pub fn from_zoned(time: &Zoned) -> Week {
        Week::from_date(time.date())
    }

    /// The number of the week.
    pub const fn week(self) -> i64 {
        self.week
    }

    /// The Sunday the week starts on.
    pub fn start_date(self) -> Date {
        date::from_day(self.week.saturating_mul(time::WEEK_DAYS))
    }

    /// The following week.
    pub const fn succ(self) -> Week {
        Week::new(self.week + 1)
    }

    /// The preceding week.
    pub const fn pred(self) -> Week {
        Week::new(self.week - 1)
    }

    /// This week and every earlier week down to `final_week`, inclusive.
    pub fn downto(self, final_week: Week) -> impl Iterator<Item = Week> {
        (final_week.week..=self.week).rev().map(Week::new)
    }

    /// This week and every later week up to `final_week`, inclusive.
    pub fn upto(self, final_week: Week) -> impl Iterator<Item = Week> {
        (self.week..=final_week.week).map(Week::new)
    }
}

impl Add for Week {
    type Output = Week;

    fn add(self, other: Week) -> Week {
        Week::new(self.week + other.week)
    }
}
