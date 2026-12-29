# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): periods come from the native schedule and carry its time
# zone.

module Biz
  module Periods
    class Abstract < SimpleDelegator

      def initialize(schedule, origin)
        @schedule = schedule
        @origin   = origin

        super(periods)
      end

      def timeline
        Timeline::Proxy.new(self)
      end

      private

      attr_reader :schedule,
                  :origin

      def periods
        Enumerator.new do |yielder|
          native = native_periods

          while (period = native.next)
            yielder << TimeSegment.new(*period, schedule.time_zone)
          end
        end.lazy
      end

    end
  end
end
