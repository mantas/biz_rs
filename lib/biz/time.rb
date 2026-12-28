# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): conversions run on the native zone.

module Biz
  class Time

    MINUTE_SECONDS = 60
    HOUR_MINUTES   = 60
    DAY_HOURS      = 24
    WEEK_DAYS      = 7

    HOUR_SECONDS = HOUR_MINUTES * MINUTE_SECONDS
    DAY_SECONDS  = DAY_HOURS * HOUR_SECONDS

    DAY_MINUTES  = DAY_HOURS * HOUR_MINUTES
    WEEK_MINUTES = WEEK_DAYS * DAY_MINUTES

    BIG_BANG   = ::Time.new(-100_000_000).freeze
    HEAT_DEATH = ::Time.new(100_000_000).freeze

    private_constant :MINUTE_SECONDS,
                     :HOUR_MINUTES,
                     :DAY_HOURS,
                     :WEEK_DAYS,
                     :HOUR_SECONDS,
                     :DAY_SECONDS,
                     :DAY_MINUTES,
                     :WEEK_MINUTES,
                     :BIG_BANG,
                     :HEAT_DEATH

    def self.minute_seconds
      MINUTE_SECONDS
    end

    def self.hour_minutes
      HOUR_MINUTES
    end

    def self.day_hours
      DAY_HOURS
    end

    def self.week_days
      WEEK_DAYS
    end

    def self.hour_seconds
      HOUR_SECONDS
    end

    def self.day_seconds
      DAY_SECONDS
    end

    def self.day_minutes
      DAY_MINUTES
    end

    def self.week_minutes
      WEEK_MINUTES
    end

    def self.big_bang
      BIG_BANG
    end

    def self.heat_death
      HEAT_DEATH
    end

    # Accepts a TZInfo time zone, an ActiveSupport time zone or an IANA
    # identifier. Only the identifier is used: every conversion runs on the
    # native side, with the same time-zone data as the calculations.
    def initialize(time_zone)
      @time_zone = time_zone
    end

    # The instant as a TZInfo::TimeWithOffset, as the gem returns, built from
    # the native zone's offset data.
    def local(time)
      utc_offset, _dst, abbreviation, std_offset = native.offset_info(time)

      TZInfo::TimeWithOffset
        .at(time.to_time)
        .set_timezone_offset(
          TZInfo::TimezoneOffset.new(utc_offset - std_offset, std_offset, abbreviation)
        )
    end

    def on_date(date, day_time)
      native.on_date(date, day_time.day_second)
    end

    def during_week(week, week_time)
      on_date(week.start_date + week_time.wday, week_time.day_time)
    end

    # The native zone cannot be dumped; it is looked up again on first use.
    def marshal_dump
      time_zone
    end

    def marshal_load(time_zone)
      @time_zone = time_zone
    end

    private

    attr_reader :time_zone

    def native
      @native ||= Native::Zone.new(time_zone)
    end

  end
end
