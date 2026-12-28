mod common;

use biz::{DayTime, Week, WeekTime, Zone, time};
use common::*;
use jiff::{
    Timestamp,
    civil::date,
    tz::{TimeZone, offset},
};

fn los_angeles() -> Zone {
    Zone::new(TimeZone::get("America/Los_Angeles").unwrap())
}

#[test]
fn constants() {
    assert_eq!(time::MINUTE_SECONDS, 60);
    assert_eq!(time::HOUR_MINUTES, 60);
    assert_eq!(time::DAY_HOURS, 24);
    assert_eq!(time::WEEK_DAYS, 7);
    assert_eq!(
        time::HOUR_SECONDS,
        time::HOUR_MINUTES * time::MINUTE_SECONDS
    );
    assert_eq!(time::DAY_SECONDS, time::DAY_MINUTES * time::MINUTE_SECONDS);
    assert_eq!(time::DAY_MINUTES, time::DAY_HOURS * time::HOUR_MINUTES);
    assert_eq!(time::WEEK_MINUTES, time::WEEK_DAYS * time::DAY_MINUTES);
    assert_eq!(time::BIG_BANG, Timestamp::MIN);
    assert_eq!(time::HEAT_DEATH, Timestamp::MAX);
}

#[test]
fn local_returns_the_same_instant_in_the_zone() {
    let provided = utc(2006, 1, 1, 12, 30, 15);
    let local = los_angeles().local(provided);

    assert_eq!(local.timestamp(), provided);
    assert_eq!(local.offset(), offset(-8));
    assert_eq!(
        los_angeles().time_zone(),
        &TimeZone::get("America/Los_Angeles").unwrap()
    );
}

#[test]
fn on_date_converts_a_normal_time() {
    assert_eq!(
        los_angeles().on_date(
            date(2006, 1, 4),
            DayTime::new(day_second(12, 30, 9)).unwrap()
        ),
        in_zone("America/Los_Angeles", date(2006, 1, 4).at(12, 30, 9, 0))
    );
}

#[test]
fn on_date_moves_a_spring_forward_time_an_hour_later() {
    assert_eq!(
        los_angeles().on_date(
            date(2014, 3, 9),
            DayTime::new(day_second(2, 30, 0)).unwrap()
        ),
        in_zone("America/Los_Angeles", local(2014, 3, 9, 3, 30))
    );
}

#[test]
fn on_date_moves_a_spring_forward_endnight_an_hour_later() {
    let sao_paulo = Zone::new(TimeZone::get("America/Sao_Paulo").unwrap());

    assert_eq!(
        sao_paulo.on_date(date(2015, 10, 17), DayTime::ENDNIGHT),
        in_zone("America/Sao_Paulo", local(2015, 10, 18, 1, 0))
    );
}

#[test]
fn on_date_picks_the_dst_occurrence_of_an_ambiguous_time() {
    // 01:30 PDT, an hour before 01:30 PST.
    assert_eq!(
        los_angeles().on_date(
            date(2014, 11, 2),
            DayTime::new(day_second(1, 30, 0)).unwrap()
        ),
        utc(2014, 11, 2, 8, 30, 0)
    );
}

#[test]
fn on_date_picks_the_earlier_occurrence_of_a_repeated_time_regardless_of_dst_flags() {
    // Morocco falls back from +01 to +00 for Ramadan. Depending on the form
    // the zone data was compiled from, either period may carry the daylight
    // saving flag; the result must not depend on that. Find such a fold in
    // the installed zone data rather than hard-coding a date.
    let time_zone = TimeZone::get("Africa/Casablanca").unwrap();
    let zone = Zone::new(time_zone.clone());

    let fold = time_zone
        .following(utc_day(2024, 1, 1))
        .take(8)
        .find(|transition| {
            let before = time_zone.to_offset(shift(transition.timestamp(), -1));
            before.seconds() > transition.offset().seconds()
        });

    let Some(fold) = fold else {
        eprintln!("no Africa/Casablanca fold found in the zone data; skipping");
        return;
    };

    let repeated = i64::from(
        time_zone.to_offset(shift(fold.timestamp(), -1)).seconds() - fold.offset().seconds(),
    );
    let local = fold.timestamp().to_zoned(time_zone.clone()).datetime();
    let day_time = DayTime::from_time(
        local
            .time()
            .checked_add(jiff::SignedDuration::from_secs(repeated / 2))
            .unwrap(),
    );

    let later = shift(fold.timestamp(), repeated / 2);
    let earlier = shift(later, -repeated);

    assert_eq!(zone.on_date(local.date(), day_time), earlier);
}

#[test]
fn on_date_clamps_to_the_ends_of_time() {
    assert_eq!(
        los_angeles().on_date(jiff::civil::Date::MAX, DayTime::ENDNIGHT),
        time::HEAT_DEATH
    );
    assert_eq!(
        los_angeles().on_date(jiff::civil::Date::MIN, DayTime::MIDNIGHT),
        time::BIG_BANG
    );
}

#[test]
fn during_week_returns_the_target_time() {
    assert_eq!(
        los_angeles().during_week(Week::new(1), WeekTime::build(week_minute(0, 1, 5))),
        in_zone("America/Los_Angeles", local(2006, 1, 8, 1, 5))
    );
}

#[test]
fn during_week_moves_a_spring_forward_time_an_hour_later() {
    assert_eq!(
        los_angeles().during_week(Week::new(427), WeekTime::build(week_minute(0, 2, 30))),
        in_zone("America/Los_Angeles", local(2014, 3, 9, 3, 30))
    );
}

#[test]
fn during_week_picks_the_dst_occurrence_of_an_ambiguous_time() {
    assert_eq!(
        los_angeles().during_week(Week::new(461), WeekTime::build(week_minute(0, 1, 30))),
        utc(2014, 11, 2, 8, 30, 0)
    );
}
