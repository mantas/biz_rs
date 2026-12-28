mod common;

use std::sync::Mutex;

use biz::{DayOfWeek, Duration, Error, Holiday, Interval, TimeSegment, Unit, WeekTime};
use common::*;
use jiff::{civil::date, tz::TimeZone};

static GLOBAL: Mutex<()> = Mutex::new(());

fn configured() -> std::sync::MutexGuard<'static, ()> {
    let guard = GLOBAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    biz::configure(|config| {
        config
            .hours(DayOfWeek::Sun, [("11:00", "12:00")])
            .breaks(date(2015, 6, 1), [("10:00", "12:00")])
            .holidays([date(2015, 12, 25)])
            .time_zone("Africa/Abidjan")
    })
    .unwrap();

    guard
}

#[test]
fn delegates_configuration_to_the_global_schedule() {
    let _guard = configured();
    let abidjan = TimeZone::get("Africa/Abidjan").unwrap();

    assert_eq!(
        biz::intervals().unwrap(),
        [Interval::new(
            WeekTime::start(week_minute(0, 11, 0)),
            WeekTime::end(week_minute(0, 12, 0)),
            abidjan.clone(),
        )]
    );
    assert_eq!(biz::shifts().unwrap(), []);
    assert_eq!(biz::breaks().unwrap().len(), 1);
    assert_eq!(
        biz::holidays().unwrap(),
        [Holiday::new(date(2015, 12, 25), abidjan.clone())]
    );
    assert_eq!(biz::time_zone().unwrap(), abidjan);
    assert_eq!(biz::schedule().unwrap().weekdays(), [DayOfWeek::Sun]);
}

#[test]
fn delegates_calculations_to_the_global_schedule() {
    let _guard = configured();

    assert_eq!(
        biz::periods().unwrap().after(utc_day(2006, 1, 1)).next(),
        Some(TimeSegment::new(
            utc(2006, 1, 1, 11, 0, 0),
            utc(2006, 1, 1, 12, 0, 0)
        ))
    );
    assert_eq!(
        biz::dates().unwrap().after(date(2006, 1, 1)).next(),
        Some(date(2006, 1, 8))
    );
    assert_eq!(
        biz::time(2, Unit::Hours)
            .unwrap()
            .after(utc_day(2006, 1, 1)),
        utc(2006, 1, 15, 11, 0, 0)
    );
    assert_eq!(
        biz::within(utc(2006, 1, 1, 11, 30, 0), utc(2006, 1, 8, 11, 30, 0)).unwrap(),
        Duration::hours(1)
    );
    assert_eq!(biz::in_hours(utc(2006, 1, 1, 11, 0, 0)), Ok(true));
    assert_eq!(biz::business_hours(utc(2006, 1, 1, 11, 0, 0)), Ok(true));
    assert_eq!(biz::on_break(utc(2015, 6, 1, 11, 0, 0)), Ok(true));
    assert_eq!(biz::on_holiday(utc(2015, 12, 25, 12, 0, 0)), Ok(true));
}

#[test]
fn fails_hard_when_not_configured() {
    let _guard = GLOBAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    biz::clear_schedule();

    assert_eq!(
        biz::intervals(),
        Err(Error::Configuration("biz not configured".into()))
    );
    assert!(biz::schedule().is_err());
    assert!(biz::time(1, Unit::Hours).is_err());
    assert!(biz::in_hours(utc_day(2006, 1, 1)).is_err());
}

#[test]
fn set_schedule_installs_a_prebuilt_schedule() {
    let _guard = GLOBAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    biz::set_schedule(schedule());

    assert_eq!(biz::schedule().unwrap().intervals().len(), 6);
}
