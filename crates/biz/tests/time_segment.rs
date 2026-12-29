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

mod time_zone {
    use super::*;
    use jiff::tz::TimeZone;

    fn tokyo() -> TimeZone {
        TimeZone::get("Asia/Tokyo").unwrap()
    }

    fn at(day: i8, hour: i8) -> Timestamp {
        in_zone("Asia/Tokyo", local(2026, 1, day, hour, 0))
    }

    /// Monday 08:00 to Tuesday 10:00 in Tokyo; it starts on Sunday in UTC.
    fn zoned() -> TimeSegment {
        TimeSegment::in_zone(at(5, 8), at(6, 10), tokyo())
    }

    #[test]
    fn the_date_is_the_start_date_in_the_time_zone() {
        assert_eq!(zoned().date(), date(2026, 1, 5));
        assert_eq!(zoned().time_zone(), Some(&tokyo()));
    }

    #[test]
    fn without_a_time_zone_the_date_is_the_start_date_in_utc() {
        let plain = segment(at(5, 8), at(6, 10));

        assert_eq!(plain.date(), date(2026, 1, 4));
        assert_eq!(plain.time_zone(), None);
    }

    #[test]
    fn the_time_zone_plays_no_part_in_comparisons() {
        let plain = segment(at(5, 8), at(6, 10));

        assert_eq!(zoned(), plain);
        assert_eq!(zoned().cmp(&plain), std::cmp::Ordering::Equal);
    }

    #[test]
    fn an_intersection_keeps_the_time_zone() {
        let cut = zoned() & segment(at(6, 1), at(7, 0));

        assert_eq!(cut, segment(at(6, 1), at(6, 10)));
        assert_eq!(cut.time_zone(), Some(&tokyo()));
        // 01:00 on Tuesday in Tokyo is still Monday in UTC.
        assert_eq!(cut.date(), date(2026, 1, 6));
    }

    #[test]
    fn an_intersection_takes_the_time_zone_of_either_segment() {
        let cut = TimeSegment::after(at(6, 1)) & zoned();

        assert_eq!(cut.time_zone(), Some(&tokyo()));
        assert_eq!(cut.date(), date(2026, 1, 6));
        assert_eq!(
            (segment(at(5, 8), at(5, 9)) & segment(at(5, 8), at(5, 9))).time_zone(),
            None
        );
    }

    #[test]
    fn a_difference_keeps_the_time_zone() {
        let pieces = zoned().difference(&segment(at(5, 12), at(6, 1)));

        assert_eq!(
            pieces,
            [segment(at(5, 8), at(5, 12)), segment(at(6, 1), at(6, 10))]
        );
        for piece in &pieces {
            assert_eq!(piece.time_zone(), Some(&tokyo()));
        }
        assert_eq!(pieces[0].date(), date(2026, 1, 5));
        assert_eq!(pieces[1].date(), date(2026, 1, 6));
    }
}
