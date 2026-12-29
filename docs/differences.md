# Differences from `biz`

biz_rs ports biz 2.0.0 and is checked against it by the gem's own spec
suite and by `script/differential` (see [development.md](development.md)).
This is every place where it knowingly behaves differently.

## Shifts and time segments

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

## Time zones and daylight saving time

- Time-zone rules follow the host's `tzdata` package rather than the
  `tzinfo-data` gem, so after a rule change biz_rs and Rails' `Time.zone`
  can disagree until whichever is behind is updated. All conversions,
  including those behind `schedule.in_zone`, run through `jiff` on the
  system `zoneinfo` database, with a bundled fallback on platforms without
  one. `tzinfo` is only the type of the handle `schedule.time_zone`
  returns.
- An unknown time zone raises `Biz::Error::Configuration` on first use,
  where the gem raises `TZInfo::InvalidTimezoneIdentifier`.
- `schedule.in_zone.local(time)` returns a `TZInfo::TimeWithOffset` as the
  gem does, built from the native zone's offset data; the daylight-saving
  part of the offset is derived from the neighbouring standard-time periods,
  as TZInfo's own `zoneinfo` reader does. Calculations never convert the
  given `Time` to UTC in place, which the gem's `Time#utc` call does.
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

## Arguments and errors

- A time argument is anything that responds to `to_time`: a `Time`, a
  `DateTime`, an `ActiveSupport::TimeWithZone`. The gem calls `utc` on it
  instead. A plain `Date` is refused, because its `to_time` is midnight in
  the process time zone. Arguments that are refused raise `TypeError`
  where the gem raises `NoMethodError`.
- Times and dates are bounded by `jiff`'s range, the years -9999 to 9999.
  A time or date argument outside it raises `RangeError`, as does a
  calculation whose result would fall outside it (`time(10**12,
  :hours).after`, which the gem would walk towards for a very long time).
  A holiday, shift or break configured outside the range raises
  `RangeError` when a calculation first needs it.

## Dependencies and objects

- Ruby 3.4 or later is required; biz 2.0.0 supports Ruby 3.2 and later.
- `Biz::Dates` is a native replacement for the `clavius` schedule, offering
  `before`, `after`, `active?`, `days(n).before/after`, `between` and
  `weekdays` (as symbols). The `clavius` dependency is gone.
- `Marshal.dump` of a schedule writes its settings only; the loaded copy
  compiles its own native schedule on first use. A schedule that has run a
  calculation can be passed to `Ractor.make_shareable`.
