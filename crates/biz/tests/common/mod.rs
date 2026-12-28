#![allow(dead_code)]

use biz::{Builder, DayOfWeek, Schedule, TimeSegment, time};
use jiff::{
    SignedDuration, Timestamp,
    civil::{DateTime, date},
    tz::TimeZone,
};

pub fn utc(year: i16, month: i8, day: i8, hour: i8, minute: i8, second: i8) -> Timestamp {
    TimeZone::UTC
        .to_timestamp(date(year, month, day).at(hour, minute, second, 0))
        .unwrap()
}

pub fn utc_day(year: i16, month: i8, day: i8) -> Timestamp {
    utc(year, month, day, 0, 0, 0)
}

pub fn local(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> DateTime {
    date(year, month, day).at(hour, minute, 0, 0)
}

pub fn in_zone(zone: &str, local: DateTime) -> Timestamp {
    TimeZone::get(zone).unwrap().to_timestamp(local).unwrap()
}

pub fn shift(time: Timestamp, seconds: i64) -> Timestamp {
    time.checked_add(SignedDuration::from_secs(seconds))
        .unwrap()
}

pub fn week_minute(wday: i64, hour: i64, minute: i64) -> i64 {
    wday * time::DAY_MINUTES + day_minute(hour, minute)
}

pub fn day_minute(hour: i64, minute: i64) -> i64 {
    hour * time::HOUR_MINUTES + minute
}

pub fn day_second(hour: i64, minute: i64, second: i64) -> i64 {
    day_minute(hour, minute) * time::MINUTE_SECONDS + second
}

pub fn in_seconds(days: i64, hours: i64, minutes: i64, seconds: i64) -> i64 {
    days * time::DAY_SECONDS + hours * time::HOUR_SECONDS + minutes * time::MINUTE_SECONDS + seconds
}

/// The hours the gem's spec helper configures by default.
pub fn spec_builder() -> Builder {
    Schedule::builder()
        .hours(DayOfWeek::Mon, [("09:00", "17:00")])
        .hours(DayOfWeek::Tue, [("10:00", "16:00")])
        .hours(DayOfWeek::Wed, [("09:00", "17:00")])
        .hours(DayOfWeek::Thu, [("10:00", "16:00")])
        .hours(DayOfWeek::Fri, [("09:00", "17:00")])
        .hours(DayOfWeek::Sat, [("11:00", "14:30")])
        .time_zone("Etc/UTC")
}

pub fn schedule() -> Schedule {
    spec_builder().build().unwrap()
}

pub fn segment(start: Timestamp, end: Timestamp) -> TimeSegment {
    TimeSegment::new(start, end)
}

/// One period per year, January, from 2006 onwards.
pub fn forward_periods() -> impl Iterator<Item = TimeSegment> {
    (2006..=9999).map(|year| segment(utc_day(year, 1, 1), utc_day(year, 2, 1)))
}

/// One period per year, January, from 2006 backwards.
pub fn backward_periods() -> impl Iterator<Item = TimeSegment> {
    (-9998..=2006)
        .rev()
        .map(|year| segment(utc_day(year, 1, 1), utc_day(year, 2, 1)))
}
