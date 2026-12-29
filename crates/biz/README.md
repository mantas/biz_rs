# biz

Time calculations using business hours, in Rust. A port of Zendesk's
[`biz`](https://github.com/zendesk/biz) Ruby gem (v2.0.0) built on
[`jiff`](https://docs.rs/jiff) for dates, instants and time zones.

The [`biz_rs`](https://github.com/mantas/biz_rs) Ruby gem in the same
repository is built on this crate.

## Features

- Multiple intervals per day, intervals spanning the entire day.
- Multiple schedule configurations, cheap to clone and share between threads.
- Holidays, breaks (time-segment holidays) and shifts (date-based intervals).
- Second-level calculation precision.
- Seamless daylight-saving-time handling.
- Schedule intersection.
- No dependency besides `jiff`.

## Configuration

```rust
use biz::{DayOfWeek::*, Schedule};
use jiff::civil::date;

let schedule = Schedule::builder()
    .hours(Mon, [("09:00", "17:00")])
    .hours(Tue, [("00:00", "24:00")])
    .hours(Wed, [("09:00", "17:00")])
    .hours(Thu, [("09:00", "12:00"), ("13:00", "17:00")])
    .hours(Sat, [("10:00", "14:00")])
    .shifts(date(2006, 1, 1), [("09:00", "12:00")])
    .shifts(date(2006, 1, 7), [("08:00", "10:00"), ("12:00", "14:00")])
    .breaks(date(2006, 1, 2), [("10:00", "11:30")])
    .breaks(date(2006, 1, 3), [("14:15", "14:30"), ("15:40", "15:50")])
    .holidays([date(2016, 1, 1), date(2016, 12, 25)])
    .time_zone("America/Los_Angeles")
    .build()?;
```

Shifts act as exceptions to the hours configured for a date: on a date with
shifts, the shifts are in force and the weekly intervals are disregarded.
Periods occurring on holidays are disregarded, and any segment of a period
overlapping a break is inactive. Times use the 24-hour clock and time zones
are IANA identifiers. Hours default to Monday through Friday, `09:00` to
`17:00`, in UTC; `Schedule::default()` gives exactly that.

The same settings can be applied through a closure, which reads like the
gem's block configuration:

```rust
let schedule = Schedule::configure(|config| {
    config.hours(Mon, [("09:00", "17:00")]).time_zone("Europe/Berlin")
})?;
```

## Usage

```rust
use biz::{Schedule, Unit};
use jiff::{Timestamp, civil::date};

let schedule = Schedule::default();
let at = |s: &str| s.parse::<Timestamp>().unwrap();

// Business time before or after an instant.
schedule.time(30, Unit::Minutes).before(at("2015-01-01T11:45:00Z"));
schedule.time(2, Unit::Hours).after(at("2015-12-25T09:30:00Z"));

// Calculations can be performed in seconds, minutes, hours or days.
schedule.time(1, Unit::Days).after(at("2015-01-08T10:00:00Z"));

// The previous and the next moment of business time.
schedule.time(0, Unit::Hours).before(at("2016-01-08T06:00:00Z"));
schedule.time(0, Unit::Hours).after(at("2016-01-08T20:00:00Z"));

// The amount of business time between two instants.
schedule.within(at("2015-03-07T00:00:00Z"), at("2015-03-14T00:00:00Z")).in_seconds();

// The start and the end of a business day.
let mut periods = schedule.periods().on(date(2015, 1, 5));
let start_of_day = periods.next().map(|period| period.start_time());
let end_of_day = periods.last().map(|period| period.end_time());

// Predicates on an instant.
schedule.in_hours(at("2015-01-10T09:00:00Z"));
schedule.on_break(at("2016-06-03T00:00:00Z"));
schedule.on_holiday(at("2014-01-01T00:00:00Z"));
```

All instants are `jiff::Timestamp`s, which are in UTC; convert a `Zoned` with
its `timestamp()` method. Dates are `jiff::civil::Date`s.

The underlying business periods are available as lazy iterators of
`TimeSegment`s, for custom calculations:

```rust
schedule.periods().after(at("2015-01-10T10:00:00Z"))
    .timeline()
    .until(at("2015-01-17T10:00:00Z"))
    .collect::<Vec<_>>();

schedule.periods().before(at("2015-05-05T12:34:57Z"))
    .timeline()
    .for_duration(biz::Duration::minutes(3_598))
    .collect::<Vec<_>>();
```

### Day calculation semantics

Unlike seconds, minutes or hours, a "day" is an ambiguous concept across the
many possible schedule configurations, so day calculations follow one simple
rule, knowing not every use case is satisfied out of the box:

> Find the next day that contains business hours. Starting from the same
> time on that day as the specified time, look forward (or back) to find the
> next moment in time that is in business hours.

## Schedule intersection

```rust
let both = schedule_1.intersect(&schedule_2)?;
```

The result combines both schedules: an intersection of the intervals, a union
of the breaks and holidays, and the time zone of the first schedule. Shifts
are disregarded. The call fails when the hours do not overlap at all.

## Global schedule

Like the gem, the crate can keep one process-wide schedule, and the
functions `biz::time`, `biz::within`, `biz::in_hours`, `biz::periods` and
friends calculate on it. The `biz::ext` traits add the gem's core
extensions on top of it:

```rust
use biz::ext::*;

biz::configure(|config| config.hours(Mon, [("09:00", "17:00")]))?;

5.business_hours()?.after(at("2015-04-07T08:20:00Z"));
3.business_days()?.before(at("2015-05-09T04:12:00Z"));
at("2015-08-20T09:30:00Z").business_hours()?;
date(2015, 12, 10).business_day()?;
```

Prefer passing a `Schedule` around: it is an `Arc` underneath, so clones are
cheap and the schedule can be shared between threads.

## Differences from the Ruby gem

- A shift replaces the weekly hours of its date in the schedule's time
  zone. The gem (1.8.2 and 2.0.0) compares the two dates in UTC, so in a
  zone far enough from UTC a shift can leave the hours of its own date in
  force, or take out those of the day before or after. With Monday hours of
  09:00 to 17:00 in `Asia/Tokyo`, the gem keeps them next to a Monday shift
  of 08:00 to 10:00 and counts the hour from 09:00 to 10:00 twice; this
  crate keeps the shift alone, as the gem does with the open fix
  zendesk/biz#156 applied. Every `TimeSegment` a schedule produces carries
  the schedule's time zone, also when it is cut by `&` or `difference`, and
  `TimeSegment::date` is the date it starts on in that zone (in UTC for a
  segment built with `TimeSegment::new`). Because of the time zone a
  `TimeSegment` is `Clone` but not `Copy`; comparisons look at its two
  instants only.
- Instants are bounded by `jiff`'s range (roughly the years -9999 to 9999).
  `time::BIG_BANG` and `time::HEAT_DEATH` are its minimum and maximum
  timestamps, and a calculation that runs out of business time before that
  bound returns the bound instead of failing.
- Local times that fall into a daylight-saving gap are moved an hour later,
  and local times that occur twice always resolve to the earlier instant.
  The gem prefers the occurrence its zone data flags as daylight saving
  time, which differs only in zones represented with a negative saving
  (Europe/Dublin, Africa/Casablanca) and only on data compiled in the main
  form of the tz database (`tzinfo-data`, most Linux distributions), where
  the gem takes the later occurrence. Time-zone data comes from `jiff` (the
  system `zoneinfo` database, or its bundled copy on platforms without one)
  rather than from `tzinfo-data`, and `jiff` applies a zone's
  daylight-saving rule indefinitely where TZInfo stops after 2076.
- The global schedule is shared by all threads rather than thread-local.
- Day-of-week keys, units and time zones are typed, so the argument errors
  the gem raises for them cannot occur. Malformed `HH:MM` timestamps still
  fail with `Error::Configuration`.
- Builder methods accumulate: calling `hours` twice for the same day adds
  intervals rather than replacing them. The `set_*` methods replace.

## License

Apache-2.0, like the original gem. See [`LICENSE`](../../LICENSE) and
[`NOTICE`](../../NOTICE) at the root of the repository.
