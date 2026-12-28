mod common;

use biz::{Builder, DayOfWeek, Direction, TimeSegment};
use common::*;
use jiff::{Timestamp, civil::date};

fn seg(start: (i8, i8, i8), end: (i8, i8, i8)) -> TimeSegment {
    segment(
        utc(2006, 1, start.0, start.1, start.2, 0),
        utc(2006, 1, end.0, end.1, end.2, 0),
    )
}

mod after {
    use super::*;

    fn builder() -> Builder {
        spec_builder()
            .shifts(date(2005, 12, 31), [("10:00", "14:00")])
            .shifts(date(2006, 1, 4), [("08:00", "12:00")])
            .shifts(date(2006, 1, 6), [("09:00", "10:00")])
            .holidays([date(2006, 1, 16), date(2006, 1, 18)])
    }

    fn periods(builder: Builder, origin: Timestamp) -> Vec<TimeSegment> {
        builder
            .build()
            .unwrap()
            .periods()
            .after(origin)
            .take(12)
            .collect()
    }

    #[test]
    fn one_week_of_periods() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 1))[..6],
            [
                seg((2, 9, 0), (2, 17, 0)),
                seg((3, 10, 0), (3, 16, 0)),
                seg((4, 8, 0), (4, 12, 0)),
                seg((5, 10, 0), (5, 16, 0)),
                seg((6, 9, 0), (6, 10, 0)),
                seg((7, 11, 0), (7, 14, 30)),
            ]
        );
    }

    #[test]
    fn multiple_weeks_of_periods() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 1)),
            [
                seg((2, 9, 0), (2, 17, 0)),
                seg((3, 10, 0), (3, 16, 0)),
                seg((4, 8, 0), (4, 12, 0)),
                seg((5, 10, 0), (5, 16, 0)),
                seg((6, 9, 0), (6, 10, 0)),
                seg((7, 11, 0), (7, 14, 30)),
                seg((9, 9, 0), (9, 17, 0)),
                seg((10, 10, 0), (10, 16, 0)),
                seg((11, 9, 0), (11, 17, 0)),
                seg((12, 10, 0), (12, 16, 0)),
                seg((13, 9, 0), (13, 17, 0)),
                seg((14, 11, 0), (14, 14, 30)),
            ]
        );
    }

    #[test]
    fn direction_is_forward() {
        let schedule = builder().build().unwrap();

        assert_eq!(
            schedule.periods().after(utc_day(2006, 1, 1)).direction(),
            Direction::Forward
        );
    }

    #[test]
    fn origin_outside_a_period_yields_a_full_period_first() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 1))[0],
            seg((2, 9, 0), (2, 17, 0))
        );
    }

    #[test]
    fn origin_inside_a_period_yields_a_partial_period_first() {
        assert_eq!(
            periods(builder(), utc(2006, 1, 2, 12, 0, 0))[0],
            seg((2, 12, 0), (2, 17, 0))
        );
    }

    #[test]
    fn break_overlapping_the_beginning_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 2), [("08:00", "10:00")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(periods[0], seg((2, 10, 0), (2, 17, 0)));
    }

    #[test]
    fn break_overlapping_the_end_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 2), [("16:00", "18:00")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(periods[0], seg((2, 9, 0), (2, 16, 0)));
    }

    #[test]
    fn break_overlapping_an_entire_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 2), [("08:00", "18:00")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(periods[0], seg((3, 10, 0), (3, 16, 0)));
    }

    #[test]
    fn break_in_the_middle_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 2), [("13:30", "15:30")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(
            periods[..2],
            [seg((2, 9, 0), (2, 13, 30)), seg((2, 15, 30), (2, 17, 0))]
        );
    }

    #[test]
    fn multiple_breaks_in_the_middle_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 2), [("10:00", "11:30"), ("13:00", "14:00")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(
            periods[..3],
            [
                seg((2, 9, 0), (2, 10, 0)),
                seg((2, 11, 30), (2, 13, 0)),
                seg((2, 14, 0), (2, 17, 0)),
            ]
        );
    }

    #[test]
    fn break_overlapping_multiple_periods() {
        let periods = periods(
            builder()
                .set_hours(Default::default())
                .hours(DayOfWeek::Mon, [("17:00", "19:00"), ("20:00", "22:00")])
                .breaks(date(2006, 1, 2), [("18:00", "21:00")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(
            periods[..2],
            [seg((2, 17, 0), (2, 18, 0)), seg((2, 21, 0), (2, 22, 0))]
        );
    }

    #[test]
    fn multiple_breaks_overlapping_multiple_periods() {
        let periods = periods(
            builder()
                .breaks(date(2006, 1, 2), [("08:00", "10:15"), ("11:30", "12:30")])
                .breaks(date(2006, 1, 3), [("12:00", "13:00"), ("14:25", "14:40")]),
            utc_day(2006, 1, 1),
        );

        assert_eq!(
            periods[..5],
            [
                seg((2, 10, 15), (2, 11, 30)),
                seg((2, 12, 30), (2, 17, 0)),
                seg((3, 10, 0), (3, 12, 0)),
                seg((3, 13, 0), (3, 14, 25)),
                seg((3, 14, 40), (3, 16, 0)),
            ]
        );
    }

    #[test]
    fn periods_on_holidays_are_skipped() {
        let periods = periods(builder(), utc_day(2006, 1, 14));

        assert_eq!(
            periods[..3],
            [
                seg((14, 11, 0), (14, 14, 30)),
                seg((17, 10, 0), (17, 16, 0)),
                seg((19, 10, 0), (19, 16, 0)),
            ]
        );
    }

    #[test]
    fn origin_near_the_beginning_of_the_week_includes_the_prior_weeks_interval() {
        let periods = periods(
            builder()
                .set_hours(Default::default())
                .hours(DayOfWeek::Sat, [("06:00", "18:00")])
                .time_zone("America/Los_Angeles"),
            in_zone("America/Los_Angeles", local(2006, 1, 7, 17, 0)),
        );

        assert_eq!(
            periods[0],
            segment(
                in_zone("America/Los_Angeles", local(2006, 1, 7, 17, 0)),
                in_zone("America/Los_Angeles", local(2006, 1, 7, 18, 0)),
            )
        );
    }

    #[test]
    fn empty_intervals_are_filtered_out() {
        // Sunday 02:30 to 03:15 falls entirely into the spring-forward gap.
        let periods = periods(
            builder()
                .set_hours(Default::default())
                .hours(DayOfWeek::Sun, [("02:30", "03:15")])
                .hours(DayOfWeek::Mon, [("09:00", "17:00")])
                .time_zone("America/Los_Angeles"),
            in_zone("America/Los_Angeles", local(2006, 4, 2, 0, 0)),
        );

        assert_eq!(
            periods[0],
            segment(
                in_zone("America/Los_Angeles", local(2006, 4, 3, 9, 0)),
                in_zone("America/Los_Angeles", local(2006, 4, 3, 17, 0)),
            )
        );
    }

    #[test]
    fn timeline_runs_forward_over_the_periods() {
        let timeline = builder()
            .build()
            .unwrap()
            .periods()
            .after(utc_day(2006, 1, 1))
            .timeline();

        assert_eq!(timeline.direction(), Direction::Forward);
        assert_eq!(
            timeline.until(utc_day(2006, 1, 4)).collect::<Vec<_>>(),
            [seg((2, 9, 0), (2, 17, 0)), seg((3, 10, 0), (3, 16, 0))]
        );
    }
}

mod before {
    use super::*;

    fn builder() -> Builder {
        spec_builder()
            .shifts(date(2006, 1, 4), [("09:00", "10:00")])
            .shifts(date(2006, 1, 5), [("08:00", "12:00")])
            .shifts(date(2006, 1, 31), [("06:00", "20:00")])
            .holidays([date(2006, 1, 16), date(2006, 1, 18)])
    }

    fn periods(builder: Builder, origin: Timestamp) -> Vec<TimeSegment> {
        builder
            .build()
            .unwrap()
            .periods()
            .before(origin)
            .take(12)
            .collect()
    }

    #[test]
    fn one_week_of_periods() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 8))[..6],
            [
                seg((7, 11, 0), (7, 14, 30)),
                seg((6, 9, 0), (6, 17, 0)),
                seg((5, 8, 0), (5, 12, 0)),
                seg((4, 9, 0), (4, 10, 0)),
                seg((3, 10, 0), (3, 16, 0)),
                seg((2, 9, 0), (2, 17, 0)),
            ]
        );
    }

    #[test]
    fn multiple_weeks_of_periods() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 15)),
            [
                seg((14, 11, 0), (14, 14, 30)),
                seg((13, 9, 0), (13, 17, 0)),
                seg((12, 10, 0), (12, 16, 0)),
                seg((11, 9, 0), (11, 17, 0)),
                seg((10, 10, 0), (10, 16, 0)),
                seg((9, 9, 0), (9, 17, 0)),
                seg((7, 11, 0), (7, 14, 30)),
                seg((6, 9, 0), (6, 17, 0)),
                seg((5, 8, 0), (5, 12, 0)),
                seg((4, 9, 0), (4, 10, 0)),
                seg((3, 10, 0), (3, 16, 0)),
                seg((2, 9, 0), (2, 17, 0)),
            ]
        );
    }

    #[test]
    fn origin_outside_a_period_yields_a_full_period_first() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 3))[0],
            seg((2, 9, 0), (2, 17, 0))
        );
    }

    #[test]
    fn origin_inside_a_period_yields_a_partial_period_first() {
        assert_eq!(
            periods(builder(), utc(2006, 1, 2, 12, 0, 0))[0],
            seg((2, 9, 0), (2, 12, 0))
        );
    }

    #[test]
    fn break_overlapping_the_beginning_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 7), [("14:00", "15:00")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(periods[0], seg((7, 11, 0), (7, 14, 0)));
    }

    #[test]
    fn break_overlapping_the_end_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 7), [("10:00", "12:00")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(periods[0], seg((7, 12, 0), (7, 14, 30)));
    }

    #[test]
    fn break_overlapping_an_entire_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 7), [("10:00", "16:00")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(periods[0], seg((6, 9, 0), (6, 17, 0)));
    }

    #[test]
    fn break_in_the_middle_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 7), [("12:00", "13:00")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(
            periods[..2],
            [seg((7, 13, 0), (7, 14, 30)), seg((7, 11, 0), (7, 12, 0))]
        );
    }

    #[test]
    fn multiple_breaks_in_the_middle_of_a_period() {
        let periods = periods(
            builder().breaks(date(2006, 1, 7), [("11:30", "12:00"), ("12:30", "13:00")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(
            periods[..3],
            [
                seg((7, 13, 0), (7, 14, 30)),
                seg((7, 12, 0), (7, 12, 30)),
                seg((7, 11, 0), (7, 11, 30)),
            ]
        );
    }

    #[test]
    fn break_overlapping_multiple_periods() {
        let periods = periods(
            builder()
                .set_hours(Default::default())
                .hours(DayOfWeek::Sat, [("17:00", "19:00"), ("20:00", "22:00")])
                .breaks(date(2006, 1, 7), [("18:00", "21:00")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(
            periods[..2],
            [seg((7, 21, 0), (7, 22, 0)), seg((7, 17, 0), (7, 18, 0))]
        );
    }

    #[test]
    fn multiple_breaks_overlapping_multiple_periods() {
        let periods = periods(
            builder()
                .breaks(date(2006, 1, 6), [("09:30", "10:15"), ("11:30", "12:30")])
                .breaks(date(2006, 1, 7), [("12:00", "13:00"), ("14:25", "14:40")]),
            utc_day(2006, 1, 8),
        );

        assert_eq!(
            periods[..5],
            [
                seg((7, 13, 0), (7, 14, 25)),
                seg((7, 11, 0), (7, 12, 0)),
                seg((6, 12, 30), (6, 17, 0)),
                seg((6, 10, 15), (6, 11, 30)),
                seg((6, 9, 0), (6, 9, 30)),
            ]
        );
    }

    #[test]
    fn periods_on_holidays_are_skipped() {
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 18))[..2],
            [
                seg((17, 10, 0), (17, 16, 0)),
                seg((14, 11, 0), (14, 14, 30))
            ]
        );
        assert_eq!(
            periods(builder(), utc_day(2006, 1, 20))[..3],
            [
                seg((19, 10, 0), (19, 16, 0)),
                seg((17, 10, 0), (17, 16, 0)),
                seg((14, 11, 0), (14, 14, 30)),
            ]
        );
    }

    #[test]
    fn origin_near_the_end_of_the_week_includes_the_relevant_interval() {
        let periods = periods(
            builder()
                .set_hours(Default::default())
                .hours(DayOfWeek::Sun, [("06:00", "18:00")])
                .time_zone("Asia/Brunei"),
            in_zone("Asia/Brunei", local(2006, 1, 8, 7, 0)),
        );

        assert_eq!(
            periods[0],
            segment(
                in_zone("Asia/Brunei", local(2006, 1, 8, 6, 0)),
                in_zone("Asia/Brunei", local(2006, 1, 8, 7, 0)),
            )
        );
    }

    #[test]
    fn timeline_runs_backward_over_the_periods() {
        let timeline = builder()
            .build()
            .unwrap()
            .periods()
            .before(utc_day(2006, 1, 4))
            .timeline();

        assert_eq!(timeline.direction(), Direction::Backward);
        assert_eq!(
            timeline.until(utc_day(2006, 1, 1)).collect::<Vec<_>>(),
            [seg((3, 10, 0), (3, 16, 0)), seg((2, 9, 0), (2, 17, 0))]
        );
    }
}

mod proxy {
    use super::*;

    fn schedule() -> biz::Schedule {
        spec_builder()
            .set_hours(Default::default())
            .hours(DayOfWeek::Mon, [("09:00", "17:00")])
            .hours(DayOfWeek::Tue, [("10:00", "16:00")])
            .hours(DayOfWeek::Wed, [("09:00", "17:00")])
            .hours(DayOfWeek::Thu, [("10:00", "12:00"), ("13:00", "17:00")])
            .hours(DayOfWeek::Fri, [("09:00", "17:00")])
            .hours(DayOfWeek::Sat, [("11:00", "14:30")])
            .build()
            .unwrap()
    }

    #[test]
    fn after_generates_periods_after_the_origin() {
        assert_eq!(
            schedule()
                .periods()
                .after(utc_day(2006, 1, 3))
                .take(2)
                .collect::<Vec<_>>(),
            [seg((3, 10, 0), (3, 16, 0)), seg((4, 9, 0), (4, 17, 0))]
        );
    }

    #[test]
    fn before_generates_periods_before_the_origin() {
        assert_eq!(
            schedule()
                .periods()
                .before(utc_day(2006, 1, 5))
                .take(2)
                .collect::<Vec<_>>(),
            [seg((4, 9, 0), (4, 17, 0)), seg((3, 10, 0), (3, 16, 0))]
        );
    }

    #[test]
    fn on_generates_the_periods_on_a_date() {
        assert_eq!(
            schedule()
                .periods()
                .on(date(2006, 1, 5))
                .collect::<Vec<_>>(),
            [seg((5, 10, 0), (5, 12, 0)), seg((5, 13, 0), (5, 17, 0))]
        );
    }

    #[test]
    fn on_uses_the_schedules_time_zone() {
        let schedule = spec_builder()
            .time_zone("America/Los_Angeles")
            .build()
            .unwrap();

        assert_eq!(
            schedule.periods().on(date(2006, 1, 2)).collect::<Vec<_>>(),
            [segment(
                in_zone("America/Los_Angeles", local(2006, 1, 2, 9, 0)),
                in_zone("America/Los_Angeles", local(2006, 1, 2, 17, 0)),
            )]
        );
    }
}
