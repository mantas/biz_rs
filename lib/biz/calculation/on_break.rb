# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): delegates to the native schedule.

module Biz
  module Calculation
    class OnBreak

      def initialize(schedule, time)
        @schedule = schedule
        @time     = time
      end

      def result # rubocop:disable Naming/PredicateMethod
        schedule.native.on_break?(time)
      end

      private

      attr_reader :schedule,
                  :time

    end
  end
end
