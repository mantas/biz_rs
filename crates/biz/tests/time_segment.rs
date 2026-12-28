mod common;

use biz::{Duration, TimeSegment, time};
use common::*;
use jiff::{Timestamp, civil::date};

fn start_time() -> Timestamp {
    utc(2006, 1, 8, 9, 30, 0)
}

fn end_time() -> Timestamp {
    utc(2006, 1, 22, 17, 0, 0)
}

fn subject() -> TimeSegment {
    segment(start_time(), end_time())
}

#[test]
fn before_and_after_run_to_the_ends_of_time() {
    assert_eq!(
        TimeSegment::before(start_time()),
        segment(time::BIG_BANG, start_time())
    );
    assert_eq!(
        TimeSegment::after(start_time()),
        segment(start_time(), time::HEAT_DEATH)
    );
}

#[test]
fn duration_is_the_length_in_seconds() {
    assert_eq!(
        subject().duration(),
        Duration::new(in_seconds(14, 7, 30, 0))
    );
    assert_eq!(segment(end_time(), start_time()).duration(), Duration::ZERO);
}

#[test]
fn accessors() {
    assert_eq!(subject().start_time(), start_time());
    assert_eq!(subject().end_time(), end_time());
    assert_eq!(subject().date(), date(2006, 1, 8));
    assert_eq!(subject().endpoints(), [start_time(), end_time()]);
}

#[test]
fn is_empty() {
    assert!(!segment(start_time(), shift(start_time(), 1)).is_empty());
    assert!(segment(start_time(), start_time()).is_empty());
    assert!(!segment(shift(end_time(), 1), end_time()).is_empty());
}

#[test]
fn is_disjoint() {
    assert!(!segment(start_time(), shift(start_time(), 1)).is_disjoint());
    assert!(!segment(start_time(), start_time()).is_disjoint());
    assert!(segment(shift(end_time(), 1), end_time()).is_disjoint());
}

#[test]
fn contains_is_start_inclusive_and_end_exclusive() {
    assert!(!subject().contains(shift(start_time(), -1)));
    assert!(subject().contains(start_time()));
    assert!(subject().contains(shift(start_time(), 1)));
    assert!(!subject().contains(end_time()));
    assert!(!subject().contains(shift(end_time(), 1)));
}

#[test]
fn intersection() {
    let other = |start, end| segment(start, end);

    assert!((subject() & other(utc_day(2006, 1, 1), utc_day(2006, 1, 2))).is_disjoint());
    assert_eq!(
        subject() & other(utc_day(2006, 1, 7), utc(2006, 1, 8, 11, 45, 0)),
        segment(start_time(), utc(2006, 1, 8, 11, 45, 0))
    );
    assert_eq!(
        subject() & other(utc_day(2006, 1, 7), utc_day(2006, 1, 23)),
        segment(start_time(), end_time())
    );
    assert_eq!(
        subject() & other(utc(2006, 1, 8, 11, 30, 0), utc(2006, 1, 9, 12, 30, 0)),
        segment(utc(2006, 1, 8, 11, 30, 0), utc(2006, 1, 9, 12, 30, 0))
    );
    assert_eq!(
        subject() & other(utc(2006, 1, 8, 11, 30, 0), utc_day(2006, 1, 23)),
        segment(utc(2006, 1, 8, 11, 30, 0), end_time())
    );
    assert!((subject() & other(utc_day(2006, 2, 1), utc_day(2006, 2, 7))).is_disjoint());
    assert_eq!(
        subject().intersection(&other(utc_day(2006, 1, 7), utc_day(2006, 1, 23))),
        subject() & other(utc_day(2006, 1, 7), utc_day(2006, 1, 23))
    );
}

#[test]
fn difference() {
    let other = |start, end| segment(start, end);

    assert_eq!(
        subject().difference(&other(utc_day(2006, 1, 1), utc_day(2006, 1, 2))),
        [subject()]
    );

    let before = other(utc_day(2006, 1, 7), utc(2006, 1, 8, 11, 45, 0));
    assert_eq!(
        subject().difference(&before),
        [segment(before.end_time(), subject().end_time())]
    );

    assert_eq!(
        subject().difference(&other(utc_day(2006, 1, 7), utc_day(2006, 1, 23))),
        []
    );

    let middle = other(utc(2006, 1, 8, 11, 30, 0), utc(2006, 1, 9, 12, 30, 0));
    assert_eq!(
        subject().difference(&middle),
        [
            segment(subject().start_time(), middle.start_time()),
            segment(middle.end_time(), subject().end_time()),
        ]
    );

    let after = other(utc(2006, 1, 8, 11, 30, 0), utc_day(2006, 1, 23));
    assert_eq!(
        subject().difference(&after),
        [segment(subject().start_time(), after.start_time())]
    );

    assert_eq!(
        subject().difference(&other(utc_day(2006, 2, 1), utc_day(2006, 2, 7))),
        [subject()]
    );
}

#[test]
fn compares_by_start_then_end() {
    assert!(subject() > segment(shift(start_time(), -1), end_time()));
    assert!(subject() < segment(shift(start_time(), 1), end_time()));
    assert!(subject() > segment(start_time(), shift(end_time(), -1)));
    assert!(subject() < segment(start_time(), shift(end_time(), 1)));
    assert!(subject() == segment(start_time(), end_time()));
}
