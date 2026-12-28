mod common;

use biz::{Direction, Duration, TimeSegment, Timeline};
use common::*;

mod forward {
    use super::*;

    fn timeline() -> Timeline<impl Iterator<Item = TimeSegment>> {
        Timeline::forward(forward_periods())
    }

    #[test]
    fn direction() {
        assert_eq!(timeline().direction(), Direction::Forward);
        assert_eq!(
            Timeline::new(forward_periods(), Direction::Forward).direction(),
            Direction::Forward
        );
    }

    #[test]
    fn until_keeps_second_precision() {
        assert_eq!(
            timeline()
                .until(utc(2006, 1, 1, 0, 1, 0))
                .collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 1), utc(2006, 1, 1, 0, 1, 0))]
        );
    }

    #[test]
    fn until_a_terminus_before_the_first_period() {
        assert_eq!(
            timeline().until(utc_day(2005, 1, 1)).collect::<Vec<_>>(),
            []
        );
    }

    #[test]
    fn until_a_terminus_between_periods() {
        assert_eq!(
            timeline().until(utc_day(2007, 3, 1)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 2, 1)),
            ]
        );
    }

    #[test]
    fn until_a_terminus_at_the_beginning_of_a_period() {
        assert_eq!(
            timeline().until(utc_day(2008, 1, 1)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 2, 1)),
                segment(utc_day(2008, 1, 1), utc_day(2008, 1, 1)),
            ]
        );
    }

    #[test]
    fn until_a_terminus_at_the_beginning_of_the_first_period() {
        assert_eq!(
            timeline().until(utc_day(2006, 1, 1)).collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 1), utc_day(2006, 1, 1))]
        );
    }

    #[test]
    fn until_a_terminus_in_the_middle_of_a_period() {
        assert_eq!(
            timeline().until(utc_day(2007, 1, 15)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 1, 15)),
            ]
        );
    }

    #[test]
    fn until_a_terminus_at_the_end_of_a_period() {
        assert_eq!(
            timeline().until(utc_day(2007, 2, 1)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 2, 1)),
            ]
        );
    }

    #[test]
    fn for_duration_keeps_second_precision() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(2))
                .collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 1), utc(2006, 1, 1, 0, 0, 2))]
        );
    }

    #[test]
    fn for_a_negative_duration() {
        assert_eq!(
            timeline()
                .for_duration(Duration::new(-1))
                .collect::<Vec<_>>(),
            []
        );
    }

    #[test]
    fn for_a_zero_duration() {
        assert_eq!(
            timeline().for_duration(Duration::ZERO).collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 1), utc_day(2006, 1, 1))]
        );
    }

    #[test]
    fn for_a_duration_within_the_first_period() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(15, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 1), utc_day(2006, 1, 16))]
        );
    }

    #[test]
    fn for_the_length_of_the_first_period() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(31, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 1, 1)),
            ]
        );
    }

    #[test]
    fn for_a_duration_of_full_periods() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(62, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 2, 1)),
                segment(utc_day(2008, 1, 1), utc_day(2008, 1, 1)),
            ]
        );
    }

    #[test]
    fn for_a_duration_ending_in_the_middle_of_a_period() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(46, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2007, 1, 1), utc_day(2007, 1, 16)),
            ]
        );
    }
}

mod backward {
    use super::*;

    fn timeline() -> Timeline<impl Iterator<Item = TimeSegment>> {
        Timeline::backward(backward_periods())
    }

    #[test]
    fn direction() {
        assert_eq!(timeline().direction(), Direction::Backward);
    }

    #[test]
    fn until_keeps_second_precision() {
        assert_eq!(
            timeline()
                .until(utc(2006, 1, 1, 0, 1, 0))
                .collect::<Vec<_>>(),
            [segment(utc(2006, 1, 1, 0, 1, 0), utc_day(2006, 2, 1))]
        );
    }

    #[test]
    fn until_a_terminus_after_the_first_period() {
        assert_eq!(
            timeline().until(utc_day(2007, 1, 1)).collect::<Vec<_>>(),
            []
        );
    }

    #[test]
    fn until_a_terminus_between_periods() {
        assert_eq!(
            timeline().until(utc_day(2004, 3, 1)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2005, 1, 1), utc_day(2005, 2, 1)),
            ]
        );
    }

    #[test]
    fn until_a_terminus_at_the_end_of_a_period() {
        assert_eq!(
            timeline().until(utc_day(2004, 2, 1)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2005, 1, 1), utc_day(2005, 2, 1)),
            ]
        );
    }

    #[test]
    fn until_a_terminus_at_the_end_of_the_first_period() {
        assert_eq!(
            timeline().until(utc_day(2006, 2, 1)).collect::<Vec<_>>(),
            []
        );
    }

    #[test]
    fn until_a_terminus_in_the_middle_of_a_period() {
        assert_eq!(
            timeline().until(utc_day(2005, 1, 15)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2005, 1, 15), utc_day(2005, 2, 1)),
            ]
        );
    }

    #[test]
    fn until_a_terminus_at_the_beginning_of_a_period() {
        assert_eq!(
            timeline().until(utc_day(2005, 1, 1)).collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2005, 1, 1), utc_day(2005, 2, 1)),
            ]
        );
    }

    #[test]
    fn for_duration_keeps_second_precision() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(2))
                .collect::<Vec<_>>(),
            [segment(utc(2006, 1, 31, 23, 59, 58), utc_day(2006, 2, 1))]
        );
    }

    #[test]
    fn for_a_negative_duration() {
        assert_eq!(
            timeline()
                .for_duration(Duration::new(-1))
                .collect::<Vec<_>>(),
            []
        );
    }

    #[test]
    fn for_a_zero_duration() {
        assert_eq!(
            timeline().for_duration(Duration::ZERO).collect::<Vec<_>>(),
            [segment(utc_day(2006, 2, 1), utc_day(2006, 2, 1))]
        );
    }

    #[test]
    fn for_a_duration_within_the_first_period() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(15, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 17), utc_day(2006, 2, 1))]
        );
    }

    #[test]
    fn for_the_length_of_the_first_period() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(31, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1))]
        );
    }

    #[test]
    fn for_a_duration_of_full_periods() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(62, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2005, 1, 1), utc_day(2005, 2, 1)),
            ]
        );
    }

    #[test]
    fn for_a_duration_ending_in_the_middle_of_a_period() {
        assert_eq!(
            timeline()
                .for_duration(Duration::seconds(in_seconds(46, 0, 0, 0)))
                .collect::<Vec<_>>(),
            [
                segment(utc_day(2006, 1, 1), utc_day(2006, 2, 1)),
                segment(utc_day(2005, 1, 17), utc_day(2005, 2, 1)),
            ]
        );
    }
}

mod proxy {
    use super::*;

    #[test]
    fn forward_generates_a_forward_moving_timeline() {
        let periods = vec![
            segment(utc(2006, 1, 2, 9, 0, 0), utc(2006, 1, 2, 17, 0, 0)),
            segment(utc(2006, 1, 3, 10, 0, 0), utc(2006, 1, 3, 16, 0, 0)),
            segment(utc(2006, 1, 4, 9, 0, 0), utc(2006, 1, 4, 17, 0, 0)),
        ];

        assert_eq!(
            Timeline::forward(periods.clone().into_iter())
                .until(utc_day(2006, 1, 4))
                .collect::<Vec<_>>(),
            periods[..2]
        );
    }

    #[test]
    fn backward_generates_a_backward_moving_timeline() {
        let periods = vec![
            segment(utc(2006, 1, 4, 9, 0, 0), utc(2006, 1, 4, 17, 0, 0)),
            segment(utc(2006, 1, 3, 10, 0, 0), utc(2006, 1, 3, 16, 0, 0)),
            segment(utc(2006, 1, 2, 9, 0, 0), utc(2006, 1, 2, 17, 0, 0)),
        ];

        assert_eq!(
            Timeline::backward(periods.clone().into_iter())
                .until(utc_day(2006, 1, 3))
                .collect::<Vec<_>>(),
            periods[..2]
        );
    }
}
