# frozen_string_literal: true

# Modified from Zendesk's biz gem (https://github.com/zendesk/biz,
# Apache-2.0): a segment carries the time zone of the schedule it belongs
# to, and its date is the date it starts on in that zone.

module Biz
  class TimeSegment

    include Comparable

    def self.before(time)
      new(Time.big_bang, time)
    end

    def self.after(time)
      new(time, Time.heat_death)
    end

    def initialize(start_time, end_time, time_zone = nil)
      @start_time = start_time
      @end_time   = end_time
      @time_zone  = time_zone
    end

    attr_reader :start_time,
                :end_time,
                :time_zone

    # The date the segment starts on in its time zone. A segment without a
    # time zone reads the date off the start time, as the gem does.
    def date
      return @date if defined?(@date)

      date = local_start_time.to_date

      frozen? ? date : @date = date
    end

    def duration
      Duration.new([end_time - start_time, 0].max)
    end

    def endpoints
      [start_time, end_time]
    end

    def empty?
      start_time == end_time
    end

    def disjoint?
      start_time > end_time
    end

    def contains?(time)
      (start_time...end_time).cover?(time)
    end

    def &(other)
      self.class.new(
        [self, other].map(&:start_time).max,
        [self, other].map(&:end_time).min,
        time_zone || other.time_zone
      )
    end

    def /(other)
      [
        self.class.new(start_time, other.start_time, time_zone),
        self.class.new(other.end_time, end_time, time_zone)
      ].reject(&:disjoint?).map { |potential| self & potential }
    end

    private

    def local_start_time
      time_zone ? Time.new(time_zone).local(start_time) : start_time
    end

    def <=>(other)
      return unless other.is_a?(self.class)

      [start_time, end_time] <=> [other.start_time, other.end_time]
    end

  end
end
