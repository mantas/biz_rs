# biz_rs

Time calculations using business hours, for Ruby, with the calculations in
Rust.

biz_rs is a drop-in replacement for Zendesk's
[`biz`](https://github.com/zendesk/biz) gem. It defines the same `Biz`
module with the same API, so existing code keeps working, and it runs
everything that walks the calendar in a native extension. The original
gem's spec suite runs against it.

## Why

The calculations are 25 to 90 times faster than the gem's:

| Workload                           | biz 1.8.2 | biz_rs |
| ---------------------------------- | --------: | -----: |
| `time(n, :minutes).after` × 2000   |    886 ms |  11 ms |
| `time(n, :minutes).before` × 2000  |   1229 ms |  13 ms |
| `within(t, t + 7 days)` × 2000     |    950 ms |  12 ms |
| `in_hours?` × 2000                 |     74 ms |   3 ms |
| `time(2, :days).after` × 2000      |    557 ms |   8 ms |
| `Biz::Schedule.new` × 200          |      7 ms |   9 ms |

Measured with [`benchmark/compare.rb`](https://github.com/mantas/biz_rs/blob/HEAD/benchmark/compare.rb)
on Ruby 3.4.9 and an Intel Core i7-10700; biz 2.0.0 times the same as
1.8.2. Building a schedule is slightly slower, because it is compiled for
the native side.

It also fixes a bug the gem has outside UTC, where a shift can fail to
replace the hours of its own day. See [Differences from `biz`](#differences-from-biz).

## Installation

biz_rs is at 1.0.0.alpha, a pre-release, and is not on RubyGems yet. Until
the first release, install it from this repository:

```ruby
gem 'biz_rs', github: 'mantas/biz_rs'
```

Remove the `biz` gem from the bundle when you add this one: both define
`Biz`.

Requirements:

- Ruby 3.4 or later.
- A Rust toolchain, 1.85 or later. Installed this way the extension is
  compiled from source on every machine that runs `bundle install`,
  including CI runners and Docker images.
- The system time-zone database (the `tzdata` package on Linux). macOS and
  most Linux images have it; on Alpine, `apk add tzdata`.

Releases on RubyGems will include precompiled gems for Linux (x86_64 and
aarch64, glibc and musl) and macOS (x86_64 and arm64), for Ruby 3.4 and
4.0. Those need no Rust toolchain.

## Usage

`require 'biz'` or `require 'biz_rs'`, then use it as you would use `biz`:

```ruby
schedule = Biz::Schedule.new do |config|
  config.hours = {
    mon: {'09:00' => '17:00'},
    tue: {'09:00' => '17:00'},
    wed: {'09:00' => '17:00'},
    thu: {'09:00' => '12:00', '13:00' => '17:00'},
    fri: {'09:00' => '17:00'}
  }
  config.breaks    = {Date.new(2026, 3, 4) => {'10:00' => '11:30'}}
  config.shifts    = {Date.new(2026, 3, 6) => {'09:00' => '13:00'}}
  config.holidays  = [Date.new(2026, 1, 1), Date.new(2026, 12, 25)]
  config.time_zone = 'America/Los_Angeles'
end

# Business time after or before a moment (Monday 15:30 in Los Angeles).
schedule.time(2, :hours).after(Time.utc(2026, 3, 2, 23, 30))
# => 2026-03-03 17:30:00 UTC
schedule.time(30, :minutes).before(Time.utc(2026, 3, 2, 17, 15))
# => 2026-02-28 00:45:00 UTC
schedule.time(1, :day).after(Time.utc(2026, 3, 5, 20))
# => 2026-03-06 20:00:00 UTC

# Business time between two moments: a week with a break and a short Friday.
schedule.within(Time.utc(2026, 3, 2), Time.utc(2026, 3, 9)).in_minutes
# => 2010

# Predicates.
schedule.in_hours?(Time.utc(2026, 3, 2, 18))        # => true
schedule.on_break?(Time.utc(2026, 3, 4, 18, 30))    # => true
schedule.on_holiday?(Time.utc(2026, 12, 25, 18))    # => true

# The business periods of a day, and business days.
schedule.periods.on(Date.new(2026, 3, 6)).map(&:endpoints)
# => [[2026-03-06 17:00:00 UTC, 2026-03-06 21:00:00 UTC]]
schedule.dates.days(3).after(Date.new(2026, 3, 5))
# => #<Date: 2026-03-10>
```

The rest of the API is the gem's: the global `Biz.configure` schedule, the
`biz/core_ext` extensions (`2.business_hours.after(time)`), period
timelines and schedule intersection. The
[`biz` README](https://github.com/zendesk/biz#readme) documents all of it.

## Coming from `biz` 1.8.2

biz_rs ports biz 2.0.0, which is on the `master` branch of zendesk/biz but
not on RubyGems, where the latest release is 1.8.2. Moving from 1.8.2
therefore also brings the changes of 2.0.0:

- Timestamps in the configuration must be `HH:MM` or `HH:MM:SS`. Anything
  else raises `Biz::Error::Configuration`.
- Ruby 3.1 and earlier are not supported by biz 2.0.0. biz_rs goes further
  and needs Ruby 3.4 or later.
- A local time that occurs twice when clocks go back resolves to the
  earlier occurrence.

## Differences from `biz`

These are the ones most likely to change what your code sees. The
[full list](https://github.com/mantas/biz_rs/blob/HEAD/docs/differences.md)
covers the rest, including edge cases around daylight saving time.

- **Shifts outside UTC.** A shift replaces the weekly hours of its date in
  the schedule's time zone. The gem compares the two dates in UTC, so with
  Monday hours of 09:00 to 17:00 in `Asia/Tokyo` and a Monday shift of
  08:00 to 10:00 it keeps both and counts the hour from 09:00 to 10:00
  twice. biz_rs keeps the shift alone, as the gem does with the open fix
  [zendesk/biz#156](https://github.com/zendesk/biz/pull/156) applied.
- **Time-zone data** comes from the host's `tzdata` package, not from the
  `tzinfo-data` gem. After a rule change, biz_rs and Rails' `Time.zone` can
  disagree until whichever is behind is updated.
- **Time arguments** can be anything that responds to `to_time`: a `Time`,
  a `DateTime`, an `ActiveSupport::TimeWithZone`. A plain `Date` is
  refused with `TypeError`, because its `to_time` is midnight in the
  process time zone.
- **An unknown time zone** raises `Biz::Error::Configuration` on first
  use, where the gem raises `TZInfo::InvalidTimezoneIdentifier`.
- **Range.** Times and dates outside the years -9999 to 9999 raise
  `RangeError`, as does a calculation whose result would fall outside
  them.
- **`clavius` is gone.** `schedule.dates` is a native replacement with the
  same methods.

## The Rust crate

The calculations live in [`crates/biz`](https://github.com/mantas/biz_rs/tree/HEAD/crates/biz),
a pure-Rust port of the gem built on [`jiff`](https://docs.rs/jiff). It has
no Ruby dependency and can be used on its own; its README documents the
Rust API.

## Development

```sh
bundle install
cargo test                  # the Rust crate; needs no Ruby
bundle exec rake            # build the extension, then run the spec suite
```

[`docs/development.md`](https://github.com/mantas/biz_rs/blob/HEAD/docs/development.md)
describes what runs natively, the repository layout, the benchmark, and the
differential and property tests that compare biz_rs with the original gem.
Changes are listed in the
[changelog](https://github.com/mantas/biz_rs/blob/HEAD/CHANGELOG.md).

## License

Apache-2.0, like the original gem. See `LICENSE` and `NOTICE`.
