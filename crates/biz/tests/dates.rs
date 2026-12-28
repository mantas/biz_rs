mod common;

use biz::{Dates, DayOfWeek};
use jiff::civil::date;

fn subject() -> Dates {
    let schedule = Schedule::builder()
        .hours(DayOfWeek::Mon, [("01:00", "02:00")])
        .holiday(date(2006, 1, 9))
        .build()
        .unwrap();

    Dates::new(&schedule)
}

use biz::Schedule;

#[test]
fn returns_dates_based_on_the_configured_schedule() {
    assert_eq!(
        subject()
            .after(date(2006, 1, 1))
            .take(2)
            .collect::<Vec<_>>(),
        [date(2006, 1, 2), date(2006, 1, 16)]
    );
}

#[test]
fn before_runs_backwards_excluding_the_origin() {
    assert_eq!(
        subject()
            .before(date(2006, 1, 16))
            .take(2)
            .collect::<Vec<_>>(),
        [date(2006, 1, 2), date(2005, 12, 26)]
    );
}

#[test]
fn is_active_checks_weekday_and_exclusions() {
    assert!(subject().is_active(date(2006, 1, 2)));
    assert!(!subject().is_active(date(2006, 1, 3)));
    assert!(!subject().is_active(date(2006, 1, 9)));
    assert_eq!(
        subject().weekdays().iter().copied().collect::<Vec<_>>(),
        [DayOfWeek::Mon]
    );
    assert_eq!(
        subject().excluded().iter().copied().collect::<Vec<_>>(),
        [date(2006, 1, 9)]
    );
}

#[test]
fn days_moves_by_business_days() {
    let dates = subject();

    assert_eq!(
        dates.days(1).after(date(2006, 1, 1)),
        Some(date(2006, 1, 2))
    );
    assert_eq!(
        dates.days(2).after(date(2006, 1, 1)),
        Some(date(2006, 1, 16))
    );
    assert_eq!(
        dates.days(1).before(date(2006, 1, 16)),
        Some(date(2006, 1, 2))
    );

    assert_eq!(
        dates.days(0).after(date(2006, 1, 2)),
        Some(date(2006, 1, 2))
    );
    assert_eq!(
        dates.days(0).after(date(2006, 1, 3)),
        Some(date(2006, 1, 16))
    );
    assert_eq!(
        dates.days(0).before(date(2006, 1, 2)),
        Some(date(2006, 1, 2))
    );
    assert_eq!(
        dates.days(0).before(date(2006, 1, 8)),
        Some(date(2006, 1, 2))
    );
}

#[test]
fn between_is_start_inclusive_and_end_exclusive() {
    assert_eq!(
        subject().between(date(2006, 1, 2), date(2006, 1, 16)),
        [date(2006, 1, 2)]
    );
    assert_eq!(
        subject().between(date(2006, 1, 2), date(2006, 1, 17)),
        [date(2006, 1, 2), date(2006, 1, 16)]
    );
    assert_eq!(subject().between(date(2006, 1, 17), date(2006, 1, 2)), []);
}
