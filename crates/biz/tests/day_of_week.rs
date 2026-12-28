mod common;

use biz::DayOfWeek::{self, *};
use common::*;
use jiff::civil::Weekday;

#[test]
fn all_lists_the_days_sunday_first() {
    assert_eq!(DayOfWeek::ALL.map(DayOfWeek::wday), [0, 1, 2, 3, 4, 5, 6]);
}

#[test]
fn from_wday_creates_the_day() {
    assert_eq!(DayOfWeek::from_wday(3), Some(Wed));
    assert_eq!(DayOfWeek::from_wday(7), None);
    assert_eq!(DayOfWeek::from_wday(-1), None);
}

#[test]
fn from_symbol_creates_the_day() {
    assert_eq!(DayOfWeek::from_symbol("wed"), Some(Wed));
    assert_eq!(DayOfWeek::from_symbol("caturday"), None);
}

#[test]
fn contains_covers_the_whole_day_including_both_boundaries() {
    assert!(Mon.contains(week_minute(1, 0, 0)));
    assert!(Mon.contains(week_minute(1, 12, 0)));
    assert!(Mon.contains(week_minute(2, 0, 0)));
    assert!(!Mon.contains(week_minute(3, 12, 0)));
}

#[test]
fn start_and_end_minute() {
    assert_eq!(Mon.start_minute(), week_minute(1, 0, 0));
    assert_eq!(Mon.end_minute(), week_minute(2, 0, 0));
}

#[test]
fn week_minute_from_day_minute() {
    assert_eq!(Mon.week_minute(day_minute(9, 30)), week_minute(1, 9, 30));
}

#[test]
fn day_minute_from_week_minute() {
    assert_eq!(Mon.day_minute(week_minute(2, 9, 30)), day_minute(9, 30));
    assert_eq!(Mon.day_minute(week_minute(2, 24, 0)), day_minute(24, 0));
}

#[test]
fn symbol_and_wday() {
    assert_eq!(Mon.symbol(), "mon");
    assert_eq!(Mon.to_string(), "mon");
    assert!(Mon.is_wday(1));
    assert!(!Mon.is_wday(2));
}

#[test]
fn compares_by_position_in_the_week() {
    assert!(Mon > Sun);
    assert!(Mon == Mon);
    assert!(Mon < Tue);
}

#[test]
fn converts_to_and_from_jiff_weekdays() {
    assert_eq!(DayOfWeek::from(Weekday::Sunday), Sun);
    assert_eq!(DayOfWeek::from(Weekday::Saturday), Sat);
    assert_eq!(Weekday::from(Wed), Weekday::Wednesday);
}
