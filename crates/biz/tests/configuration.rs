mod common;

use std::collections::BTreeMap;

use biz::{
    Builder, Configuration, DayOfWeek, Error, Holiday, Hours, Interval, TimeSegment, WeekTime,
};
use common::*;
use jiff::{civil::date, tz::TimeZone};

fn new_york() -> TimeZone {
    TimeZone::get("America/New_York").unwrap()
}

fn builder() -> Builder {
    spec_builder()
        .shifts(date(2006, 1, 4), [("10:00", "14:00")])
        .shifts(date(2006, 1, 5), [("11:00", "13:00"), ("14:00", "16:00")])
        .breaks(date(2006, 1, 2), [("10:00", "11:30")])
        .breaks(date(2006, 1, 3), [("14:15", "14:30"), ("15:40", "15:50")])
        .holidays([date(2006, 1, 1), date(2006, 12, 25)])
        .time_zone("America/New_York")
}

fn subject() -> Configuration {
    builder().configuration().unwrap()
}

fn interval(wday: i64, start: (i64, i64), end: (i64, i64), time_zone: &str) -> Interval {
    Interval::new(
        WeekTime::start(week_minute(wday, start.0, start.1)),
        WeekTime::end(week_minute(wday, end.0, end.1)),
        TimeZone::get(time_zone).unwrap(),
    )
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
fn builds_without_any_settings() {
    assert!(Builder::new().configuration().is_ok());
    assert_eq!(Configuration::default().intervals().len(), 5);
}

#[test]
fn rejects_an_invalid_configuration() {
    assert!(matches!(
        Configuration::builder()
            .set_hours(Hours::new())
            .configuration(),
        Err(Error::Configuration(_))
    ));
}

#[test]
fn rejects_an_unknown_time_zone() {
    let error = Configuration::builder()
        .time_zone("Mars/Olympus_Mons")
        .configuration()
        .unwrap_err();

    assert!(
        matches!(&error, Error::Configuration(message) if message.contains("Mars/Olympus_Mons"))
    );
}

#[test]
fn rejects_malformed_timestamps() {
    for builder in [
        Configuration::builder().hours(DayOfWeek::Mon, [("9:00", "17:00")]),
        Configuration::builder().shifts(date(2006, 1, 4), [("10:00", "2pm")]),
        Configuration::builder().breaks(date(2006, 1, 4), [("lunch", "13:00")]),
    ] {
        assert!(matches!(
            builder.configuration(),
            Err(Error::Configuration(_))
        ));
    }
}

#[test]
fn round_trips_through_to_builder() {
    let rebuilt = subject().to_builder().configuration().unwrap();

    assert_eq!(rebuilt.intervals(), subject().intervals());
    assert_eq!(rebuilt.shifts(), subject().shifts());
    assert_eq!(rebuilt.breaks(), subject().breaks());
    assert_eq!(rebuilt.holidays(), subject().holidays());
    assert_eq!(rebuilt.time_zone(), subject().time_zone());
}

#[test]
fn intervals_default_to_weekdays_nine_to_five() {
    let configuration = Configuration::builder()
        .time_zone("America/New_York")
        .configuration()
        .unwrap();

    assert_eq!(
        configuration.intervals(),
        (1..=5)
            .map(|wday| interval(wday, (9, 0), (17, 0), "America/New_York"))
            .collect::<Vec<_>>()
    );
}

#[test]
fn intervals_are_built_in_order() {
    assert_eq!(
        subject().intervals(),
        [
            interval(1, (9, 0), (17, 0), "America/New_York"),
            interval(2, (10, 0), (16, 0), "America/New_York"),
            interval(3, (9, 0), (17, 0), "America/New_York"),
            interval(4, (10, 0), (16, 0), "America/New_York"),
            interval(5, (9, 0), (17, 0), "America/New_York"),
            interval(6, (11, 0), (14, 30), "America/New_York"),
        ]
    );
}

#[test]
fn intervals_are_sorted_when_configured_out_of_order() {
    let configuration = Configuration::builder()
        .hours(DayOfWeek::Tue, [("10:00", "16:00")])
        .hours(DayOfWeek::Mon, [("09:00", "17:00")])
        .time_zone("America/New_York")
        .configuration()
        .unwrap();

    assert_eq!(
        configuration.intervals(),
        [
            interval(1, (9, 0), (17, 0), "America/New_York"),
            interval(2, (10, 0), (16, 0), "America/New_York"),
        ]
    );
}

#[test]
fn hours_accumulate_across_calls() {
    let configuration = Configuration::builder()
        .hours(DayOfWeek::Mon, [("09:00", "12:00")])
        .hours(DayOfWeek::Mon, [("13:00", "17:00")])
        .configuration()
        .unwrap();

    assert_eq!(configuration.intervals().len(), 2);
    assert_eq!(configuration.weekdays(), [DayOfWeek::Mon]);
}

#[test]
fn shifts_are_time_segments_in_the_time_zone() {
    let ny = |day, hour, minute| in_zone("America/New_York", local(2006, 1, day, hour, minute));

    assert_eq!(
        subject().shifts(),
        [
            TimeSegment::new(ny(4, 10, 0), ny(4, 14, 0)),
            TimeSegment::new(ny(5, 11, 0), ny(5, 13, 0)),
            TimeSegment::new(ny(5, 14, 0), ny(5, 16, 0)),
        ]
    );
    assert_eq!(Configuration::default().shifts(), []);
}

#[test]
fn breaks_are_time_segments_in_the_time_zone() {
    let ny = |day, hour, minute| in_zone("America/New_York", local(2006, 1, day, hour, minute));

    assert_eq!(
        subject().breaks(),
        [
            TimeSegment::new(ny(2, 10, 0), ny(2, 11, 30)),
            TimeSegment::new(ny(3, 14, 15), ny(3, 14, 30)),
            TimeSegment::new(ny(3, 15, 40), ny(3, 15, 50)),
        ]
    );
    assert_eq!(Configuration::default().breaks(), []);
}

#[test]
fn holidays_are_sorted_and_deduplicated() {
    let configuration = builder()
        .set_holidays(vec![date(2006, 12, 25), date(2006, 1, 1), date(2006, 7, 4)])
        .configuration()
        .unwrap();

    assert_eq!(
        configuration.holidays(),
        [
            Holiday::new(date(2006, 1, 1), new_york()),
            Holiday::new(date(2006, 7, 4), new_york()),
            Holiday::new(date(2006, 12, 25), new_york()),
        ]
    );

    let duplicates = builder()
        .set_holidays(vec![date(2006, 1, 1); 3])
        .configuration()
        .unwrap();
    assert_eq!(
        duplicates.holidays(),
        [Holiday::new(date(2006, 1, 1), new_york())]
    );

    assert_eq!(Configuration::default().holidays(), []);
}

#[test]
fn time_zone_defaults_to_utc() {
    assert_eq!(Configuration::default().time_zone(), &TimeZone::UTC);
    assert_eq!(subject().time_zone(), &new_york());
    assert_eq!(
        Configuration::builder()
            .with_time_zone(new_york())
            .configuration()
            .unwrap()
            .time_zone(),
        &new_york()
    );
}

#[test]
fn weekdays_are_the_days_with_hours() {
    assert_eq!(
        subject().weekdays(),
        [
            DayOfWeek::Mon,
            DayOfWeek::Tue,
            DayOfWeek::Wed,
            DayOfWeek::Thu,
            DayOfWeek::Fri,
            DayOfWeek::Sat,
        ]
    );
}

mod intersect {
    use super::*;

    fn other() -> Configuration {
        Configuration::builder()
            .hours(DayOfWeek::Sun, [("10:00", "12:00")])
            .hours(DayOfWeek::Mon, [("08:00", "10:00")])
            .hours(DayOfWeek::Tue, [("11:00", "15:00")])
            .hours(DayOfWeek::Wed, [("16:00", "18:00")])
            .hours(DayOfWeek::Thu, [("11:00", "12:00"), ("13:00", "14:00")])
            .shifts(date(2006, 1, 15), [("19:00", "19:30")])
            .breaks(date(2006, 1, 3), [("11:15", "11:45")])
            .holidays([date(2006, 1, 1), date(2006, 7, 4), date(2006, 11, 24)])
            .time_zone("Etc/UTC")
            .configuration()
            .unwrap()
    }

    fn intersected() -> Configuration {
        subject().intersect(&other()).unwrap()
    }

    #[test]
    fn intersects_the_intervals() {
        assert_eq!(
            Interval::to_hours(intersected().intervals()),
            hours(&[
                (DayOfWeek::Mon, &[("09:00", "10:00")]),
                (DayOfWeek::Tue, &[("11:00", "15:00")]),
                (DayOfWeek::Wed, &[("16:00", "17:00")]),
                (DayOfWeek::Thu, &[("11:00", "12:00"), ("13:00", "14:00")]),
            ])
        );
    }

    #[test]
    fn uses_no_shifts() {
        assert_eq!(intersected().shifts(), []);
    }

    #[test]
    fn combines_the_breaks() {
        let ny = |day, hour, minute| in_zone("America/New_York", local(2006, 1, day, hour, minute));

        assert_eq!(
            intersected().breaks(),
            [
                TimeSegment::new(ny(2, 10, 0), ny(2, 11, 30)),
                TimeSegment::new(ny(3, 11, 15), ny(3, 11, 45)),
                TimeSegment::new(ny(3, 14, 15), ny(3, 14, 30)),
                TimeSegment::new(ny(3, 15, 40), ny(3, 15, 50)),
            ]
        );
    }

    #[test]
    fn combines_the_holidays() {
        assert_eq!(
            intersected()
                .holidays()
                .iter()
                .map(Holiday::to_date)
                .collect::<Vec<_>>(),
            [
                date(2006, 1, 1),
                date(2006, 7, 4),
                date(2006, 11, 24),
                date(2006, 12, 25)
            ]
        );
    }

    #[test]
    fn uses_the_original_time_zone() {
        assert_eq!(intersected().time_zone(), subject().time_zone());
    }

    #[test]
    fn fails_when_the_hours_do_not_overlap() {
        let sunday_only = Configuration::builder()
            .hours(DayOfWeek::Sun, [("10:00", "12:00")])
            .configuration()
            .unwrap();

        assert!(matches!(
            subject().intersect(&sunday_only),
            Err(Error::Configuration(_))
        ));
    }
}
