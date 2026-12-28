mod common;

use biz::{
    DayTime,
    date::{EPOCH, epoch, for_dst, from_day},
};
use common::*;
use jiff::civil::date;

#[test]
fn epoch_is_the_first_of_2006() {
    assert_eq!(epoch(), date(2006, 1, 1));
    assert_eq!(EPOCH, date(2006, 1, 1));
}

#[test]
fn from_day_counts_from_the_epoch() {
    assert_eq!(from_day(960), date(2008, 8, 18));
    assert_eq!(from_day(-1), date(2005, 12, 31));
}

#[test]
fn for_dst_moves_to_the_next_date_within_an_hour_of_endnight() {
    let day = date(2006, 1, 1);

    assert_eq!(for_dst(day, DayTime::MIDNIGHT), day);
    assert_eq!(
        for_dst(day, DayTime::new(day_second(12, 0, 0)).unwrap()),
        day
    );
    assert_eq!(
        for_dst(day, DayTime::new(day_second(23, 0, 0)).unwrap()),
        date(2006, 1, 2)
    );
    assert_eq!(for_dst(day, DayTime::ENDNIGHT), date(2006, 1, 2));
}
