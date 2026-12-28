//! The workloads of the Ruby benchmark script, timed on the pure crate.
//!
//! Run with `cargo run --release --example bench`.

use std::time::Instant;

use biz::{
    DayOfWeek::*,
    Schedule, Unit,
    jiff::{
        Timestamp,
        civil::{Date, date},
    },
};

fn holidays() -> Vec<Date> {
    let mut dates: Vec<Date> = (1..=24i32)
        .map(|n| date(2026, ((n % 12) + 1) as i8, ((n * 7 % 28) + 1) as i8))
        .collect();
    dates.dedup();
    dates
}

fn build() -> Schedule {
    Schedule::builder()
        .hours(Mon, [("09:00", "18:00")])
        .hours(Tue, [("09:00", "18:00")])
        .hours(Wed, [("09:00", "18:00")])
        .hours(Thu, [("09:00", "18:00")])
        .hours(Fri, [("09:00", "12:00"), ("13:00", "18:00")])
        .holidays(holidays())
        .breaks(date(2026, 10, 19), [("10:00", "10:30")])
        .breaks(date(2026, 10, 20), [("15:00", "16:00")])
        .time_zone("Europe/Berlin")
        .build()
        .unwrap()
}

fn timed(name: &str, run: impl FnOnce() -> u64) {
    let started = Instant::now();
    let checksum = run();
    let elapsed = started.elapsed();

    println!(
        "  {name:<34} {:8.1} ms   (checksum {checksum})",
        elapsed.as_secs_f64() * 1000.0
    );
}

fn main() {
    let schedule = build();
    let start: Timestamp = "2026-10-19T08:30:00Z".parse().unwrap();
    let spans: Vec<u64> = (0..2_000u64).map(|i| (i * 37) % 6_000 + 1).collect();
    let minutes = |i: i64| {
        start
            .checked_add(jiff::SignedDuration::from_secs(i * 60))
            .unwrap()
    };

    println!("IMPL=rust biz crate");

    timed("build schedule x200", || {
        (0..200).map(|_| build().intervals().len() as u64).sum()
    });
    timed("time(n, :minutes).after x2000", || {
        spans
            .iter()
            .map(|span| {
                schedule.time(*span, Unit::Minutes).after(start).as_second() as u64 & 0xffff
            })
            .sum()
    });
    timed("time(n, :minutes).before x2000", || {
        spans
            .iter()
            .map(|span| {
                schedule
                    .time(*span, Unit::Minutes)
                    .before(start)
                    .as_second() as u64
                    & 0xffff
            })
            .sum()
    });
    timed("within(t, t+7d) x2000", || {
        (0..2_000)
            .map(|i| {
                schedule
                    .within(minutes(i), minutes(7 * 24 * 60 + i))
                    .in_minutes() as u64
            })
            .sum()
    });
    timed("in_hours? x2000", || {
        (0..2_000)
            .map(|i| u64::from(schedule.in_hours(minutes(i * 10))))
            .sum()
    });
    timed("time(2, :days).after x2000", || {
        (0..2_000)
            .map(|i| {
                schedule
                    .time(2, Unit::Days)
                    .after(minutes(i * 10))
                    .as_second() as u64
                    & 0xffff
            })
            .sum()
    });
}
