//! Ruby bindings for the `biz` crate: `Biz::Native::Schedule`,
//! `Biz::Native::Periods` and `Biz::Native::Zone`, the pieces the Ruby `Biz`
//! API delegates to.

use std::{cell::RefCell, collections::BTreeMap};

use biz::{
    DateHours, DayOfWeek, DayTime, Hours, TimeSegment, Unit,
    jiff::{Timestamp, civil::Date, tz::TimeZone},
};
use magnus::{
    Error, ExceptionClass, RArray, RClass, RHash, RModule, Ruby, Symbol, TryConvert, Value,
    function, method, prelude::*, r_hash::ForEach,
};

/// The years `jiff` can represent, named in every out-of-range error.
const SUPPORTED_RANGE: &str = "biz_rs supports the years -9999 to 9999";

// Schedules and zones are immutable once built, which is what lets a frozen
// one be shared between Ractors.
const _: fn() = || {
    fn shareable<T: Send + Sync>() {}

    shareable::<biz::Schedule>();
    shareable::<biz::Zone>();
};

#[magnus::wrap(class = "Biz::Native::Schedule", free_immediately, frozen_shareable)]
struct Schedule(biz::Schedule);

impl Schedule {
    fn new(
        ruby: &Ruby,
        hours: Value,
        shifts: Value,
        breaks: Value,
        holidays: Value,
        time_zone: Value,
    ) -> Result<Self, Error> {
        biz::Schedule::builder()
            .set_hours(hours_from(ruby, hours)?)
            .set_shifts(date_hours_from(ruby, shifts)?)
            .set_breaks(date_hours_from(ruby, breaks)?)
            .set_holidays(holidays_from(ruby, holidays)?)
            .time_zone(time_zone_from(ruby, time_zone)?)
            .build()
            .map(Schedule)
            .map_err(|error| biz_error(ruby, error))
    }

    fn time_before(
        ruby: &Ruby,
        rb_self: &Self,
        scalar: u64,
        unit: Symbol,
        time: Value,
    ) -> Result<Value, Error> {
        let unit = unit_from(ruby, unit)?;
        let time = timestamp_from(ruby, time)?;

        calculated_time_to(ruby, rb_self.0.time(scalar, unit).before(time))
    }

    fn time_after(
        ruby: &Ruby,
        rb_self: &Self,
        scalar: u64,
        unit: Symbol,
        time: Value,
    ) -> Result<Value, Error> {
        let unit = unit_from(ruby, unit)?;
        let time = timestamp_from(ruby, time)?;

        calculated_time_to(ruby, rb_self.0.time(scalar, unit).after(time))
    }

    fn within(ruby: &Ruby, rb_self: &Self, origin: Value, terminus: Value) -> Result<i64, Error> {
        let origin = timestamp_from(ruby, origin)?;
        let terminus = timestamp_from(ruby, terminus)?;

        Ok(rb_self.0.within(origin, terminus).in_seconds())
    }

    fn in_hours(ruby: &Ruby, rb_self: &Self, time: Value) -> Result<bool, Error> {
        Ok(rb_self.0.in_hours(timestamp_from(ruby, time)?))
    }

    fn on_break(ruby: &Ruby, rb_self: &Self, time: Value) -> Result<bool, Error> {
        Ok(rb_self.0.on_break(timestamp_from(ruby, time)?))
    }

    fn on_holiday(ruby: &Ruby, rb_self: &Self, time: Value) -> Result<bool, Error> {
        Ok(rb_self.0.on_holiday(timestamp_from(ruby, time)?))
    }

    fn periods_after(ruby: &Ruby, rb_self: &Self, origin: Value) -> Result<Periods, Error> {
        let origin = timestamp_from(ruby, origin)?;

        Ok(Periods(RefCell::new(rb_self.0.periods().after(origin))))
    }

    fn periods_before(ruby: &Ruby, rb_self: &Self, origin: Value) -> Result<Periods, Error> {
        let origin = timestamp_from(ruby, origin)?;

        Ok(Periods(RefCell::new(rb_self.0.periods().before(origin))))
    }

    fn periods_on(ruby: &Ruby, rb_self: &Self, date: Value) -> Result<RArray, Error> {
        let date = date_from(ruby, date)?;
        let periods = ruby.ary_new();

        for period in rb_self.0.periods().on(date) {
            periods.push(segment_to(ruby, period)?)?;
        }

        Ok(periods)
    }

    fn date_active(ruby: &Ruby, rb_self: &Self, date: Value) -> Result<bool, Error> {
        Ok(rb_self.0.dates().is_active(date_from(ruby, date)?))
    }

    fn date_before(ruby: &Ruby, rb_self: &Self, date: Value) -> Result<Option<Value>, Error> {
        let date = date_from(ruby, date)?;

        rb_self
            .0
            .dates()
            .before(date)
            .next()
            .map(|date| date_to(ruby, date))
            .transpose()
    }

    fn date_after(ruby: &Ruby, rb_self: &Self, date: Value) -> Result<Option<Value>, Error> {
        let date = date_from(ruby, date)?;

        rb_self
            .0
            .dates()
            .after(date)
            .next()
            .map(|date| date_to(ruby, date))
            .transpose()
    }

    fn days_before(
        ruby: &Ruby,
        rb_self: &Self,
        number: u64,
        origin: Value,
    ) -> Result<Option<Value>, Error> {
        let origin = date_from(ruby, origin)?;

        rb_self
            .0
            .dates()
            .days(number)
            .before(origin)
            .map(|date| date_to(ruby, date))
            .transpose()
    }

    fn days_after(
        ruby: &Ruby,
        rb_self: &Self,
        number: u64,
        origin: Value,
    ) -> Result<Option<Value>, Error> {
        let origin = date_from(ruby, origin)?;

        rb_self
            .0
            .dates()
            .days(number)
            .after(origin)
            .map(|date| date_to(ruby, date))
            .transpose()
    }

    fn dates_between(
        ruby: &Ruby,
        rb_self: &Self,
        start_date: Value,
        end_date: Value,
    ) -> Result<RArray, Error> {
        let start_date = date_from(ruby, start_date)?;
        let end_date = date_from(ruby, end_date)?;
        let dates = ruby.ary_new();

        for date in rb_self.0.dates().between(start_date, end_date) {
            dates.push(date_to(ruby, date)?)?;
        }

        Ok(dates)
    }

    fn weekdays(ruby: &Ruby, rb_self: &Self) -> Result<RArray, Error> {
        let weekdays = ruby.ary_new();

        for day in rb_self.0.weekdays() {
            weekdays.push(ruby.to_symbol(day.symbol()))?;
        }

        Ok(weekdays)
    }
}

/// A lazy sequence of business periods; `next` yields `[start, end]` pairs
/// of UTC times until it returns `nil`.
#[magnus::wrap(class = "Biz::Native::Periods", free_immediately)]
struct Periods(RefCell<biz::PeriodIter>);

impl Periods {
    fn next(ruby: &Ruby, rb_self: &Self) -> Result<Option<RArray>, Error> {
        let period = rb_self.0.borrow_mut().next();

        period.map(|period| segment_to(ruby, period)).transpose()
    }
}

/// Conversions between local civil times in one time zone and instants, so
/// that the Ruby value objects use the same time-zone data as the
/// calculations.
#[magnus::wrap(class = "Biz::Native::Zone", free_immediately, frozen_shareable)]
struct Zone(biz::Zone);

impl Zone {
    fn new(ruby: &Ruby, time_zone: Value) -> Result<Self, Error> {
        let name = time_zone_from(ruby, time_zone)?;

        TimeZone::get(&name)
            .map(|time_zone| Zone(biz::Zone::new(time_zone)))
            .map_err(|error| {
                Error::new(
                    configuration_error(ruby),
                    format!("invalid time zone `{name}`: {error}"),
                )
            })
    }

    /// The zone's UTC offset in seconds, whether daylight saving time is in
    /// effect, the abbreviation (`PST`) and the daylight-saving part of the
    /// offset at the instant.
    fn offset_info(ruby: &Ruby, rb_self: &Self, time: Value) -> Result<RArray, Error> {
        let timestamp = timestamp_from(ruby, time)?;
        let time_zone = rb_self.0.time_zone();
        let info = time_zone.to_offset_info(timestamp);

        let offset_info = ruby.ary_new_capa(4);
        offset_info.push(info.offset().seconds())?;
        offset_info.push(info.dst().is_dst())?;
        offset_info.push(info.abbreviation())?;
        offset_info.push(daylight_saving(
            time_zone,
            timestamp,
            info.offset().seconds(),
            info.dst().is_dst(),
        ))?;

        Ok(offset_info)
    }

    fn on_date(ruby: &Ruby, rb_self: &Self, date: Value, day_second: i64) -> Result<Value, Error> {
        let date = date_from(ruby, date)?;
        let day_time = DayTime::new(day_second).map_err(|error| biz_error(ruby, error))?;

        time_to(ruby, rb_self.0.on_date(date, day_time))
    }
}

/// The daylight-saving part of a zone's offset at an instant. Zone data
/// stores only the total offset and a DST flag, so the saving is the
/// difference to the nearest standard-time period, looking back first and
/// then ahead, as TZInfo's zoneinfo reader derives it.
fn daylight_saving(time_zone: &TimeZone, timestamp: Timestamp, offset: i32, dst: bool) -> i32 {
    const TRANSITIONS_SEARCHED: usize = 16;

    if !dst {
        return 0;
    }

    let standard = time_zone
        .preceding(timestamp)
        .take(TRANSITIONS_SEARCHED)
        .find(|transition| !transition.dst().is_dst())
        .or_else(|| {
            time_zone
                .following(timestamp)
                .take(TRANSITIONS_SEARCHED)
                .find(|transition| !transition.dst().is_dst())
        })
        .map(|transition| transition.offset().seconds());

    match standard {
        Some(standard) => offset - standard,
        None => biz::time::HOUR_SECONDS as i32,
    }
}

fn unit_from(ruby: &Ruby, unit: Symbol) -> Result<Unit, Error> {
    let name = unit.name()?;

    Unit::from_name(&name).ok_or_else(|| Error::new(ruby.exception_arg_error(), "unsupported unit"))
}

fn timestamp_from(ruby: &Ruby, value: Value) -> Result<Timestamp, Error> {
    if !value.respond_to("to_time", false)? || is_plain_date(ruby, value)? {
        return Err(Error::new(
            ruby.exception_type_error(),
            format!("no implicit conversion of {} into Time", value.class()),
        ));
    }

    let time: Value = value.funcall("to_time", ())?;
    let seconds: i64 = time.funcall("to_i", ())?;
    let nanoseconds: i64 = time.funcall("nsec", ())?;

    Timestamp::new(seconds, nanoseconds as i32).map_err(|_| {
        Error::new(
            ruby.exception_range_error(),
            format!("time out of range: {SUPPORTED_RANGE}"),
        )
    })
}

/// A `Date` that is not a `DateTime` names no instant: its `to_time` is
/// midnight in the process time zone, so accepting it would make results
/// depend on where the process runs.
fn is_plain_date(ruby: &Ruby, value: Value) -> Result<bool, Error> {
    let date: RClass = ruby.class_object().const_get("Date")?;
    let date_time: RClass = ruby.class_object().const_get("DateTime")?;

    Ok(value.is_kind_of(date) && !value.is_kind_of(date_time))
}

/// The result of a calculation. The crate returns the bound of its timeline
/// when a calculation runs past it; a Ruby `Time` has no such bound, so the
/// caller would take it for a real answer.
fn calculated_time_to(ruby: &Ruby, timestamp: Timestamp) -> Result<Value, Error> {
    if timestamp == biz::time::BIG_BANG || timestamp == biz::time::HEAT_DEATH {
        return Err(Error::new(
            ruby.exception_range_error(),
            format!("result out of range: {SUPPORTED_RANGE}"),
        ));
    }

    time_to(ruby, timestamp)
}

fn time_to(ruby: &Ruby, timestamp: Timestamp) -> Result<Value, Error> {
    let time_class: RClass = ruby.class_object().const_get("Time")?;
    let time: Value = time_class.funcall(
        "at",
        (
            timestamp.as_second(),
            timestamp.subsec_nanosecond(),
            ruby.to_symbol("nsec"),
        ),
    )?;

    time.funcall("utc", ())
}

fn segment_to(ruby: &Ruby, period: TimeSegment) -> Result<RArray, Error> {
    let pair = ruby.ary_new_capa(2);
    pair.push(time_to(ruby, period.start_time())?)?;
    pair.push(time_to(ruby, period.end_time())?)?;

    Ok(pair)
}

fn date_from(ruby: &Ruby, value: Value) -> Result<Date, Error> {
    if !value.respond_to("to_date", false)? {
        return Err(Error::new(
            ruby.exception_type_error(),
            format!("no implicit conversion of {} into Date", value.class()),
        ));
    }

    let date: Value = value.funcall("to_date", ())?;
    let year: i64 = date.funcall("year", ())?;
    let month: i64 = date.funcall("month", ())?;
    let day: i64 = date.funcall("mday", ())?;

    let out_of_range = || {
        Error::new(
            ruby.exception_range_error(),
            format!("date out of range: {SUPPORTED_RANGE}"),
        )
    };
    let component = |value: i64| i8::try_from(value).map_err(|_| out_of_range());
    let year = i16::try_from(year).map_err(|_| out_of_range())?;

    Date::new(year, component(month)?, component(day)?).map_err(|_| out_of_range())
}

fn date_to(ruby: &Ruby, date: Date) -> Result<Value, Error> {
    let date_class: RClass = ruby.class_object().const_get("Date")?;

    date_class.funcall(
        "new",
        (
            i64::from(date.year()),
            i64::from(date.month()),
            i64::from(date.day()),
        ),
    )
}

fn hours_from(ruby: &Ruby, value: Value) -> Result<Hours, Error> {
    let mut hours = Hours::new();

    RHash::try_convert(value)?.foreach(|day: Value, periods: Value| {
        let name = text_from(ruby, day, "day of week")?;
        let day = DayOfWeek::from_symbol(&name).ok_or_else(|| {
            Error::new(
                ruby.exception_arg_error(),
                format!("invalid day of week: {name}"),
            )
        })?;

        hours
            .entry(day)
            .or_default()
            .extend(periods_from(ruby, periods)?);

        Ok(ForEach::Continue)
    })?;

    Ok(hours)
}

fn date_hours_from(ruby: &Ruby, value: Value) -> Result<DateHours, Error> {
    // The gem's default for shifts and breaks is an empty array.
    if let Some(array) = RArray::from_value(value) {
        if array.is_empty() {
            return Ok(DateHours::new());
        }
    }

    let mut date_hours = DateHours::new();

    RHash::try_convert(value)?.foreach(|date: Value, periods: Value| {
        date_hours
            .entry(date_from(ruby, date)?)
            .or_default()
            .extend(periods_from(ruby, periods)?);

        Ok(ForEach::Continue)
    })?;

    Ok(date_hours)
}

/// Timestamps may be strings or symbols, as in the gem: `{'09:00': '17:00'}`
/// has symbol keys.
fn periods_from(ruby: &Ruby, value: Value) -> Result<BTreeMap<String, String>, Error> {
    let mut periods = BTreeMap::new();

    RHash::try_convert(value)?.foreach(|start: Value, end: Value| {
        periods.insert(
            text_from(ruby, start, "timestamp")?,
            text_from(ruby, end, "timestamp")?,
        );

        Ok(ForEach::Continue)
    })?;

    Ok(periods)
}

fn holidays_from(ruby: &Ruby, value: Value) -> Result<Vec<Date>, Error> {
    let dates: RArray = value.funcall("to_a", ())?;

    dates
        .into_iter()
        .map(|date| date_from(ruby, date))
        .collect()
}

fn time_zone_from(ruby: &Ruby, value: Value) -> Result<String, Error> {
    if let Ok(name) = String::try_convert(value) {
        return Ok(name);
    }

    for reader in ["identifier", "name"] {
        if value.respond_to(reader, false)? {
            return value.funcall(reader, ());
        }
    }

    Err(Error::new(
        ruby.exception_type_error(),
        format!(
            "no implicit conversion of {} into a time zone",
            value.class()
        ),
    ))
}

fn text_from(ruby: &Ruby, value: Value, what: &str) -> Result<String, Error> {
    if let Some(symbol) = Symbol::from_value(value) {
        return Ok(symbol.name()?.into_owned());
    }

    String::try_convert(value).map_err(|_| {
        Error::new(
            ruby.exception_type_error(),
            format!("{what} must be a string or a symbol"),
        )
    })
}

fn biz_error(ruby: &Ruby, error: biz::Error) -> Error {
    match error {
        biz::Error::Configuration(message) => Error::new(configuration_error(ruby), message),
        biz::Error::Argument(message) => Error::new(ruby.exception_arg_error(), message),
        other => Error::new(ruby.exception_standard_error(), other.to_string()),
    }
}

fn configuration_error(ruby: &Ruby) -> ExceptionClass {
    ruby.class_object()
        .const_get::<_, RModule>("Biz")
        .and_then(|biz| biz.const_get::<_, RClass>("Error"))
        .and_then(|error| error.const_get::<_, ExceptionClass>("Configuration"))
        .unwrap_or_else(|_| ruby.exception_standard_error())
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let biz = ruby.define_module("Biz")?;
    let native = biz.define_module("Native")?;

    let schedule = native.define_class("Schedule", ruby.class_object())?;
    schedule.define_singleton_method("new", function!(Schedule::new, 5))?;
    schedule.define_method("time_before", method!(Schedule::time_before, 3))?;
    schedule.define_method("time_after", method!(Schedule::time_after, 3))?;
    schedule.define_method("within", method!(Schedule::within, 2))?;
    schedule.define_method("in_hours?", method!(Schedule::in_hours, 1))?;
    schedule.define_method("on_break?", method!(Schedule::on_break, 1))?;
    schedule.define_method("on_holiday?", method!(Schedule::on_holiday, 1))?;
    schedule.define_method("periods_after", method!(Schedule::periods_after, 1))?;
    schedule.define_method("periods_before", method!(Schedule::periods_before, 1))?;
    schedule.define_method("periods_on", method!(Schedule::periods_on, 1))?;
    schedule.define_method("date_active?", method!(Schedule::date_active, 1))?;
    schedule.define_method("date_before", method!(Schedule::date_before, 1))?;
    schedule.define_method("date_after", method!(Schedule::date_after, 1))?;
    schedule.define_method("days_before", method!(Schedule::days_before, 2))?;
    schedule.define_method("days_after", method!(Schedule::days_after, 2))?;
    schedule.define_method("dates_between", method!(Schedule::dates_between, 2))?;
    schedule.define_method("weekdays", method!(Schedule::weekdays, 0))?;

    let periods = native.define_class("Periods", ruby.class_object())?;
    periods.define_method("next", method!(Periods::next, 0))?;

    let zone = native.define_class("Zone", ruby.class_object())?;
    zone.define_singleton_method("new", function!(Zone::new, 1))?;
    zone.define_method("offset_info", method!(Zone::offset_info, 1))?;
    zone.define_method("on_date", method!(Zone::on_date, 2))?;

    Ok(())
}
