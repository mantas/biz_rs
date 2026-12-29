# frozen_string_literal: true

# Runs the cases produced by script/differential through one implementation
# and prints the results as JSON. Not meant to be run by hand.
#
#   ruby script/differential_worker.rb native cases.json
#   ruby script/differential_worker.rb oracle cases.json   # the biz gem, or BIZ_ORACLE_LIB

require 'date'
require 'json'

implementation, cases_path = ARGV

case implementation
when 'native'
  $LOAD_PATH.unshift(File.expand_path('../lib', __dir__))
when 'oracle'
  if ENV['BIZ_ORACLE_LIB']
    $LOAD_PATH.unshift(File.expand_path(ENV['BIZ_ORACLE_LIB']))
  else
    gem 'biz'
  end
else
  abort "unknown implementation #{implementation.inspect}"
end

require 'biz'

module Serialize
  module_function

  def time(value)
    {
      'r'     => value.to_r.to_s,
      'off'   => value.utc_offset,
      'zone'  => value.zone.to_s,
      'class' => value.class.name
    }
  end

  def segment(value)
    [time(value.start_time), time(value.end_time)]
  end

  def call
    yield
  rescue StandardError => e
    {'error' => e.class.name, 'message' => e.message}
  end
end

def parse_time(value)
  Time.at(Rational(value)).utc
end

def build(config)
  Biz::Schedule.new do |c|
    c.hours     = config['hours'].to_h { |day, hours| [day.to_sym, hours] }
    c.shifts    = config['shifts'].to_h { |date, hours| [Date.iso8601(date), hours] }
    c.breaks    = config['breaks'].to_h { |date, hours| [Date.iso8601(date), hours] }
    c.holidays  = config['holidays'].map { |date| Date.iso8601(date) }
    c.time_zone = config['time_zone']
  end
end

def run_query(schedule, query)
  args = query['args']

  case query['op']
  when 'after'
    Serialize.time(schedule.time(args[0], args[1].to_sym).after(parse_time(args[2])))
  when 'before'
    Serialize.time(schedule.time(args[0], args[1].to_sym).before(parse_time(args[2])))
  when 'within'
    schedule.within(parse_time(args[0]), parse_time(args[1])).in_seconds
  when 'in_hours?', 'on_break?', 'on_holiday?'
    schedule.public_send(query['op'], parse_time(args[0]))
  when 'local'
    Serialize.time(schedule.in_zone.local(parse_time(args[0])))
  when 'periods_after'
    schedule.periods.after(parse_time(args[0])).take(args[1]).to_a.map { |p| Serialize.segment(p) }
  when 'periods_before'
    schedule.periods.before(parse_time(args[0])).take(args[1]).to_a.map { |p| Serialize.segment(p) }
  when 'periods_on'
    schedule.periods.on(Date.iso8601(args[0])).to_a.map { |p| Serialize.segment(p) }
  when 'days_after'
    schedule.dates.days(args[0]).after(Date.iso8601(args[1]))&.iso8601
  when 'days_before'
    schedule.dates.days(args[0]).before(Date.iso8601(args[1]))&.iso8601
  when 'date_active?'
    schedule.dates.active?(Date.iso8601(args[0]))
  when 'holidays'
    schedule.holidays.map { |h| Serialize.segment(h.to_time_segment) }
  when 'shifts', 'breaks'
    schedule.public_send(query['op']).map { |s| Serialize.segment(s) }
  when 'hours'
    Biz::Interval.to_hours(schedule.intervals).to_h { |day, hours| [day.to_s, hours] }
  else
    raise ArgumentError, "unknown op #{query['op']}"
  end
end

results = JSON.parse(File.read(cases_path)).map do |kase|
  schedule = Serialize.call { build(kase['config']) }

  if schedule.is_a?(Hash)
    {'build' => schedule}
  else
    {'build' => 'ok', 'queries' => kase['queries'].map { |query| Serialize.call { run_query(schedule, query) } }}
  end
end

# Whether a shift replaces the weekly hours of its date in the schedule's
# time zone. The gem compares the dates in UTC (zendesk/biz#156 is the open
# fix), so there the Monday hours below survive next to the Monday shift.
def local_shift_dates?
  monday = Date.new(2026, 1, 5)

  Biz::Schedule.new { |c|
    c.hours     = {mon: {'09:00' => '17:00'}}
    c.shifts    = {monday => {'08:00' => '10:00'}}
    c.time_zone = 'Asia/Tokyo'
  }.periods.on(monday).count == 1
end

puts JSON.generate(
  'version'           => Biz::VERSION,
  'local_shift_dates' => local_shift_dates?,
  'results'           => results
)
