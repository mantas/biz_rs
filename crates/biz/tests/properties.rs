//! Invariants that hold for every schedule, checked on generated inputs.

mod common;

use biz::{Builder, DayOfWeek, DayTime, Duration, Schedule, TimeSegment, Unit, time};
use common::*;
use jiff::{Timestamp, civil::Date};
use proptest::prelude::*;

const ZONES: [&str; 12] = [
    "Etc/UTC",
    "America/Los_Angeles",
    "America/New_York",
    "America/Sao_Paulo",
    "Europe/Berlin",
    "Europe/Dublin",
    "Africa/Casablanca",
    "Asia/Kolkata",
    "Asia/Kathmandu",
    "Australia/Lord_Howe",
    "Pacific/Chatham",
    "Antarctica/Troll",
];

/// Zones on both sides of UTC without a clock change between 2005 and 2035,
/// where no local time is skipped or repeated.
const STEADY_ZONES: [&str; 7] = [
    "Etc/UTC",
    "America/Phoenix",
    "Pacific/Honolulu",
    "Asia/Kolkata",
    "Asia/Kathmandu",
    "Asia/Tokyo",
    "Pacific/Kiritimati",
];

/// Instants between 2005 and 2035, on whole seconds.
fn arb_timestamp() -> impl Strategy<Value = Timestamp> {
    (1_104_537_600i64..2_082_758_400).prop_map(|second| Timestamp::from_second(second).unwrap())
}

/// An instant within thirty days of another, so that walks stay short.
fn arb_nearby(origin: Timestamp) -> impl Strategy<Value = Timestamp> {
    (-30 * time::DAY_SECONDS..=30 * time::DAY_SECONDS).prop_map(move |offset| shift(origin, offset))
}

fn arb_span() -> impl Strategy<Value = (Timestamp, Timestamp)> {
    arb_timestamp().prop_flat_map(|origin| (Just(origin), arb_nearby(origin)))
}

fn arb_date() -> impl Strategy<Value = Date> {
    arb_timestamp().prop_map(|timestamp| timestamp.to_zoned(jiff::tz::TimeZone::UTC).date())
}

/// One to three non-empty, non-overlapping `HH:MM` intervals within a day.
fn arb_intervals() -> impl Strategy<Value = Vec<(String, String)>> {
    proptest::collection::btree_set(0i64..=1440, 2..=6).prop_map(|marks| {
        let marks: Vec<i64> = marks.into_iter().collect();
        marks
            .chunks_exact(2)
            .map(|pair| (stamp(pair[0]), stamp(pair[1])))
            .collect()
    })
}

fn stamp(minute: i64) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Hours on distinct dates, so that the intervals of a date never overlap.
fn arb_date_hours(
    count: std::ops::RangeInclusive<usize>,
) -> impl Strategy<Value = Vec<(Date, Vec<(String, String)>)>> {
    proptest::collection::btree_map(arb_date(), arb_intervals(), count)
        .prop_map(|date_hours| date_hours.into_iter().collect())
}

fn arb_builder(with_shifts: bool) -> impl Strategy<Value = Builder> {
    arb_builder_in(&ZONES, if with_shifts { 0..=3 } else { 0..=0 })
}

fn arb_builder_in(
    zones: &'static [&'static str],
    shifts: std::ops::RangeInclusive<usize>,
) -> impl Strategy<Value = Builder> {
    let days = proptest::collection::btree_set(0i64..7, 1..=7);
    let hours = days.prop_flat_map(|days| {
        proptest::collection::vec(arb_intervals(), days.len()).prop_map(move |intervals| {
            days.iter()
                .map(|day| DayOfWeek::from_wday(*day).unwrap())
                .zip(intervals)
                .collect::<Vec<_>>()
        })
    });

    (
        hours,
        arb_date_hours(shifts),
        arb_date_hours(0..=3),
        proptest::collection::vec(arb_date(), 0..=5),
        proptest::sample::select(zones),
    )
        .prop_map(|(hours, shifts, breaks, holidays, zone)| {
            let mut builder = Schedule::builder().time_zone(zone).holidays(holidays);
            for (day, intervals) in hours {
                builder = builder.hours(day, intervals);
            }
            for (date, intervals) in shifts {
                builder = builder.shifts(date, intervals);
            }
            for (date, intervals) in breaks {
                builder = builder.breaks(date, intervals);
            }
            builder
        })
}

fn arb_schedule(with_shifts: bool) -> impl Strategy<Value = Schedule> {
    arb_builder(with_shifts)
        .prop_map(|builder| builder.build().expect("generated configurations are valid"))
}

/// A schedule with at least one shift, and an instant within three days of
/// the start of one of its shifts.
fn arb_shifted(zones: &'static [&'static str]) -> impl Strategy<Value = (Schedule, Timestamp)> {
    (
        arb_builder_in(zones, 1..=3),
        any::<proptest::sample::Index>(),
        -3 * time::DAY_SECONDS..=3 * time::DAY_SECONDS,
    )
        .prop_map(|(builder, index, offset)| {
            let schedule = builder.build().expect("generated configurations are valid");
            let origin = shift(index.get(schedule.shifts()).start_time(), offset);

            (schedule, origin)
        })
}

/// Twelve periods either side of an instant.
fn periods_around(schedule: &Schedule, origin: Timestamp) -> [Vec<TimeSegment>; 2] {
    [
        schedule.periods().after(origin).take(12).collect(),
        schedule.periods().before(origin).take(12).collect(),
    ]
}

fn arb_unit() -> impl Strategy<Value = Unit> {
    proptest::sample::select(vec![Unit::Seconds, Unit::Minutes, Unit::Hours])
}

fn sorted_pair(a: Timestamp, b: Timestamp) -> (Timestamp, Timestamp) {
    if a <= b { (a, b) } else { (b, a) }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn periods_after_are_bounded_and_ordered(schedule in arb_schedule(true), origin in arb_timestamp()) {
        let periods: Vec<TimeSegment> = schedule.periods().after(origin).take(6).collect();

        for period in &periods {
            prop_assert!(period.start_time() >= origin, "{period:?} starts before the origin");
            prop_assert!(!period.is_disjoint(), "{period:?} is disjoint");
        }
        for pair in periods.windows(2) {
            prop_assert!(pair[0].start_time() <= pair[1].start_time(), "{:?} precedes {:?}", pair[1], pair[0]);
        }
    }

    #[test]
    fn periods_before_are_bounded_and_ordered(schedule in arb_schedule(true), origin in arb_timestamp()) {
        let periods: Vec<TimeSegment> = schedule.periods().before(origin).take(6).collect();

        for period in &periods {
            prop_assert!(period.end_time() <= origin, "{period:?} ends after the origin");
            prop_assert!(!period.is_disjoint(), "{period:?} is disjoint");
        }
        for pair in periods.windows(2) {
            prop_assert!(pair[0].end_time() >= pair[1].end_time(), "{:?} follows {:?}", pair[1], pair[0]);
        }
    }

    #[test]
    fn periods_without_shifts_never_overlap(schedule in arb_schedule(false), origin in arb_timestamp()) {
        let periods: Vec<TimeSegment> = schedule.periods().after(origin).take(8).collect();

        for pair in periods.windows(2) {
            prop_assert!(pair[0].end_time() <= pair[1].start_time(), "{:?} overlaps {:?}", pair[0], pair[1]);
        }
    }

    #[test]
    fn periods_around_shifts_never_overlap((schedule, origin) in arb_shifted(&STEADY_ZONES)) {
        let [after, before] = periods_around(&schedule, origin);

        for pair in after.windows(2) {
            prop_assert!(pair[0].end_time() <= pair[1].start_time(), "{:?} overlaps {:?}", pair[0], pair[1]);
        }
        for pair in before.windows(2) {
            prop_assert!(pair[1].end_time() <= pair[0].start_time(), "{:?} overlaps {:?}", pair[1], pair[0]);
        }
    }

    #[test]
    fn periods_on_the_date_of_a_shift_lie_within_a_shift((schedule, origin) in arb_shifted(&ZONES)) {
        let shifts = schedule.shifts();

        for period in periods_around(&schedule, origin).iter().flatten() {
            if shifts.iter().any(|shift| shift.date() == period.date()) {
                prop_assert!(
                    shifts.iter().any(|shift| shift.start_time() <= period.start_time() && period.end_time() <= shift.end_time()),
                    "{period:?} starts on the date of a shift and is not part of one"
                );
            }
        }
    }

    #[test]
    fn periods_carry_the_date_they_start_on_in_the_schedules_time_zone((schedule, origin) in arb_shifted(&ZONES)) {
        for period in periods_around(&schedule, origin).iter().flatten() {
            prop_assert_eq!(period.time_zone(), Some(schedule.time_zone()));
            prop_assert_eq!(period.date(), schedule.in_zone().local(period.start_time()).date());
        }
    }

    #[test]
    fn within_around_shifts_never_exceeds_the_elapsed_time((schedule, a) in arb_shifted(&STEADY_ZONES), length in 0..=3 * time::DAY_SECONDS) {
        let b = shift(a, length);

        prop_assert!(schedule.within(a, b) <= Duration::new(length));
    }

    #[test]
    fn periods_on_a_date_stay_within_the_date(schedule in arb_schedule(true), date in arb_date()) {
        let zone = schedule.in_zone();
        let midnight = zone.on_date(date, DayTime::MIDNIGHT);
        let endnight = zone.on_date(date, DayTime::ENDNIGHT);

        for period in schedule.periods().on(date) {
            prop_assert!(period.start_time() >= midnight, "{period:?} starts before {date}");
            prop_assert!(period.end_time() <= endnight, "{period:?} ends after {date}");
        }
    }

    #[test]
    fn within_is_additive_and_zero_backwards(schedule in arb_schedule(true), (a, b) in arb_span(), offset in -30 * time::DAY_SECONDS..=30 * time::DAY_SECONDS) {
        let mut points = [a, b, shift(a, offset)];
        points.sort();
        let [a, b, c] = points;

        prop_assert_eq!(schedule.within(a, b) + schedule.within(b, c), schedule.within(a, c));
        prop_assert_eq!(schedule.within(b, a), Duration::ZERO);
    }

    #[test]
    fn within_never_exceeds_the_elapsed_time(schedule in arb_schedule(false), (a, b) in arb_span()) {
        let (a, b) = sorted_pair(a, b);
        let elapsed = Duration::new(b.duration_since(a).as_secs());

        prop_assert!(schedule.within(a, b) <= elapsed);
    }

    #[test]
    fn zero_business_time_brackets_the_origin(schedule in arb_schedule(true), origin in arb_timestamp(), unit in arb_unit()) {
        prop_assert!(schedule.time(0, unit).after(origin) >= origin);
        prop_assert!(schedule.time(0, unit).before(origin) <= origin);
    }

    #[test]
    fn more_business_time_moves_further(schedule in arb_schedule(true), origin in arb_timestamp(), unit in arb_unit(), n in 0u64..240, extra in 1u64..240) {
        prop_assert!(schedule.time(n + extra, unit).after(origin) >= schedule.time(n, unit).after(origin));
        prop_assert!(schedule.time(n + extra, unit).before(origin) <= schedule.time(n, unit).before(origin));
    }

    #[test]
    fn business_time_round_trips_through_within(schedule in arb_schedule(true), origin in arb_timestamp(), unit in arb_unit(), n in 0u64..240) {
        let expected = match unit {
            Unit::Seconds => Duration::seconds(n as i64),
            Unit::Minutes => Duration::minutes(n as i64),
            Unit::Hours => Duration::hours(n as i64),
            Unit::Days => unreachable!(),
        };

        let after = schedule.time(n, unit).after(origin);
        prop_assume!(after < time::HEAT_DEATH);
        prop_assert_eq!(schedule.within(origin, after), expected);

        let before = schedule.time(n, unit).before(origin);
        prop_assume!(before > time::BIG_BANG);
        prop_assert_eq!(schedule.within(before, origin), expected);
    }

    #[test]
    fn business_days_are_active_and_move_the_right_way(schedule in arb_schedule(true), date in arb_date(), n in 0u64..6) {
        let dates = schedule.dates();

        let after = dates.days(n).after(date).unwrap();
        let moved_forward = if n == 0 { after >= date } else { after > date };
        prop_assert!(dates.is_active(after));
        prop_assert!(moved_forward, "{after} is not {n} business days after {date}");

        let before = dates.days(n).before(date).unwrap();
        let moved_backward = if n == 0 { before <= date } else { before < date };
        prop_assert!(dates.is_active(before));
        prop_assert!(moved_backward, "{before} is not {n} business days before {date}");

        for day in dates.between(before, after) {
            prop_assert!(dates.is_active(day));
            prop_assert!(before <= day && day < after);
        }
    }

    #[test]
    fn segment_difference_partitions_the_segment((a, b) in arb_span(), (c, d) in arb_span()) {
        let (a, b) = sorted_pair(a, b);
        let (c, d) = sorted_pair(c, d);
        let segment = TimeSegment::new(a, b);
        let other = TimeSegment::new(c, d);

        let covered: Duration = segment.difference(&other).iter().map(TimeSegment::duration).sum();
        prop_assert_eq!(covered + segment.intersection(&other).duration(), segment.duration());

        for piece in segment.difference(&other) {
            prop_assert!(piece.start_time() >= a && piece.end_time() <= b);
            prop_assert!(piece.intersection(&other).duration() == Duration::ZERO);
        }
        prop_assert_eq!(segment.intersection(&other), other.intersection(&segment));
    }
}

#[test]
fn extreme_instants_do_not_panic() {
    let schedule = schedule();
    let extremes = [
        time::BIG_BANG,
        shift(time::BIG_BANG, 86_400),
        shift(time::HEAT_DEATH, -86_400),
        time::HEAT_DEATH,
    ];

    for origin in extremes {
        for unit in [Unit::Seconds, Unit::Minutes, Unit::Hours, Unit::Days] {
            let _ = schedule.time(3, unit).after(origin);
            let _ = schedule.time(3, unit).before(origin);
        }
        let month = jiff::SignedDuration::from_secs(30 * time::DAY_SECONDS);
        let _ = schedule.within(origin, origin.saturating_add(month).unwrap());
        let _ = schedule.within(origin.saturating_add(-month).unwrap(), origin);
        let _ = schedule.in_hours(origin);
        let _ = schedule.periods().after(origin).take(3).count();
        let _ = schedule.periods().before(origin).take(3).count();
        let _ = schedule.in_zone().local(origin);
    }

    for date in [Date::MIN, Date::MAX] {
        let _ = schedule.periods().on(date).count();
        let _ = schedule.dates().days(2).after(date);
        let _ = schedule.dates().days(2).before(date);
        let _ = schedule.in_zone().on_date(date, DayTime::ENDNIGHT);
        let _ = schedule.in_zone().on_date(date, DayTime::MIDNIGHT);
    }
}
