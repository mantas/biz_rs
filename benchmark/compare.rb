#!/usr/bin/env ruby
# frozen_string_literal: true

# Times the same workloads on the original `biz` gem and on `biz_rs`.
#
#   IMPL=ruby   ruby benchmark/compare.rb   # the installed biz gem, or the
#                                           # checkout's `lib` in BIZ_ORACLE_LIB
#   IMPL=native ruby benchmark/compare.rb   # needs `rake compile` first
#
# `cargo run --release --example bench -p biz` runs the workloads on the
# pure Rust crate.

require 'benchmark'
require 'date'

if ENV['IMPL'] == 'native'
  $LOAD_PATH.unshift(File.expand_path('../lib', __dir__))
  require 'biz'
else
  if ENV['BIZ_ORACLE_LIB']
    $LOAD_PATH.unshift(File.expand_path(ENV['BIZ_ORACLE_LIB']))
  else
    gem 'biz'
  end
  require 'biz'
end

HOLIDAYS = (1..24).map { |n| Date.new(2026, (n % 12) + 1, (n * 7 % 28) + 1) }.uniq
HOURS = {
  mon: {'09:00' => '18:00'}, tue: {'09:00' => '18:00'}, wed: {'09:00' => '18:00'},
  thu: {'09:00' => '18:00'}, fri: {'09:00' => '12:00', '13:00' => '18:00'}
}.freeze
BREAKS = {
  Date.new(2026, 10, 19) => {'10:00' => '10:30'},
  Date.new(2026, 10, 20) => {'15:00' => '16:00'}
}.freeze

def build
  Biz::Schedule.new do |config|
    config.hours     = HOURS
    config.holidays  = HOLIDAYS
    config.breaks    = BREAKS
    config.time_zone = 'Europe/Berlin'
  end
end

schedule = build
start    = Time.utc(2026, 10, 19, 8, 30)
spans    = Array.new(2_000) { |i| (i * 37) % 6_000 + 1 }

workloads = {
  'build schedule x200' =>
    ->(n) { (n / 10).times { build } },
  'time(n, :minutes).after x2000' =>
    ->(n) { spans.first(n).each { |s| schedule.time(s, :minutes).after(start) } },
  'time(n, :minutes).before x2000' =>
    ->(n) { spans.first(n).each { |s| schedule.time(s, :minutes).before(start) } },
  'within(t, t+7d) x2000' =>
    ->(n) { n.times { |i| schedule.within(start + i * 60, start + 7 * 86_400 + i * 60).in_minutes } },
  'in_hours? x2000' =>
    ->(n) { n.times { |i| schedule.in_hours?(start + i * 600) } },
  'time(2, :days).after x2000' =>
    ->(n) { n.times { |i| schedule.time(2, :days).after(start + i * 600) } }
}

# The first calls pay for loading the time-zone database and compiling the
# schedule; steady-state numbers should not include them.
workloads.each_value { |workload| workload.call(100) }

results = workloads.to_h do |name, workload|
  GC.start
  [name, Benchmark.realtime { workload.call(2_000) }]
end

puts "IMPL=#{ENV['IMPL'] || 'ruby'} Biz::VERSION=#{Biz::VERSION}"
results.each { |name, seconds| printf("  %-34s %8.1f ms\n", name, seconds * 1000) }

if ENV['PARITY_FILE']
  File.write(ENV['PARITY_FILE'], spans.first(50).map { |s| schedule.time(s, :minutes).after(start).iso8601 }.join("\n"))
end
