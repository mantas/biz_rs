mod common;

use biz::{DayTime, Error, time};
use common::*;

fn subject() -> DayTime {
    DayTime::new(day_second(9, 53, 27)).unwrap()
}

#[test]
fn new_accepts_seconds_within_a_day() {
    assert!(DayTime::new(0).is_ok());
    assert!(DayTime::new(time::DAY_SECONDS).is_ok());
    assert!(matches!(DayTime::new(-1), Err(Error::Argument(_))));
    assert!(matches!(
        DayTime::new(time::DAY_SECONDS + 1),
        Err(Error::Argument(_))
    ));
}

#[test]
fn from_time_uses_the_time_of_day() {
    assert_eq!(
        DayTime::from_time(jiff::civil::time(9, 38, 47, 0)),
        DayTime::new(day_second(9, 38, 47)).unwrap()
    );
}

#[test]
fn from_hour_and_from_minute() {
    assert_eq!(
        DayTime::from_hour(9).unwrap(),
        DayTime::new(day_second(9, 0, 0)).unwrap()
    );
    assert_eq!(
        DayTime::from_minute(day_minute(9, 10)).unwrap(),
        DayTime::new(day_second(9, 10, 0)).unwrap()
    );
    assert!(DayTime::from_hour(25).is_err());
}

#[test]
fn from_timestamp_rejects_malformed_timestamps() {
    for timestamp in [
        "timestamp",
        "5:35",
        "12:3",
        "11:35:3",
        "",
        "12:30:00:00",
        "1a:00",
    ] {
        assert!(
            matches!(
                DayTime::from_timestamp(timestamp),
                Err(Error::Configuration(_))
            ),
            "{timestamp:?} should be rejected"
        );
    }
}

#[test]
fn from_timestamp_rejects_times_past_the_end_of_the_day() {
    assert!(matches!(
        DayTime::from_timestamp("25:00"),
        Err(Error::Argument(_))
    ));
    assert!(matches!(
        DayTime::from_timestamp("24:01"),
        Err(Error::Argument(_))
    ));
}

#[test]
fn from_timestamp_parses_hours_and_minutes() {
    assert_eq!(
        DayTime::from_timestamp("21:43").unwrap(),
        DayTime::new(day_second(21, 43, 0)).unwrap()
    );
    assert_eq!(DayTime::from_timestamp("24:00").unwrap(), DayTime::ENDNIGHT);
}

#[test]
fn from_timestamp_parses_seconds() {
    assert_eq!(
        DayTime::from_timestamp("10:55:23").unwrap(),
        DayTime::new(day_second(10, 55, 23)).unwrap()
    );
}

#[test]
fn midnight_and_endnight() {
    assert_eq!(DayTime::midnight(), DayTime::new(0).unwrap());
    assert_eq!(
        DayTime::endnight(),
        DayTime::new(day_second(24, 0, 0)).unwrap()
    );
}

#[test]
fn components() {
    let day_time = subject();

    assert_eq!(day_time.day_second(), day_second(9, 53, 27));
    assert_eq!(day_time.hour(), 9);
    assert_eq!(day_time.minute(), 53);
    assert_eq!(day_time.second(), 27);
    assert_eq!(day_time.day_minute(), 593);
}

#[test]
fn for_dst_moves_an_hour_later_and_wraps() {
    let at = |hour, minute| DayTime::new(day_second(hour, minute, 0)).unwrap();

    assert_eq!(DayTime::MIDNIGHT.for_dst(), at(1, 0));
    assert_eq!(at(12, 0).for_dst(), at(13, 0));
    assert_eq!(at(23, 0).for_dst(), DayTime::MIDNIGHT);
    assert_eq!(at(23, 40).for_dst(), at(0, 40));
    assert_eq!(DayTime::ENDNIGHT.for_dst(), at(1, 0));
}

#[test]
fn timestamp_is_zero_padded() {
    assert_eq!(
        DayTime::new(day_second(4, 3, 0)).unwrap().timestamp(),
        "04:03"
    );
    assert_eq!(
        DayTime::new(day_second(15, 27, 0)).unwrap().timestamp(),
        "15:27"
    );
    assert_eq!(DayTime::ENDNIGHT.timestamp(), "24:00");
    assert_eq!(subject().to_string(), "09:53:27");
}

#[test]
fn compares_by_second() {
    assert!(subject() > DayTime::new(day_second(9, 53, 26)).unwrap());
    assert!(subject() == DayTime::new(day_second(9, 53, 27)).unwrap());
    assert!(subject() < DayTime::new(day_second(9, 53, 28)).unwrap());
}
