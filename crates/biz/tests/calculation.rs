mod common;

use biz::{
    DayOfWeek, Duration, Error, Schedule, TimeSegment, Unit,
    calculation::{Active, DurationWithin, ForDuration, OnBreak, OnHoliday},
};
use common::*;
use jiff::{Timestamp, civil::date};

mod for_duration {
    use super::*;

    #[test]
    fn units_lists_the_supported_units() {
        assert_eq!(
            ForDuration::units(),
            [Unit::Seconds, Unit::Minutes, Unit::Hours, Unit::Days]
        );
        assert_eq!(Unit::from_name("hour"), Some(Unit::Hours));
        assert_eq!(Unit::from_name("hours"), Some(Unit::Hours));
        assert_eq!(Unit::from_name("parsec"), None);
        assert_eq!(Unit::Hours.name(), "hours");
        assert_eq!(Unit::Days.to_string(), "days");
    }

    #[test]
    fn new_with_a_unit_matches_the_unit_constructor() {
        assert_eq!(
            ForDuration::new(schedule(), 1, Unit::Hours).after(utc(2006, 1, 2, 10, 0, 0)),
            ForDuration::hours(schedule(), 1).after(utc(2006, 1, 2, 10, 0, 0))
        );
    }

    #[test]
    fn accessors() {
        let calculation = ForDuration::minutes(schedule(), 3);

        assert_eq!(calculation.scalar(), 3);
        assert_eq!(calculation.unit(), Unit::Minutes);
        assert_eq!(calculation.schedule().intervals(), schedule().intervals());
    }

    #[test]
    fn zero_scalars_are_allowed() {
        assert_eq!(
            ForDuration::seconds(schedule(), 0).after(utc_day(2006, 1, 3)),
            utc(2006, 1, 3, 10, 0, 0)
        );
    }

    #[test]
    fn seconds() {
        let calculation = ForDuration::seconds(schedule(), 90);

        assert_eq!(
            calculation.before(utc(2006, 1, 4, 16, 1, 30)),
            utc(2006, 1, 4, 16, 0, 0)
        );
        assert_eq!(
            calculation.after(utc(2006, 1, 4, 15, 58, 30)),
            utc(2006, 1, 4, 16, 0, 0)
        );

        let zero = ForDuration::seconds(schedule(), 0);
        assert_eq!(zero.before(utc_day(2006, 1, 3)), utc(2006, 1, 2, 17, 0, 0));
        assert_eq!(zero.after(utc_day(2006, 1, 3)), utc(2006, 1, 3, 10, 0, 0));
    }

    #[test]
    fn minutes() {
        let calculation = ForDuration::minutes(schedule(), 90);

        assert_eq!(
            calculation.before(utc(2006, 1, 4, 16, 30, 0)),
            utc(2006, 1, 4, 15, 0, 0)
        );
        assert_eq!(
            calculation.after(utc(2006, 1, 4, 14, 30, 0)),
            utc(2006, 1, 4, 16, 0, 0)
        );

        let zero = ForDuration::minutes(schedule(), 0);
        assert_eq!(zero.before(utc_day(2006, 1, 3)), utc(2006, 1, 2, 17, 0, 0));
        assert_eq!(zero.after(utc_day(2006, 1, 3)), utc(2006, 1, 3, 10, 0, 0));
    }

    #[test]
    fn hours() {
        let calculation = ForDuration::hours(schedule(), 3);

        assert_eq!(
            calculation.before(utc(2006, 1, 4, 17, 0, 0)),
            utc(2006, 1, 4, 14, 0, 0)
        );
        assert_eq!(
            calculation.after(utc(2006, 1, 4, 13, 0, 0)),
            utc(2006, 1, 4, 16, 0, 0)
        );

        let zero = ForDuration::hours(schedule(), 0);
        assert_eq!(zero.before(utc_day(2006, 1, 3)), utc(2006, 1, 2, 17, 0, 0));
        assert_eq!(zero.after(utc_day(2006, 1, 3)), utc(2006, 1, 3, 10, 0, 0));
    }

    #[test]
    fn hours_ending_exactly_on_a_period_end_report_the_next_period_start() {
        let calculation = ForDuration::hours(schedule(), 8);

        assert_eq!(
            calculation.after(utc(2006, 1, 2, 9, 0, 0)),
            utc(2006, 1, 3, 10, 0, 0)
        );
        assert_eq!(
            calculation.before(utc(2006, 1, 2, 17, 0, 0)),
            utc(2006, 1, 2, 9, 0, 0)
        );
    }

    #[test]
    fn days_before() {
        let calculation = ForDuration::days(schedule(), 2);

        assert_eq!(
            calculation.before(utc(2006, 1, 9, 12, 0, 0)),
            utc(2006, 1, 6, 12, 0, 0)
        );
        assert_eq!(
            calculation.before(utc(2006, 1, 5, 8, 0, 0)),
            utc(2006, 1, 2, 17, 0, 0)
        );
        assert_eq!(
            calculation.before(utc(2006, 1, 5, 18, 0, 0)),
            utc(2006, 1, 3, 16, 0, 0)
        );
        assert_eq!(
            calculation.before(utc(2006, 1, 9, 12, 30, 52)),
            utc(2006, 1, 6, 12, 30, 52)
        );

        let zero = ForDuration::days(schedule(), 0);
        assert_eq!(
            zero.before(utc(2006, 1, 2, 14, 0, 0)),
            utc(2006, 1, 2, 14, 0, 0)
        );
    }

    #[test]
    fn days_after() {
        let calculation = ForDuration::days(schedule(), 2);

        assert_eq!(
            calculation.after(utc(2006, 1, 6, 12, 0, 0)),
            utc(2006, 1, 9, 12, 0, 0)
        );
        assert_eq!(
            calculation.after(utc(2006, 1, 3, 8, 0, 0)),
            utc(2006, 1, 5, 10, 0, 0)
        );
        assert_eq!(
            calculation.after(utc(2006, 1, 3, 18, 0, 0)),
            utc(2006, 1, 6, 9, 0, 0)
        );
        assert_eq!(
            calculation.after(utc(2006, 1, 6, 12, 30, 52)),
            utc(2006, 1, 9, 12, 30, 52)
        );

        let zero = ForDuration::days(schedule(), 0);
        assert_eq!(
            zero.after(utc(2006, 1, 2, 13, 0, 0)),
            utc(2006, 1, 2, 13, 0, 0)
        );
    }

    #[test]
    fn days_respect_the_time_zone() {
        let schedule = spec_builder()
            .time_zone("America/Los_Angeles")
            .build()
            .unwrap();
        let friday_noon = in_zone("America/Los_Angeles", local(2006, 1, 6, 12, 0));

        assert_eq!(
            ForDuration::days(schedule, 1).after(friday_noon),
            in_zone("America/Los_Angeles", local(2006, 1, 7, 12, 0))
        );
    }

    #[test]
    fn running_out_of_time_clamps_to_the_ends_of_time() {
        let schedule = Schedule::builder()
            .hours(DayOfWeek::Mon, [("09:00", "10:00")])
            .build()
            .unwrap();

        assert_eq!(
            ForDuration::hours(schedule.clone(), 1).after(utc_day(9999, 12, 27)),
            biz::time::HEAT_DEATH
        );
        assert_eq!(
            ForDuration::hours(schedule, 1).before(shift(biz::time::BIG_BANG, 3600)),
            biz::time::BIG_BANG
        );
    }
}

mod active {
    use super::*;

    fn subject(time: Timestamp) -> bool {
        let schedule = spec_builder()
            .shifts(date(2006, 1, 7), [("09:00", "11:00")])
            .shifts(date(2006, 1, 10), [("09:00", "11:00")])
            .shifts(date(2006, 1, 11), [("09:00", "11:00")])
            .breaks(date(2006, 1, 3), [("05:30", "11:00")])
            .breaks(date(2006, 1, 10), [("05:30", "11:00")])
            .holidays([date(2006, 1, 4), date(2006, 1, 11)])
            .build()
            .unwrap();

        Active::new(&schedule, time).result()
    }

    #[test]
    fn outside_intervals_and_shifts() {
        assert!(!subject(utc(2006, 1, 1, 6, 0, 0)));
        assert!(!subject(utc(2006, 1, 3, 6, 0, 0)));
        assert!(!subject(utc(2006, 1, 4, 6, 0, 0)));
    }

    #[test]
    fn within_an_interval() {
        assert!(subject(utc(2006, 1, 2, 12, 0, 0)));
        assert!(!subject(utc(2006, 1, 3, 10, 0, 0)));
        assert!(!subject(utc(2006, 1, 4, 12, 0, 0)));
        assert!(!subject(utc(2006, 1, 7, 12, 0, 0)));
    }

    #[test]
    fn within_a_shift() {
        assert!(subject(utc(2006, 1, 7, 10, 0, 0)));
        assert!(!subject(utc(2006, 1, 10, 10, 0, 0)));
        assert!(!subject(utc(2006, 1, 11, 12, 0, 0)));
    }

    #[test]
    fn without_shifts_checks_intervals_breaks_and_holidays() {
        let schedule = spec_builder()
            .breaks(date(2006, 1, 3), [("05:30", "11:00")])
            .holidays([date(2006, 1, 4)])
            .build()
            .unwrap();

        assert!(Active::new(&schedule, utc(2006, 1, 2, 12, 0, 0)).result());
        assert!(!Active::new(&schedule, utc(2006, 1, 3, 10, 0, 0)).result());
        assert!(!Active::new(&schedule, utc(2006, 1, 4, 12, 0, 0)).result());
        assert!(!Active::new(&schedule, utc(2006, 1, 1, 12, 0, 0)).result());
    }
}

mod duration_within {
    use super::*;

    fn subject(period: TimeSegment) -> Duration {
        DurationWithin::new(&schedule(), period).result()
    }

    #[test]
    fn is_zero_when_the_start_is_after_the_end() {
        assert_eq!(
            subject(segment(utc_day(2006, 1, 8), utc_day(2006, 1, 1))),
            Duration::ZERO
        );
    }

    #[test]
    fn is_zero_when_the_start_equals_the_end() {
        assert_eq!(
            subject(segment(utc_day(2006, 1, 1), utc_day(2006, 1, 1))),
            Duration::ZERO
        );
    }

    #[test]
    fn is_the_elapsed_business_time() {
        assert_eq!(
            subject(segment(utc_day(2006, 1, 1), utc_day(2006, 1, 8))),
            Duration::minutes(39 * 60 + 30)
        );
    }
}

mod on_break {
    use super::*;

    fn subject(time: Timestamp) -> bool {
        let schedule = spec_builder()
            .breaks(date(2006, 1, 4), [("11:00", "13:00")])
            .build()
            .unwrap();

        OnBreak::new(&schedule, time).result()
    }

    #[test]
    fn covers_the_break_start_inclusive_and_end_exclusive() {
        assert!(subject(utc(2006, 1, 4, 11, 0, 0)));
        assert!(subject(utc(2006, 1, 4, 12, 0, 0)));
        assert!(!subject(utc(2006, 1, 4, 13, 0, 0)));
        assert!(!subject(utc(2006, 1, 5, 12, 0, 0)));
    }
}

mod on_holiday {
    use super::*;

    fn subject(time: Timestamp) -> bool {
        let schedule = spec_builder().holidays([date(2006, 1, 4)]).build().unwrap();

        OnHoliday::new(&schedule, time).result()
    }

    #[test]
    fn covers_the_holiday_start_inclusive_and_end_exclusive() {
        assert!(subject(utc(2006, 1, 4, 0, 0, 0)));
        assert!(subject(utc(2006, 1, 4, 12, 0, 0)));
        assert!(!subject(utc(2006, 1, 5, 0, 0, 0)));
        assert!(!subject(utc(2006, 1, 5, 12, 0, 0)));
    }
}

#[test]
fn negative_scalars_are_rejected_by_the_extension_traits() {
    use biz::ext::BusinessDuration;

    assert!(matches!((-1i64).business_hours(), Err(Error::Argument(_))));
}
