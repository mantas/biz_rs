mod common;

use std::sync::{Mutex, MutexGuard};

use biz::{
    DayOfWeek,
    ext::{BusinessDate, BusinessDuration, BusinessTime},
};
use common::*;
use jiff::{civil::date, tz::TimeZone};

static GLOBAL: Mutex<()> = Mutex::new(());

fn configured(with_breaks: bool) -> MutexGuard<'static, ()> {
    let guard = GLOBAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    biz::configure(|config| {
        let config = config
            .hours(DayOfWeek::Mon, [("09:00", "17:00")])
            .holidays([date(2006, 1, 1)])
            .time_zone("Etc/UTC");

        if with_breaks {
            config.breaks(date(2006, 1, 2), [("10:00", "12:00")])
        } else {
            config
        }
    })
    .unwrap();

    guard
}

#[test]
fn dates_know_whether_they_are_business_days() {
    let _guard = configured(false);

    assert_eq!(date(2006, 1, 2).business_day(), Ok(true));
    assert_eq!(date(2006, 1, 3).business_day(), Ok(false));
}

#[test]
fn integers_perform_for_duration_calculations() {
    let _guard = configured(false);
    let monday = utc(2006, 1, 2, 10, 0, 0);

    assert_eq!(
        1.business_seconds().unwrap().after(monday),
        utc(2006, 1, 2, 10, 0, 1)
    );
    assert_eq!(
        10u8.business_seconds().unwrap().after(monday),
        utc(2006, 1, 2, 10, 0, 10)
    );
    assert_eq!(
        1u64.business_minutes().unwrap().after(monday),
        utc(2006, 1, 2, 10, 1, 0)
    );
    assert_eq!(
        10usize.business_minutes().unwrap().after(monday),
        utc(2006, 1, 2, 10, 10, 0)
    );
    assert_eq!(
        1i64.business_hours().unwrap().after(monday),
        utc(2006, 1, 2, 11, 0, 0)
    );
    assert_eq!(
        10.business_hours().unwrap().after(monday),
        utc(2006, 1, 9, 12, 0, 0)
    );
    assert_eq!(
        1.business_days().unwrap().after(monday),
        utc(2006, 1, 9, 10, 0, 0)
    );
}

#[test]
fn times_answer_business_hour_predicates() {
    let _guard = configured(true);

    assert_eq!(utc(2006, 1, 2, 14, 0, 0).business_hours(), Ok(true));
    assert_eq!(utc(2006, 1, 2, 8, 0, 0).business_hours(), Ok(false));
    assert_eq!(utc(2006, 1, 2, 11, 0, 0).on_break(), Ok(true));
    assert_eq!(utc(2006, 1, 2, 13, 0, 0).on_break(), Ok(false));
    assert_eq!(utc(2006, 1, 1, 12, 0, 0).on_holiday(), Ok(true));
    assert_eq!(utc(2006, 1, 2, 12, 0, 0).on_holiday(), Ok(false));

    let zoned = utc(2006, 1, 2, 14, 0, 0).to_zoned(TimeZone::get("America/New_York").unwrap());
    assert_eq!(zoned.business_hours(), Ok(true));
    assert_eq!(zoned.on_break(), Ok(false));
    assert_eq!(zoned.on_holiday(), Ok(false));
}

#[test]
fn fail_when_the_global_schedule_is_not_configured() {
    let _guard = GLOBAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    biz::clear_schedule();

    assert!(date(2006, 1, 2).business_day().is_err());
    assert!(1.business_hours().is_err());
    assert!(utc(2006, 1, 2, 14, 0, 0).business_hours().is_err());
}
