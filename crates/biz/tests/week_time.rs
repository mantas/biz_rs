mod common;

use biz::{DayOfWeek, DayTime, WeekTime, WeekTimeKind, time};
use common::*;

#[test]
fn from_datetime_creates_a_start_time_at_minute_precision() {
    let week_time =
        WeekTime::from_datetime(local(2006, 1, 9, 9, 30).with().second(45).build().unwrap());

    assert_eq!(week_time, WeekTime::start(week_minute(1, 9, 30)));
    assert_eq!(week_time.kind(), WeekTimeKind::Start);
}

#[test]
fn start_end_and_build() {
    let first = DayOfWeek::ALL[0];

    assert_eq!(WeekTime::start(first.start_minute()).timestamp(), "00:00");
    assert_eq!(WeekTime::end(first.end_minute()).timestamp(), "24:00");
    assert_eq!(WeekTime::build(first.start_minute()).timestamp(), "00:00");
    assert_eq!(
        WeekTime::build(first.start_minute()).kind(),
        WeekTimeKind::Start
    );
}

#[test]
fn compares_by_minute_regardless_of_kind() {
    let week_time = WeekTime::start(week_minute(0, 9, 30));

    assert!(week_time > WeekTime::start(week_minute(0, 9, 29)));
    assert!(week_time == WeekTime::start(week_minute(0, 9, 30)));
    assert!(week_time < WeekTime::start(week_minute(0, 9, 31)));
    assert!(week_time == WeekTime::end(week_minute(0, 9, 30)));
    assert_eq!(week_time.week_minute(), week_minute(0, 9, 30));
}

mod start {
    use super::*;

    #[test]
    fn wday() {
        assert_eq!(WeekTime::start(week_minute(0, 12, 0)).wday(), 0);
        assert_eq!(WeekTime::start(week_minute(1, 0, 0)).wday(), 1);
        assert_eq!(WeekTime::start(week_minute(7, 0, 0)).wday(), 0);
    }

    #[test]
    fn wday_symbol() {
        assert_eq!(WeekTime::start(week_minute(0, 12, 0)).wday_symbol(), "sun");
        assert_eq!(WeekTime::start(week_minute(1, 0, 0)).wday_symbol(), "mon");
    }

    #[test]
    fn components() {
        let week_time = WeekTime::start(week_minute(0, 9, 30));

        assert_eq!(
            week_time.day_time(),
            DayTime::new(day_second(9, 30, 0)).unwrap()
        );
        assert_eq!(week_time.day_minute(), day_minute(9, 30));
        assert_eq!(week_time.day_second(), day_second(9, 30, 0));
        assert_eq!(week_time.hour(), 9);
        assert_eq!(week_time.minute(), 30);
        assert_eq!(week_time.second(), 0);
        assert_eq!(week_time.timestamp(), "09:30");
    }

    #[test]
    fn on_a_day_boundary() {
        let week_time = WeekTime::start(DayOfWeek::ALL[0].start_minute());

        assert_eq!(week_time.day_time(), DayTime::new(0).unwrap());
        assert_eq!(week_time.day_minute(), 0);
        assert_eq!(week_time.hour(), 0);
        assert_eq!(week_time.minute(), 0);
        assert_eq!(week_time.timestamp(), "00:00");
    }
}

mod end {
    use super::*;

    #[test]
    fn wday() {
        assert_eq!(WeekTime::end(week_minute(0, 12, 0)).wday(), 0);
        assert_eq!(WeekTime::end(week_minute(1, 0, 0)).wday(), 0);
        assert_eq!(WeekTime::end(week_minute(7, 0, 0)).wday(), 6);
    }

    #[test]
    fn wday_symbol() {
        assert_eq!(WeekTime::end(week_minute(0, 12, 0)).wday_symbol(), "sun");
        assert_eq!(WeekTime::end(week_minute(1, 0, 0)).wday_symbol(), "sun");
    }

    #[test]
    fn components() {
        let week_time = WeekTime::end(week_minute(0, 9, 30));

        assert_eq!(
            week_time.day_time(),
            DayTime::new(day_second(9, 30, 0)).unwrap()
        );
        assert_eq!(week_time.day_minute(), day_minute(9, 30));
        assert_eq!(week_time.day_second(), day_second(9, 30, 0));
        assert_eq!(week_time.hour(), 9);
        assert_eq!(week_time.minute(), 30);
        assert_eq!(week_time.timestamp(), "09:30");
    }

    #[test]
    fn on_a_day_boundary() {
        let week_time = WeekTime::end(DayOfWeek::ALL[0].end_minute());

        assert_eq!(
            week_time.day_time(),
            DayTime::new(time::DAY_SECONDS).unwrap()
        );
        assert_eq!(week_time.day_minute(), time::DAY_MINUTES);
        assert_eq!(week_time.hour(), 24);
        assert_eq!(week_time.minute(), 0);
        assert_eq!(week_time.timestamp(), "24:00");
    }
}
