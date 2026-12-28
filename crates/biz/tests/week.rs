mod common;

use biz::Week;
use common::*;
use jiff::{civil::date, tz::TimeZone};

#[test]
fn from_date_counts_weeks_since_the_epoch() {
    assert_eq!(Week::from_date(date(2006, 1, 10)), Week::new(1));
    assert_eq!(Week::from_date(date(2006, 1, 1)), Week::new(0));
    assert_eq!(Week::from_date(date(2005, 12, 31)), Week::new(-1));
}

#[test]
fn from_zoned_uses_the_local_date() {
    let zoned = local(2006, 1, 10, 0, 0)
        .to_zoned(TimeZone::get("America/Los_Angeles").unwrap())
        .unwrap();

    assert_eq!(Week::from_zoned(&zoned), Week::new(1));
}

#[test]
fn start_date_is_the_sunday_starting_the_week() {
    assert_eq!(Week::new(2).start_date(), date(2006, 1, 15));
    assert_eq!(Week::new(2).week(), 2);
}

#[test]
fn succ_and_pred() {
    assert_eq!(Week::new(2).succ(), Week::new(3));
    assert_eq!(Week::new(2).pred(), Week::new(1));
}

#[test]
fn downto_and_upto_include_both_ends() {
    assert_eq!(
        Week::new(2).downto(Week::new(0)).collect::<Vec<_>>(),
        [Week::new(2), Week::new(1), Week::new(0)]
    );
    assert_eq!(
        Week::new(0).upto(Week::new(2)).collect::<Vec<_>>(),
        [Week::new(0), Week::new(1), Week::new(2)]
    );
}

#[test]
fn adds_weeks() {
    assert_eq!(Week::new(1) + Week::new(2), Week::new(3));
}

#[test]
fn compares_by_number() {
    assert!(Week::new(2) > Week::new(1));
    assert!(Week::new(2) == Week::new(2));
    assert!(Week::new(2) < Week::new(3));
}
