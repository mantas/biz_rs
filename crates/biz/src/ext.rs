//! Extension traits on `jiff` types and integers that calculate on the
//! [global schedule](crate::configure).
//!
//! ```
//! use biz::{DayOfWeek, ext::*};
//! use jiff::Timestamp;
//!
//! biz::configure(|config| config.hours(DayOfWeek::Mon, [("09:00", "17:00")]))?;
//!
//! let monday: Timestamp = "2006-01-02T10:00:00Z".parse()?;
//!
//! assert!(monday.business_hours()?);
//! assert_eq!(
//!     2.business_hours()?.after(monday),
//!     "2006-01-02T12:00:00Z".parse::<Timestamp>()?,
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use jiff::{Timestamp, Zoned, civil::Date};

use crate::{
    calculation::{ForDuration, Unit},
    error::Error,
};

/// Business-hour predicates on an instant.
pub trait BusinessTime {
    /// Whether the instant is in business hours.
    fn business_hours(&self) -> Result<bool, Error>;

    /// Whether the instant falls within a break.
    fn on_break(&self) -> Result<bool, Error>;

    /// Whether the instant falls on a holiday.
    fn on_holiday(&self) -> Result<bool, Error>;
}

impl BusinessTime for Timestamp {
    fn business_hours(&self) -> Result<bool, Error> {
        crate::in_hours(*self)
    }

    fn on_break(&self) -> Result<bool, Error> {
        crate::on_break(*self)
    }

    fn on_holiday(&self) -> Result<bool, Error> {
        crate::on_holiday(*self)
    }
}

impl BusinessTime for Zoned {
    fn business_hours(&self) -> Result<bool, Error> {
        self.timestamp().business_hours()
    }

    fn on_break(&self) -> Result<bool, Error> {
        self.timestamp().on_break()
    }

    fn on_holiday(&self) -> Result<bool, Error> {
        self.timestamp().on_holiday()
    }
}

/// Business-day predicates on a date.
pub trait BusinessDate {
    /// Whether the date has business hours.
    fn business_day(&self) -> Result<bool, Error>;
}

impl BusinessDate for Date {
    fn business_day(&self) -> Result<bool, Error> {
        Ok(crate::schedule()?.dates().is_active(*self))
    }
}

/// Business-time calculations from an amount.
pub trait BusinessDuration {
    /// A calculation of this many business seconds.
    fn business_seconds(self) -> Result<ForDuration, Error>;

    /// A calculation of this many business minutes.
    fn business_minutes(self) -> Result<ForDuration, Error>;

    /// A calculation of this many business hours.
    fn business_hours(self) -> Result<ForDuration, Error>;

    /// A calculation of this many business days.
    fn business_days(self) -> Result<ForDuration, Error>;
}

macro_rules! business_duration {
    ($($integer:ty),*) => {
        $(
            impl BusinessDuration for $integer {
                fn business_seconds(self) -> Result<ForDuration, Error> {
                    crate::time(scalar(self)?, Unit::Seconds)
                }

                fn business_minutes(self) -> Result<ForDuration, Error> {
                    crate::time(scalar(self)?, Unit::Minutes)
                }

                fn business_hours(self) -> Result<ForDuration, Error> {
                    crate::time(scalar(self)?, Unit::Hours)
                }

                fn business_days(self) -> Result<ForDuration, Error> {
                    crate::time(scalar(self)?, Unit::Days)
                }
            }
        )*
    };
}

business_duration!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

fn scalar<I>(value: I) -> Result<u64, Error>
where
    I: TryInto<u64>,
{
    value
        .try_into()
        .map_err(|_| Error::argument("negative scalar"))
}
