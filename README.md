# biz_rs

Time calculations using business hours, with the calculations in Rust.

This repository holds two things:

- **`crates/biz`** — a pure-Rust port of Zendesk's
  [`biz`](https://github.com/zendesk/biz) Ruby gem, built on `jiff`. It has
  no Ruby dependency and its own test suite (the gem's specs, ported). See
  [`crates/biz/README.md`](crates/biz/README.md).
- **`biz_rs`** — a Ruby gem exposing the gem's public `Biz` API, with
  every calculation delegated to the Rust crate through a `magnus`
  extension in `ext/biz_rs`. The original gem's spec suite runs against
  it; the two examples that mocked TZInfo were rewritten to use real zone
  data, which their files say in a header.

## Using the gem

```ruby
gem 'biz_rs'
```

The gem defines the `Biz` module with the same API as `biz` 2.0, so existing
code keeps working: `require 'biz'` or `require 'biz_rs'`, then

```ruby
schedule = Biz::Schedule.new do |config|
  config.hours = {
    mon: {'09:00' => '17:00'},
    tue: {'00:00' => '24:00'},
    thu: {'09:00' => '12:00', '13:00' => '17:00'},
    sat: {'10:00' => '14:00'}
  }
  config.shifts    = {Date.new(2006, 1, 1) => {'09:00' => '12:00'}}
  config.breaks    = {Date.new(2006, 1, 2) => {'10:00' => '11:30'}}
  config.holidays  = [Date.new(2016, 1, 1), Date.new(2016, 12, 25)]
  config.time_zone = 'America/Los_Angeles'
end

schedule.time(30, :minutes).after(Time.utc(2015, 1, 1, 11, 45))
schedule.within(Time.utc(2015, 3, 7), Time.utc(2015, 3, 14)).in_minutes
schedule.in_hours?(Time.utc(2015, 1, 10, 9))
schedule.periods.after(Time.utc(2015, 1, 10, 10)).timeline.until(Time.utc(2015, 1, 17, 10)).to_a
schedule.dates.days(3).after(Date.new(2015, 5, 9))

Biz.configure do |config| config.hours = {mon: {'09:00' => '17:00'}} end
Biz.time(2, :hours).after(Time.utc(2015, 12, 25, 9, 30))
```

Remove the `biz` gem from the bundle when adding this one: both define `Biz`.

### What runs natively

The value objects of the gem (`Biz::TimeSegment`, `Biz::Duration`,
`Biz::Interval`, `Biz::Holiday`, `Biz::DayTime`, `Biz::WeekTime`, …), the
configuration and its validation, and the `Timeline` walkers are the gem's
own Ruby code. Everything that walks the calendar is native:

| Ruby API                                   | Native call                         |
| ------------------------------------------ | ----------------------------------- |
| `schedule.time(n, unit).after` / `.before` | `Native::Schedule#time_after` / `#time_before` |
| `schedule.within(a, b)`                    | `Native::Schedule#within`           |
| `in_hours?`, `on_break?`, `on_holiday?`    | the predicates of the same name     |
| `schedule.periods.after` / `.before`       | `Native::Periods#next`, wrapped in a lazy enumerator |
| `schedule.dates` (business days)           | `date_after`, `days_before`, `dates_between`, … |

`Biz::Configuration#native` (reachable as `schedule.native`) is the compiled
schedule. It is built once per `Biz::Schedule`, on first use, so a malformed
shift or break timestamp raises `Biz::Error::Configuration` when a
calculation first needs it, as in the gem; malformed hours still fail at
`Biz::Schedule.new`.

`Marshal.dump` of a schedule writes its settings only; the loaded copy
compiles its own native schedule on first use. A schedule that has run a
calculation can be passed to `Ractor.make_shareable`.

All time-zone conversions, including those behind `schedule.in_zone` and
the Ruby value objects (`Biz::Interval`, `Biz::Holiday`, the shifts and
breaks), run through `jiff` on the system `zoneinfo` database (with a
bundled fallback on platforms without one), so there is a single source of
time-zone data. `tzinfo` is only the type of the handle `schedule.time_zone`
returns.

### Differences from `biz`

- A shift replaces the weekly hours of its date in the schedule's time
  zone. The gem (1.8.2 and 2.0.0) compares the two dates in UTC, so in a
  zone far enough from UTC a shift can leave the hours of its own date in
  force, or take out those of the day before or after. With Monday hours of
  09:00 to 17:00 in `Asia/Tokyo` and a Monday shift of 08:00 to 10:00, the
  gem keeps both and counts the hour from 09:00 to 10:00 twice; biz_rs
  keeps the shift alone. Results for schedules with shifts outside UTC
  therefore differ from the gem's, and match the gem with the open fix
  [zendesk/biz#156](https://github.com/zendesk/biz/pull/156) applied.
- To that end every `Biz::TimeSegment` that comes from a schedule (a
  period, a shift, a break, a holiday) carries the schedule's time zone:
  `TimeSegment.new(start_time, end_time, time_zone)`, readable as
  `#time_zone` and kept by `&` and `/`. `#date` is the date the segment
  starts on in that zone; in the gem, and for a segment without a time
  zone, it is the date of the start time itself, which is in UTC. The time
  zone plays no part in comparing segments.
- A shift whose start a daylight-saving gap pushes past midnight belongs to
  the date it lands on. In practice that is a shift configured for a
  calendar day its zone skipped (30 December 2011 in `Pacific/Apia`): it
  lands on the next day and replaces that day's hours. With zendesk/biz#156
  it would stay attached to the skipped date and overlap them.
- `Biz::Dates` is a native replacement for the `clavius` schedule, offering
  `before`, `after`, `active?`, `days(n).before/after`, `between` and
  `weekdays` (as symbols). The `clavius` dependency is gone.
- An unknown time zone raises `Biz::Error::Configuration` on first use,
  where the gem raises `TZInfo::InvalidTimezoneIdentifier`.
- `schedule.in_zone.local(time)` returns a `TZInfo::TimeWithOffset` as the
  gem does, built from the native zone's offset data; the daylight-saving
  part of the offset is derived from the neighbouring standard-time periods,
  as TZInfo's own `zoneinfo` reader does. Calculations never convert the
  given `Time` to UTC in place, which the gem's `Time#utc` call does.
- Time-zone rules follow the host's `tzdata` package rather than the
  `tzinfo-data` gem, so after a rule change biz and Rails' `Time.zone` can
  disagree until whichever is behind is updated.
- A schedule time inside the repeated hour of a fall-back day always
  resolves to the earlier occurrence. The gem prefers the occurrence its
  zone data flags as daylight saving time, which differs only in zones
  represented with a negative saving (Europe/Dublin, Africa/Casablanca) and
  only on data compiled in the main form of the tz database (`tzinfo-data`,
  most Linux distributions), where the gem takes the later occurrence; on
  rearguard-form data, as shipped by macOS, the gem agrees with biz_rs.
- `jiff` applies a zone's daylight-saving rule indefinitely, while TZInfo
  stops applying it after 2076 (on both `tzinfo-data` and `zoneinfo`), so
  calculations reaching summers from 2077 on differ by the saving.
- Results do not depend on the process time zone. The gem builds civil
  times with a bare `Time.new`, so on a server whose `TZ` is not UTC a
  schedule time that does not exist in the *process* zone on a transition
  day (for example 03:17 on an EU spring-forward Sunday for a New York
  schedule) is bumped an hour before the schedule's zone is applied; biz_rs
  resolves civil times in the schedule's zone only.
- Times and dates are bounded by `jiff`'s range, the years -9999 to 9999.
  A time or date argument outside it raises `RangeError`, as does a
  calculation whose result would fall outside it (`time(10**12,
  :hours).after`, which the gem would walk towards for a very long time).
  A holiday, shift or break configured outside the range raises
  `RangeError` when a calculation first needs it.
- A time argument is anything that responds to `to_time`: a `Time`, a
  `DateTime`, an `ActiveSupport::TimeWithZone`. The gem calls `utc` on it
  instead. A plain `Date` is refused, because its `to_time` is midnight in
  the process time zone. Arguments that are refused raise `TypeError`
  where the gem raises `NoMethodError`.

## Development

Requirements: Rust 1.85+, Ruby 3.2+, `bundle install`.

```sh
cargo test                       # the Rust crate; needs no Ruby
bundle exec rake compile         # build the extension into lib/biz_rs/
bundle exec rspec                # the gem's spec suite against the extension
bundle exec rake                 # both of the above
gem build biz_rs.gemspec     # package; installs compile from source via rb_sys
```

`cargo test` and `cargo build` cover `crates/biz` only, the workspace's
default member; add `--workspace` to include the extension, which needs a
Ruby that `rb-sys` can find.

`benchmark/compare.rb` times the same workloads on the original gem
(`IMPL=ruby`) and on this one (`IMPL=native`); `cargo run --release
--example bench -p biz` runs them on the pure crate.

Two checks go beyond the spec suite:

- `script/differential` generates random schedules and queries, runs them
  through the original gem and through biz_rs in separate processes and
  diffs every result (`--cases`, `--seed`, `--dump`). The oracle is the
  installed `biz` gem or the `lib` directory of the checkout named by
  `BIZ_ORACLE_LIB`, and the script prints which version it ran. biz_rs
  ports biz 2.0.0, which at the time of writing is on the `master` branch
  of zendesk/biz but not on RubyGems, where the latest is 1.8.2; diff
  against a checkout to cover 2.0.0. `benchmark/compare.rb` honours
  `BIZ_ORACLE_LIB` too. The script also verifies that biz_rs gives the
  same results under different process time zones. Against a gem that
  matches shifts to weekly hours by UTC date (any without zendesk/biz#156)
  the business-time queries of schedules with shifts outside UTC are left
  out of the comparison, and the script says how many; a checkout with the
  fix merged compares everything.
- `crates/biz/tests/properties.rs` checks invariants on generated inputs
  with `proptest`: periods are bounded and ordered, `within` is additive
  and never exceeds the elapsed time, zero business time brackets the
  origin, `time(n).after` round-trips through `within`, business days are
  active, and segment algebra partitions correctly.

Layout:

```
Cargo.toml            Cargo workspace: crates/biz and ext/biz_rs
crates/biz/           the pure-Rust crate (library, tests, README)
ext/biz_rs/       the magnus extension (Cargo.toml, extconf.rb, src/lib.rs)
lib/biz.rb, lib/biz/  the gem's Ruby API, delegating to Biz::Native
lib/biz_rs/       version, extension loader, compiled extension
spec/                 the upstream spec suite plus spec/native_spec.rb
```

## License

Apache-2.0, like the original gem. See `LICENSE` and `NOTICE`.
