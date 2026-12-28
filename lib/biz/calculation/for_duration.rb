# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): delegates to the native schedule.

module Biz
  module Calculation
    class ForDuration

      UNITS = %i[second seconds minute minutes hour hours day days].freeze

      private_constant :UNITS

      def self.units
        UNITS
      end

      def self.with_unit(schedule, scalar, unit)
        fail ArgumentError, 'unsupported unit' unless UNITS.include?(unit)

        public_send(unit, schedule, scalar)
      end

      def self.unit
        name.split('::').last.downcase.to_sym
      end

      def self.unit_class
        Class.new(self) do
          def before(time)
            schedule.native.time_before(scalar, unit, time)
          end

          def after(time)
            schedule.native.time_after(scalar, unit, time)
          end
        end
      end

      private_class_method :unit_class

      def initialize(schedule, scalar)
        @schedule = schedule
        @scalar   = Integer(scalar)

        fail ArgumentError, 'negative scalar' if @scalar.negative?
      end

      private

      attr_reader :schedule,
                  :scalar

      def unit
        self.class.unit
      end

      UNITS
        .map { |unit| const_set(unit.to_s.capitalize, unit_class) }
        .each do |unit_class|
          define_singleton_method(unit_class.unit) { |schedule, scalar|
            unit_class.new(schedule, scalar)
          }
        end

    end
  end
end
