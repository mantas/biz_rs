# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): loads the native extension and drops the clavius dependency.

require 'date'
require 'delegate'
require 'forwardable'

require 'tzinfo'

require 'biz_rs/version'
require 'biz_rs/native'

module Biz
  class << self

    extend Forwardable

    def configure(&config)
      Thread.current[:biz_schedule] = Schedule.new(&config)
    end

    delegate %i[
      intervals
      holidays
      time_zone
      periods
      date
      dates
      time
      within
      in_hours?
      business_hours?
      on_break?
      on_holiday?
    ] => :schedule

    private

    def schedule
      Thread.current[:biz_schedule] or
        fail Error::Configuration, "#{name} not configured"
    end

  end
end

require 'biz/date'
require 'biz/time'

require 'biz/calculation'
require 'biz/configuration'
require 'biz/dates'
require 'biz/day_of_week'
require 'biz/day_time'
require 'biz/duration'
require 'biz/error'
require 'biz/holiday'
require 'biz/interval'
require 'biz/periods'
require 'biz/schedule'
require 'biz/timeline'
require 'biz/time_segment'
require 'biz/week'
require 'biz/week_time'
require 'biz/validation'
require 'biz/version'
