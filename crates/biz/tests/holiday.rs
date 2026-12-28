mod common;

use biz::{Holiday, TimeSegment};
use common::*;
use jiff::{civil::date, tz::TimeZone};

fn subject() -> Holiday {
    Holiday::new(
        date(2010, 7, 15),
        TimeZone::get("America/Los_Angeles").unwrap(),
    )
}

#[test]
fn contains_covers_the_date_in_the_holidays_time_zone() {
    let new_york = |day, hour| in_zone("America/New_York", local(2010, 7, day, hour, 0));

    assert!(!subject().contains(new_york(15, 2)));
    assert!(subject().contains(new_york(15, 3)));
    assert!(subject().contains(new_york(15, 15)));
    assert!(!subject().contains(new_york(16, 3)));
    assert!(!subject().contains(new_york(16, 4)));
}

#[test]
fn to_time_segment_spans_the_whole_date() {
    assert_eq!(
        subject().to_time_segment(),
        TimeSegment::new(
            in_zone("America/Los_Angeles", local(2010, 7, 15, 0, 0)),
            in_zone("America/Los_Angeles", local(2010, 7, 16, 0, 0)),
        )
    );
}

#[test]
fn accessors() {
    assert_eq!(subject().to_date(), date(2010, 7, 15));
    assert_eq!(subject().date(), date(2010, 7, 15));
    assert_eq!(
        subject().time_zone(),
        &TimeZone::get("America/Los_Angeles").unwrap()
    );
}

#[test]
fn compares_by_date_then_time_zone() {
    let time_zone = TimeZone::get("America/Los_Angeles").unwrap();

    assert!(subject() > Holiday::new(date(2010, 7, 14), time_zone.clone()));
    assert!(subject() < Holiday::new(date(2010, 7, 16), time_zone.clone()));
    assert!(
        subject()
            != Holiday::new(
                date(2010, 7, 15),
                TimeZone::get("America/New_York").unwrap()
            )
    );
    assert!(subject() == Holiday::new(date(2010, 7, 15), time_zone));
}
