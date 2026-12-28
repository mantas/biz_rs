# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): reimplemented on the native schedule in place of clavius.

module Biz
  # Business-day calculations over the configured weekdays and holidays,
  # offering the subset of the `clavius` API the gem relied on.
  class Dates

    def initialize(schedule)
      @schedule = schedule
    end

    def weekdays
      schedule.native.weekdays
    end

    def before(date)
      Enumerator.new do |yielder|
        current = date.to_date

        while (current = native.date_before(current))
          yielder << current
        end
      end.lazy
    end

    def after(date)
      Enumerator.new do |yielder|
        current = date.to_date

        while (current = native.date_after(current))
          yielder << current
        end
      end.lazy
    end

    def active?(date)
      native.date_active?(date.to_date)
    end

    def days(number)
      DaysFrom.new(self, number)
    end

    def between(start_date, end_date)
      native.dates_between(start_date.to_date, end_date.to_date)
    end

    protected

    attr_reader :schedule

    def native
      schedule.native
    end

    class DaysFrom

      def initialize(dates, number)
        @dates  = dates
        @number = Integer(number)

        fail ArgumentError, 'negative number' if @number.negative?
      end

      def before(origin)
        dates.send(:native).days_before(number, origin.to_date)
      end

      def after(origin)
        dates.send(:native).days_after(number, origin.to_date)
      end

      private

      attr_reader :dates,
                  :number

    end

  end
end
