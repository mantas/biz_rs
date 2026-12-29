use std::collections::BTreeMap;

use jiff::{civil::Date, tz::TimeZone};

use crate::{
    dates::Dates,
    day_of_week::DayOfWeek,
    day_time::DayTime,
    error::Error,
    holiday::Holiday,
    interval::Interval,
    schedule::Schedule,
    time_segment::TimeSegment,
    validation,
    week_time::WeekTime,
    zone::{self, Zone},
};

/// Business hours per day of the week, as `start => end` timestamps in
/// `HH:MM` or `HH:MM:SS` format.
pub type Hours = BTreeMap<DayOfWeek, BTreeMap<String, String>>;

/// Date-based periods (shifts or breaks), as `start => end` timestamps in
/// `HH:MM` or `HH:MM:SS` format.
pub type DateHours = BTreeMap<Date, BTreeMap<String, String>>;

#[derive(Clone, Debug)]
enum TimeZoneSpec {
    Name(String),
    Zone(TimeZone),
}

/// Collects the settings of a schedule.
///
/// Hours default to Monday through Friday, `09:00` to `17:00`, and the time
/// zone to UTC; shifts, breaks and holidays default to none. Hours, shifts
/// and breaks accumulate across calls; use the `set_*` methods to replace
/// them wholesale.
#[derive(Clone, Debug, Default)]
pub struct Builder {
    hours: Option<Hours>,
    shifts: DateHours,
    breaks: DateHours,
    holidays: Vec<Date>,
    time_zone: Option<TimeZoneSpec>,
}

impl Builder {
    /// A builder with every setting at its default.
    pub fn new() -> Builder {
        Builder::default()
    }

    /// Adds business hours on a day of the week.
    pub fn hours<D, I, S, E>(mut self, day: D, periods: I) -> Builder
    where
        D: Into<DayOfWeek>,
        I: IntoIterator<Item = (S, E)>,
        S: Into<String>,
        E: Into<String>,
    {
        self.hours
            .get_or_insert_with(BTreeMap::new)
            .entry(day.into())
            .or_default()
            .extend(
                periods
                    .into_iter()
                    .map(|(start, end)| (start.into(), end.into())),
            );
        self
    }

    /// Replaces all business hours.
    pub fn set_hours(mut self, hours: Hours) -> Builder {
        self.hours = Some(hours);
        self
    }

    /// Adds shifts on a date; a date with shifts uses them instead of its
    /// weekly hours.
    pub fn shifts<I, S, E>(mut self, date: Date, periods: I) -> Builder
    where
        I: IntoIterator<Item = (S, E)>,
        S: Into<String>,
        E: Into<String>,
    {
        extend_date_hours(&mut self.shifts, date, periods);
        self
    }

    /// Replaces all shifts.
    pub fn set_shifts(mut self, shifts: DateHours) -> Builder {
        self.shifts = shifts;
        self
    }

    /// Adds breaks on a date; business time overlapping a break is inactive.
    pub fn breaks<I, S, E>(mut self, date: Date, periods: I) -> Builder
    where
        I: IntoIterator<Item = (S, E)>,
        S: Into<String>,
        E: Into<String>,
    {
        extend_date_hours(&mut self.breaks, date, periods);
        self
    }

    /// Replaces all breaks.
    pub fn set_breaks(mut self, breaks: DateHours) -> Builder {
        self.breaks = breaks;
        self
    }

    /// Adds a holiday.
    pub fn holiday(mut self, date: Date) -> Builder {
        self.holidays.push(date);
        self
    }

    /// Adds holidays.
    pub fn holidays<I>(mut self, dates: I) -> Builder
    where
        I: IntoIterator<Item = Date>,
    {
        self.holidays.extend(dates);
        self
    }

    /// Replaces all holidays.
    pub fn set_holidays(mut self, holidays: Vec<Date>) -> Builder {
        self.holidays = holidays;
        self
    }

    /// Sets the time zone by IANA name, such as `America/Los_Angeles`.
    pub fn time_zone(mut self, name: impl Into<String>) -> Builder {
        self.time_zone = Some(TimeZoneSpec::Name(name.into()));
        self
    }

    /// Sets the time zone.
    pub fn with_time_zone(mut self, time_zone: TimeZone) -> Builder {
        self.time_zone = Some(TimeZoneSpec::Zone(time_zone));
        self
    }

    /// Validates the settings and compiles them into a configuration.
    pub fn configuration(self) -> Result<Configuration, Error> {
        let time_zone = match self.time_zone {
            None => TimeZone::UTC,
            Some(TimeZoneSpec::Zone(time_zone)) => time_zone,
            Some(TimeZoneSpec::Name(name)) => TimeZone::get(&name).map_err(|error| {
                Error::configuration(format!("invalid time zone `{name}`: {error}"))
            })?,
        };

        let raw = Raw {
            hours: self.hours.unwrap_or_else(default_hours),
            shifts: self.shifts,
            breaks: self.breaks,
            holidays: self.holidays,
            time_zone,
        };

        Configuration::compile(raw)
    }

    /// Validates the settings and builds a schedule.
    pub fn build(self) -> Result<Schedule, Error> {
        self.configuration().map(Schedule::new)
    }
}

fn extend_date_hours<I, S, E>(date_hours: &mut DateHours, date: Date, periods: I)
where
    I: IntoIterator<Item = (S, E)>,
    S: Into<String>,
    E: Into<String>,
{
    date_hours.entry(date).or_default().extend(
        periods
            .into_iter()
            .map(|(start, end)| (start.into(), end.into())),
    );
}

fn default_hours() -> Hours {
    [
        DayOfWeek::Mon,
        DayOfWeek::Tue,
        DayOfWeek::Wed,
        DayOfWeek::Thu,
        DayOfWeek::Fri,
    ]
    .into_iter()
    .map(|day| {
        (
            day,
            BTreeMap::from([("09:00".to_owned(), "17:00".to_owned())]),
        )
    })
    .collect()
}

#[derive(Clone, Debug)]
struct Raw {
    hours: Hours,
    shifts: DateHours,
    breaks: DateHours,
    holidays: Vec<Date>,
    time_zone: TimeZone,
}

/// The validated, compiled settings of a schedule.
#[derive(Clone, Debug)]
pub struct Configuration {
    raw: Raw,
    zone: Zone,
    intervals: Vec<Interval>,
    shifts: Vec<TimeSegment>,
    breaks: Vec<TimeSegment>,
    holidays: Vec<Holiday>,
    weekdays: Vec<DayOfWeek>,
    dates: Dates,
}

impl Configuration {
    /// A builder with every setting at its default.
    pub fn builder() -> Builder {
        Builder::new()
    }

    fn compile(raw: Raw) -> Result<Configuration, Error> {
        let zone = Zone::new(raw.time_zone.clone());

        let mut intervals = raw
            .hours
            .iter()
            .map(|(day, hours)| weekday_intervals(*day, hours, &raw.time_zone))
            .collect::<Result<Vec<_>, _>>()?
            .concat();
        intervals.sort();

        let weekdays = raw.hours.keys().copied().collect();

        let mut shifts = date_periods(&raw.shifts, &zone)?;
        shifts.sort();

        let mut breaks = date_periods(&raw.breaks, &zone)?;
        breaks.sort();

        let mut holidays: Vec<Holiday> = Vec::new();
        for date in &raw.holidays {
            if !holidays.iter().any(|holiday| holiday.date() == *date) {
                holidays.push(Holiday::new(*date, raw.time_zone.clone()));
            }
        }
        holidays.sort();

        let dates = Dates::from_parts(weekdays_of(&raw.hours), holidays.iter().map(Holiday::date));

        let configuration = Configuration {
            raw,
            zone,
            intervals,
            shifts,
            breaks,
            holidays,
            weekdays,
            dates,
        };

        validation::perform(&configuration)?;

        Ok(configuration)
    }

    /// The weekly business hours, in chronological order.
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }

    /// The date-based shifts, in chronological order.
    pub fn shifts(&self) -> &[TimeSegment] {
        &self.shifts
    }

    /// The breaks, in chronological order.
    pub fn breaks(&self) -> &[TimeSegment] {
        &self.breaks
    }

    /// The holidays, in chronological order and without duplicates.
    pub fn holidays(&self) -> &[Holiday] {
        &self.holidays
    }

    /// The time zone the hours are in.
    pub fn time_zone(&self) -> &TimeZone {
        &self.raw.time_zone
    }

    /// The days of the week with configured hours.
    pub fn weekdays(&self) -> &[DayOfWeek] {
        &self.weekdays
    }

    /// Business-day calculations over the configured weekdays and holidays.
    pub fn dates(&self) -> &Dates {
        &self.dates
    }

    /// Local-time conversions for the configured time zone.
    pub fn zone(&self) -> &Zone {
        &self.zone
    }

    /// A builder holding the raw settings this configuration was built from.
    pub fn to_builder(&self) -> Builder {
        Builder {
            hours: Some(self.raw.hours.clone()),
            shifts: self.raw.shifts.clone(),
            breaks: self.raw.breaks.clone(),
            holidays: self.raw.holidays.clone(),
            time_zone: Some(TimeZoneSpec::Zone(self.raw.time_zone.clone())),
        }
    }

    /// The configuration both schedules agree on: intersected hours, the
    /// union of breaks and holidays, this configuration's time zone and no
    /// shifts.
    ///
    /// Fails when the hours do not overlap at all.
    pub fn intersect(&self, other: &Configuration) -> Result<Configuration, Error> {
        let intervals: Vec<Interval> = self
            .intervals
            .iter()
            .flat_map(|interval| {
                other
                    .intervals
                    .iter()
                    .map(move |other_interval| interval.intersection(other_interval))
            })
            .filter(|interval| !interval.is_empty())
            .collect();

        let mut breaks = DateHours::new();
        for configured in [&self.raw.breaks, &other.raw.breaks] {
            for (date, periods) in configured {
                breaks.entry(*date).or_default().extend(
                    periods
                        .iter()
                        .map(|(start, end)| (start.clone(), end.clone())),
                );
            }
        }

        Builder {
            hours: Some(Interval::to_hours(&intervals)),
            shifts: DateHours::new(),
            breaks,
            holidays: self
                .raw
                .holidays
                .iter()
                .chain(&other.raw.holidays)
                .copied()
                .collect(),
            time_zone: Some(TimeZoneSpec::Zone(self.raw.time_zone.clone())),
        }
        .configuration()
    }
}

impl Default for Configuration {
    fn default() -> Configuration {
        Builder::new()
            .configuration()
            .expect("the default configuration is valid")
    }
}

fn weekday_intervals(
    day: DayOfWeek,
    hours: &BTreeMap<String, String>,
    time_zone: &TimeZone,
) -> Result<Vec<Interval>, Error> {
    hours
        .iter()
        .map(|(start, end)| {
            Ok(Interval::new(
                WeekTime::start(day.start_minute() + DayTime::from_timestamp(start)?.day_minute()),
                WeekTime::end(day.start_minute() + DayTime::from_timestamp(end)?.day_minute()),
                time_zone.clone(),
            ))
        })
        .collect()
}

fn date_periods(date_hours: &DateHours, zone: &Zone) -> Result<Vec<TimeSegment>, Error> {
    date_hours
        .iter()
        .flat_map(|(date, periods)| periods.iter().map(move |period| (*date, period)))
        .map(|(date, (start, end))| {
            let time_zone = zone.time_zone();
            let (start_time, start_date) =
                zone::resolve(time_zone, date, DayTime::from_timestamp(start)?);
            let (end_time, _) = zone::resolve(time_zone, date, DayTime::from_timestamp(end)?);

            Ok(TimeSegment::dated(
                start_time,
                end_time,
                time_zone.clone(),
                start_date,
            ))
        })
        .collect()
}

fn weekdays_of(hours: &Hours) -> impl Iterator<Item = DayOfWeek> + '_ {
    hours.keys().copied()
}
