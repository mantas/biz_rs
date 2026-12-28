mod common;

use std::collections::BTreeMap;

use biz::{DayOfWeek, Hours, Interval, TimeSegment, Week, WeekTime, time};
use common::*;
use jiff::tz::TimeZone;

fn los_angeles() -> TimeZone {
    TimeZone::get("America/Los_Angeles").unwrap()
}

fn interval(start_minute: i64, end_minute: i64) -> Interval {
    Interval::new(
        WeekTime::start(start_minute),
        WeekTime::end(end_minute),
        los_angeles(),
    )
}

fn subject() -> Interval {
    interval(week_minute(1, 9, 0), week_minute(1, 17, 0))
}

fn hours(entries: &[(DayOfWeek, &[(&str, &str)])]) -> Hours {
    entries
        .iter()
        .map(|(day, periods)| {
            (
                *day,
                periods
                    .iter()
                    .map(|(start, end)| (start.to_string(), end.to_string()))
                    .collect::<BTreeMap<_, _>>(),
            )
        })
        .collect()
}

#[test]
fn to_hours_returns_the_configuration_for_the_intervals() {
    let intervals = [
        interval(week_minute(1, 9, 0), week_minute(1, 17, 0)),
        interval(week_minute(2, 9, 0), week_minute(2, 12, 0)),
        interval(week_minute(2, 13, 0), week_minute(2, 17, 0)),
        interval(week_minute(4, 10, 0), week_minute(4, 16, 0)),
        interval(week_minute(5, 9, 0), week_minute(5, 17, 0)),
    ];

    assert_eq!(
        Interval::to_hours(&intervals),
        hours(&[
            (DayOfWeek::Mon, &[("09:00", "17:00")]),
            (DayOfWeek::Tue, &[("09:00", "12:00"), ("13:00", "17:00")]),
            (DayOfWeek::Thu, &[("10:00", "16:00")]),
            (DayOfWeek::Fri, &[("09:00", "17:00")]),
        ])
    );
}

#[test]
fn accessors() {
    assert_eq!(
        subject().start_time(),
        WeekTime::start(week_minute(1, 9, 0))
    );
    assert_eq!(subject().end_time(), WeekTime::end(week_minute(1, 17, 0)));
    assert_eq!(subject().time_zone(), &los_angeles());
    assert_eq!(
        subject().endpoints(),
        [
            WeekTime::start(week_minute(1, 9, 0)),
            WeekTime::end(week_minute(1, 17, 0))
        ]
    );
}

#[test]
fn wday_symbol_is_the_day_containing_the_start_time() {
    assert_eq!(
        interval(week_minute(1, 12, 0), week_minute(2, 12, 0)).wday_symbol(),
        "mon"
    );
}

#[test]
fn is_empty() {
    let end = week_minute(1, 17, 0);

    assert!(!interval(end - 1, end).is_empty());
    assert!(interval(end, end).is_empty());
    assert!(interval(end + 1, end).is_empty());
}

#[test]
fn contains_reads_the_time_in_the_intervals_time_zone() {
    let new_york = |hour| in_zone("America/New_York", local(2006, 1, 2, hour, 0));

    assert!(!subject().contains(new_york(11)));
    assert!(subject().contains(new_york(12)));
    assert!(subject().contains(new_york(15)));
    assert!(!subject().contains(new_york(20)));
    assert!(!subject().contains(new_york(21)));
}

#[test]
fn to_time_segment_returns_the_occurrence_in_the_week() {
    let la = |datetime| in_zone("America/Los_Angeles", datetime);

    assert_eq!(
        subject().to_time_segment(Week::new(4)),
        TimeSegment::new(la(local(2006, 1, 30, 9, 0)), la(local(2006, 1, 30, 17, 0)))
    );

    let first = DayOfWeek::ALL[0];
    assert_eq!(
        interval(first.start_minute(), first.end_minute()).to_time_segment(Week::new(4)),
        TimeSegment::new(la(local(2006, 1, 29, 0, 0)), la(local(2006, 1, 30, 0, 0)))
    );

    assert_eq!(
        interval(week_minute(0, 0, 0), time::WEEK_MINUTES).to_time_segment(Week::new(4)),
        TimeSegment::new(la(local(2006, 1, 29, 0, 0)), la(local(2006, 2, 5, 0, 0)))
    );
}

#[test]
fn intersection() {
    let other = |start, end| interval(start, end);
    let start = week_minute(1, 9, 0);
    let end = week_minute(1, 17, 0);

    assert_eq!(
        &subject() & &other(week_minute(0, 9, 0), week_minute(0, 17, 0)),
        interval(start, start)
    );
    assert_eq!(
        &subject() & &other(week_minute(1, 8, 0), week_minute(1, 12, 0)),
        interval(start, week_minute(1, 12, 0))
    );
    assert_eq!(
        &subject() & &other(week_minute(1, 8, 0), week_minute(1, 18, 0)),
        interval(start, end)
    );
    assert_eq!(
        &subject() & &other(week_minute(1, 12, 0), week_minute(1, 15, 0)),
        interval(week_minute(1, 12, 0), week_minute(1, 15, 0))
    );
    assert_eq!(
        &subject() & &other(week_minute(1, 12, 0), week_minute(1, 18, 0)),
        interval(week_minute(1, 12, 0), end)
    );
    assert_eq!(
        subject().intersection(&other(week_minute(2, 9, 0), week_minute(2, 17, 0))),
        interval(week_minute(2, 9, 0), week_minute(2, 9, 0))
    );
}

#[test]
fn compares_by_start_end_and_time_zone() {
    let start = week_minute(1, 9, 0);
    let end = week_minute(1, 17, 0);

    assert!(subject() > interval(start - 1, end));
    assert!(subject() < interval(start + 1, end));
    assert!(subject() > interval(start, end - 1));
    assert!(subject() == interval(start, end));

    let new_york = Interval::new(
        WeekTime::start(start),
        WeekTime::end(end),
        TimeZone::get("America/New_York").unwrap(),
    );
    assert!(subject() != new_york);
    assert_eq!(
        subject() < new_york,
        "America/Los_Angeles" < "America/New_York"
    );
}
