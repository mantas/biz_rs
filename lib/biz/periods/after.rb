# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): periods come from the native schedule.

module Biz
  module Periods
    class After < Abstract

      def timeline
        super.forward
      end

      private

      def native_periods
        schedule.native.periods_after(origin)
      end

    end
  end
end
