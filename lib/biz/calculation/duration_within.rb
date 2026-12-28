# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): delegates to the native schedule.

module Biz
  module Calculation
    class DurationWithin < SimpleDelegator

      def initialize(schedule, calculation_period)
        super(
          Duration.new(
            schedule.native.within(
              calculation_period.start_time,
              calculation_period.end_time
            )
          )
        )
      end

    end
  end
end
