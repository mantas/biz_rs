mod common;

use biz::{Builder, Configuration, DayOfWeek, Duration, Schedule, TimeSegment, Unit};
use common::*;
use jiff::{civil::date, tz::offset};

fn builder() -> Builder {
    spec_builder()
        .breaks(date(2006, 1, 2), [("10:00", "11:30")])
        .breaks(date(2006, 1, 3), [("14:15", "14:30"), ("15:40", "15:50")])
        .holidays([date(2006, 1, 1), date(2006, 12, 25)])
}

fn subject() -> Schedule {
    builder().build().unwrap()
}

fn configuration() -> Configuration {
    builder().configuration().unwrap()
}

#[test]
fn delegates_to_the_configuration() {
    assert_eq!(subject().intervals(), configuration().intervals());
    assert_eq!(subject().shifts(), configuration().shifts());
    assert_eq!(subject().breaks(), configuration().breaks());
    assert_eq!(subject().holidays(), configuration().holidays());
    assert_eq!(subject().time_zone(), configuration().time_zone());
    assert_eq!(subject().weekdays(), configuration().weekdays());
    assert_eq!(
        subject().configuration().intervals(),
        configuration().intervals()
    );
}

#[test]
fn configure_applies_settings_to_a_builder() {
    let schedule = Schedule::configure(|config| {
        config
            .hours(DayOfWeek::Mon, [("01:00", "02:00")])
            .time_zone("Etc/UTC")
    })
    .unwrap();

    assert_eq!(schedule.intervals().len(), 1);
    assert!(Schedule::configure(|config| config.time_zone("Nowhere/Nowhere")).is_err());
}

#[test]
fn default_is_weekdays_nine_to_five_utc() {
    let schedule = Schedule::default();

    assert_eq!(schedule.intervals().len(), 5);
    assert!(schedule.in_hours(utc(2006, 1, 2, 12, 0, 0)));
    assert!(!schedule.in_hours(utc(2006, 1, 7, 12, 0, 0)));
}

#[test]
fn periods_returns_periods_for_the_schedule() {
    let schedule = Schedule::builder()
        .hours(DayOfWeek::Mon, [("01:00", "02:00")])
        .build()
        .unwrap();

    assert_eq!(
        schedule.periods().after(utc_day(2006, 1, 1)).next(),
        Some(TimeSegment::new(
            utc(2006, 1, 2, 1, 0, 0),
            utc(2006, 1, 2, 2, 0, 0)
        ))
    );
}

#[test]
fn dates_returns_dates_for_the_schedule() {
    let schedule = Schedule::builder()
        .hours(DayOfWeek::Mon, [("09:00", "17:00")])
        .hours(DayOfWeek::Fri, [("09:00", "17:00")])
        .build()
        .unwrap();

    assert_eq!(
        schedule
            .dates()
            .after(date(2006, 1, 1))
            .take(2)
            .collect::<Vec<_>>(),
        [date(2006, 1, 2), date(2006, 1, 6)]
    );
}

#[test]
fn time_returns_the_time_after_an_amount_of_business_time() {
    assert_eq!(
        subject()
            .time(30, Unit::Minutes)
            .after(utc(2006, 1, 2, 9, 0, 0)),
        utc(2006, 1, 2, 9, 30, 0)
    );
}

#[test]
fn within_returns_the_business_time_between_two_times() {
    assert_eq!(
        subject().within(utc(2006, 1, 5, 12, 0, 0), utc(2006, 1, 6, 12, 0, 0)),
        Duration::hours(7)
    );
}

#[test]
fn in_hours_and_business_hours() {
    assert!(!subject().in_hours(utc(2006, 1, 2, 8, 0, 0)));
    assert!(subject().in_hours(utc(2006, 1, 2, 12, 0, 0)));
    assert!(!subject().business_hours(utc(2006, 1, 2, 8, 0, 0)));
    assert!(subject().business_hours(utc(2006, 1, 2, 12, 0, 0)));
}

#[test]
fn on_break() {
    assert!(subject().on_break(utc(2006, 1, 2, 11, 0, 0)));
    assert!(!subject().on_break(utc(2006, 1, 2, 13, 0, 0)));
}

#[test]
fn on_holiday() {
    assert!(subject().on_holiday(utc(2006, 12, 25, 12, 0, 0)));
    assert!(!subject().on_holiday(utc(2006, 12, 26, 12, 0, 0)));
}

#[test]
fn in_zone_converts_into_the_schedules_time_zone() {
    let schedule = builder().time_zone("America/Los_Angeles").build().unwrap();
    let time = utc(2006, 1, 1, 10, 0, 0);

    assert_eq!(schedule.in_zone().local(time).timestamp(), time);
    assert_eq!(schedule.in_zone().local(time).offset(), offset(-8));
}

#[test]
fn intersect_returns_an_intersected_schedule() {
    let other = Schedule::builder()
        .hours(DayOfWeek::Sun, [("10:00", "12:00")])
        .hours(DayOfWeek::Mon, [("08:00", "10:00")])
        .hours(DayOfWeek::Tue, [("11:00", "15:00")])
        .hours(DayOfWeek::Wed, [("16:00", "18:00")])
        .hours(DayOfWeek::Thu, [("11:00", "12:00"), ("13:00", "14:00")])
        .breaks(date(2006, 1, 3), [("11:15", "11:45")])
        .holidays([date(2006, 1, 1), date(2006, 7, 4), date(2006, 11, 24)])
        .time_zone("America/Los_Angeles")
        .build()
        .unwrap();

    assert_eq!(
        subject()
            .intersect(&other)
            .unwrap()
            .periods()
            .after(utc_day(2006, 1, 1))
            .take(3)
            .collect::<Vec<_>>(),
        [
            TimeSegment::new(utc(2006, 1, 2, 9, 0, 0), utc(2006, 1, 2, 10, 0, 0)),
            TimeSegment::new(utc(2006, 1, 3, 11, 0, 0), utc(2006, 1, 3, 11, 15, 0)),
            TimeSegment::new(utc(2006, 1, 3, 11, 45, 0), utc(2006, 1, 3, 14, 15, 0)),
        ]
    );
}

#[test]
fn clones_share_the_configuration() {
    let schedule = subject();
    let clone = schedule.clone();

    assert_eq!(clone.intervals(), schedule.intervals());
    assert_eq!(
        clone.time(1, Unit::Hours).after(utc(2006, 1, 2, 9, 0, 0)),
        schedule
            .time(1, Unit::Hours)
            .after(utc(2006, 1, 2, 9, 0, 0))
    );
}
