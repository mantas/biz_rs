use jiff::{
    Timestamp, Zoned,
    civil::{Date, DateTime},
    tz::{AmbiguousOffset, TimeZone},
};

use crate::{date, day_time::DayTime, time, week::Week, week_time::WeekTime};

/// Conversions between local civil times in one time zone and instants.
///
/// This is the counterpart of the Ruby gem's `Biz::Time` instances.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    time_zone: TimeZone,
}

impl Zone {
    /// A converter for the given time zone.
    pub fn new(time_zone: TimeZone) -> Zone {
        Zone { time_zone }
    }

    /// The time zone converted into.
    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    /// The instant expressed in the time zone.
    pub fn local(&self, time: Timestamp) -> Zoned {
        time.to_zoned(self.time_zone.clone())
    }

    /// The instant at which the local time of day occurs on the date.
    ///
    /// A time inside a daylight-saving gap is moved an hour later, as many
    /// times as it takes to leave the gap. A time that occurs twice resolves
    /// to its earlier occurrence, the one with the larger UTC offset,
    /// whatever the zone data flags as daylight saving time; see the crate
    /// documentation for how this relates to the gem. Dates past the end of
    /// the representable range clamp to [`HEAT_DEATH`](time::HEAT_DEATH),
    /// and before it to [`BIG_BANG`](time::BIG_BANG).
    pub fn on_date(&self, date: Date, day_time: DayTime) -> Timestamp {
        resolve(&self.time_zone, date, day_time).0
    }

    /// The instant at which the week time occurs during the week.
    pub fn during_week(&self, week: Week, week_time: WeekTime) -> Timestamp {
        resolve_during_week(&self.time_zone, week, week_time).0
    }
}

/// [`Zone::on_date`], together with the date the instant falls on in the
/// time zone. That is the date asked for unless the time of day is endnight
/// or a daylight-saving gap pushed it past midnight.
pub(crate) fn resolve(time_zone: &TimeZone, date: Date, day_time: DayTime) -> (Timestamp, Date) {
    let dated = |time: Timestamp| (time, time::local_date(time, time_zone));

    let mut date = date;
    let mut day_time = day_time;

    // No real gap lasts anywhere near this long; the bound only guards
    // against pathological zone data.
    for _ in 0..time::DAY_HOURS {
        let Some(datetime) = civil_datetime(date, day_time) else {
            return dated(time::HEAT_DEATH);
        };

        let ambiguous = time_zone.to_ambiguous_timestamp(datetime);

        match ambiguous.offset() {
            AmbiguousOffset::Gap { .. } => {
                date = date::for_dst(date, day_time);
                day_time = day_time.for_dst();
            }
            AmbiguousOffset::Unambiguous { .. } | AmbiguousOffset::Fold { .. } => {
                return match ambiguous.earlier() {
                    Ok(time) => (time, datetime.date()),
                    Err(_) => dated(clamp(datetime)),
                };
            }
        }
    }

    let datetime = civil_datetime(date, day_time).unwrap_or(DateTime::MAX);

    dated(
        time_zone
            .to_ambiguous_timestamp(datetime)
            .compatible()
            .unwrap_or_else(|_| clamp(datetime)),
    )
}

/// [`Zone::during_week`], together with the date the instant falls on in the
/// time zone.
pub(crate) fn resolve_during_week(
    time_zone: &TimeZone,
    week: Week,
    week_time: WeekTime,
) -> (Timestamp, Date) {
    resolve(
        time_zone,
        date::add_days(week.start_date(), week_time.wday()),
        week_time.day_time(),
    )
}

/// `None` only for endnight on the last representable date.
fn civil_datetime(date: Date, day_time: DayTime) -> Option<DateTime> {
    if day_time == DayTime::ENDNIGHT {
        return date.tomorrow().ok().map(|next| next.at(0, 0, 0, 0));
    }

    let component = |value: i64| i8::try_from(value).expect("day time components fit in an i8");

    Some(date.at(
        component(day_time.hour()),
        component(day_time.minute()),
        component(day_time.second()),
        0,
    ))
}

fn clamp(datetime: DateTime) -> Timestamp {
    if datetime.year() > 0 {
        time::HEAT_DEATH
    } else {
        time::BIG_BANG
    }
}
