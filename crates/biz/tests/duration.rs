mod common;

use biz::Duration;
use common::*;
use jiff::SignedDuration;

fn subject() -> Duration {
    Duration::new(in_seconds(2, 5, 9, 30))
}

#[test]
fn constructors() {
    assert_eq!(
        Duration::seconds(60),
        Duration::new(in_seconds(0, 0, 0, 60))
    );
    assert_eq!(
        Duration::minutes(60),
        Duration::new(in_seconds(0, 0, 60, 0))
    );
    assert_eq!(Duration::hours(1), Duration::new(in_seconds(0, 1, 0, 0)));
    assert_eq!(Duration::ZERO, Duration::new(0));
    assert_eq!(Duration::default(), Duration::ZERO);
}

#[test]
fn in_units() {
    assert_eq!(subject().in_seconds(), in_seconds(2, 5, 9, 30));
    assert_eq!(subject().in_minutes(), ((2 * 24) + 5) * 60 + 9);
    assert_eq!(subject().in_hours(), (2 * 24) + 5);
    assert_eq!(Duration::new(-90).in_minutes(), -2);
}

#[test]
fn arithmetic() {
    assert_eq!(
        Duration::hours(1) + Duration::minutes(30),
        Duration::minutes(90)
    );
    assert_eq!(
        Duration::hours(1) - Duration::minutes(30),
        Duration::minutes(30)
    );

    let mut duration = Duration::hours(1);
    duration += Duration::minutes(30);
    duration -= Duration::minutes(15);
    assert_eq!(duration, Duration::minutes(75));

    assert_eq!(
        [Duration::minutes(1), Duration::minutes(2)]
            .into_iter()
            .sum::<Duration>(),
        Duration::minutes(3)
    );
}

#[test]
fn is_positive() {
    assert!(!Duration::new(0).is_positive());
    assert!(!Duration::new(-1).is_positive());
    assert!(Duration::new(1).is_positive());
}

#[test]
fn abs() {
    assert_eq!(Duration::new(0).abs(), Duration::new(0));
    assert_eq!(Duration::new(-1).abs(), Duration::new(1));
    assert_eq!(Duration::new(1).abs(), Duration::new(1));
}

#[test]
fn compares_by_length() {
    assert!(subject() > Duration::new(in_seconds(2, 5, 9, 29)));
    assert!(subject() == Duration::new(in_seconds(2, 5, 9, 30)));
    assert!(subject() < Duration::new(in_seconds(2, 5, 9, 31)));
}

#[test]
fn converts_to_a_jiff_duration() {
    assert_eq!(
        SignedDuration::from(Duration::minutes(2)),
        SignedDuration::from_secs(120)
    );
    assert_eq!(Duration::minutes(2).to_string(), "120s");
}
