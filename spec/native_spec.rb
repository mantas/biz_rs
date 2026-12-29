# frozen_string_literal: true

RSpec.describe Biz::Native do
  subject(:schedule) {
    Biz::Schedule.new do |config|
      config.hours     = {mon: {'09:00' => '17:00'}, fri: {'09:00' => '17:00'}}
      config.breaks    = {Date.new(2006, 1, 2) => {'12:00' => '13:00'}}
      config.holidays  = [Date.new(2006, 1, 6)]
      config.time_zone = 'America/New_York'
    end
  }

  it 'backs the schedule with a native schedule' do
    expect(schedule.native).to be_a Biz::Native::Schedule
  end

  it 'accepts a TZInfo time zone object' do
    configured = Biz::Schedule.new do |config|
      config.time_zone = TZInfo::Timezone.get('America/Los_Angeles')
    end

    expect(configured.time(0, :hours).after(Time.utc(2006, 1, 2))).to eq(
      Time.utc(2006, 1, 2, 17)
    )
  end

  it 'accepts anything responding to #to_time as a time' do
    time_like = Class.new do
      def to_time
        Time.utc(2006, 1, 2, 10, 30)
      end
    end.new

    # 10:30 UTC is before 09:00 in New York; business time starts 14:00 UTC.
    expect(schedule.time(1, :hour).after(time_like)).to eq(
      Time.utc(2006, 1, 2, 15)
    )
  end

  it 'returns UTC times with sub-second precision preserved' do
    result = schedule.time(1, :second).after(Time.utc(2006, 1, 2, 15, 0, 0.5r))

    expect(result).to be_utc
    expect(result).to eq Time.utc(2006, 1, 2, 15, 0, 1.5r)
  end

  context 'when a break timestamp is malformed' do
    subject(:schedule) {
      Biz::Schedule.new do |config|
        config.breaks = {Date.new(2006, 1, 2) => {'noon' => '13:00'}}
      end
    }

    it 'builds the schedule' do
      expect { schedule }.not_to raise_error
    end

    it 'raises a configuration error when a calculation first needs it' do
      expect {
        schedule.in_hours?(Time.utc(2006, 1, 2, 12))
      }.to raise_error Biz::Error::Configuration, /invalid timestamp/
    end

    it 'raises a configuration error when the breaks are read' do
      expect { schedule.breaks }.to raise_error Biz::Error::Configuration
    end
  end

  context 'when a shift timestamp is past the end of the day' do
    subject(:schedule) {
      Biz::Schedule.new do |config|
        config.shifts = {Date.new(2006, 1, 2) => {'09:00' => '25:00'}}
      end
    }

    it 'raises an argument error when a calculation first needs it' do
      expect {
        schedule.time(1, :hour).after(Time.utc(2006, 1, 2, 12))
      }.to raise_error ArgumentError, 'second not within a day'
    end
  end

  context 'when the time zone is unknown' do
    subject(:schedule) {
      Biz::Schedule.new do |config| config.time_zone = 'Mars/Olympus_Mons' end
    }

    it 'builds the schedule' do
      expect { schedule }.not_to raise_error
    end

    it 'raises a configuration error when a calculation first needs it' do
      expect {
        schedule.time(1, :hour).after(Time.utc(2006, 1, 2, 12))
      }.to raise_error Biz::Error::Configuration, /Mars/
    end
  end

  it 'rejects unsupported units' do
    expect {
      schedule.native.time_after(1, :parsec, Time.utc(2006, 1, 2))
    }.to raise_error ArgumentError, 'unsupported unit'
  end

  it 'accepts symbol timestamps' do
    configured = Biz::Schedule.new do |config|
      config.hours  = {mon: {'09:00': '17:00'}}
      config.breaks = {Date.new(2006, 1, 2) => {'12:00': :'13:00'}}
    end

    expect(
      configured.within(Time.utc(2006, 1, 2), Time.utc(2006, 1, 3)).in_hours
    ).to eq 7
  end

  it 'accepts a DateTime as a time' do
    expect(schedule.in_hours?(DateTime.new(2006, 1, 2, 15))).to eq true
  end

  # Date#to_time is midnight in the process time zone, not an instant.
  it 'rejects a date where a time is expected' do
    expect {
      schedule.in_hours?(Date.new(2006, 1, 2))
    }.to raise_error TypeError, 'no implicit conversion of Date into Time'
  end

  context 'when a calculation leaves the supported range' do
    it 'raises a range error for a time outside it' do
      expect {
        schedule.in_hours?(Time.utc(20_000))
      }.to raise_error RangeError, /time out of range.*-9999 to 9999/
    end

    it 'raises a range error for a date outside it' do
      expect {
        schedule.dates.active?(Date.new(40_000, 1, 1))
      }.to raise_error RangeError, /date out of range.*-9999 to 9999/
    end

    it 'raises a range error for a result after it' do
      expect {
        schedule.time(10**12, :hours).after(Time.utc(2006, 1, 2))
      }.to raise_error RangeError, /result out of range/
    end

    it 'raises a range error for a result before it' do
      expect {
        schedule.time(10**12, :hours).before(Time.utc(2006, 1, 2))
      }.to raise_error RangeError, /result out of range/
    end
  end

  describe 'marshalling' do
    let(:time) { Time.utc(2006, 1, 2, 15) }

    it 'round-trips a schedule that has not calculated yet' do
      copy = Marshal.load(Marshal.dump(schedule))

      expect(copy.time(4, :hours).after(time)).to eq Time.utc(2006, 1, 2, 20)
    end

    it 'round-trips a schedule that has calculated' do
      schedule.time(4, :hours).after(time)
      schedule.breaks
      schedule.holidays.map(&:to_time_segment)

      copy = Marshal.load(Marshal.dump(schedule))

      expect(copy.time(4, :hours).after(time)).to eq Time.utc(2006, 1, 2, 20)
      expect(copy.intervals).to eq schedule.intervals
      expect(copy.breaks).to eq schedule.breaks
      expect(copy.holidays).to eq schedule.holidays
    end

    it 'round-trips a zone that has converted' do
      zone = Biz::Time.new('Europe/Berlin')
      zone.local(time)

      expect(Marshal.load(Marshal.dump(zone)).local(time).hour).to eq 16
    end
  end

  it 'stays usable once made Ractor-shareable' do
    skip 'Ractor is not available' unless defined?(Ractor)

    schedule.in_hours?(Time.utc(2006, 1, 2, 15))

    expect(
      Ractor.make_shareable(schedule).in_hours?(Time.utc(2006, 1, 2, 15))
    ).to eq true
  end

  describe 'a shift outside UTC' do
    # Monday 08:00 in Tokyo is still Sunday in UTC, Monday 09:00 is not.
    let(:monday) { Date.new(2026, 1, 5) }

    subject(:schedule) {
      Biz::Schedule.new do |config|
        config.hours     = {mon: {'09:00' => '17:00'}, tue: {'09:00' => '17:00'}}
        config.shifts    = {monday => {'08:00' => '10:00'}}
        config.time_zone = 'Asia/Tokyo'
      end
    }

    let(:shift) {
      Biz::TimeSegment.new(Time.utc(2026, 1, 4, 23), Time.utc(2026, 1, 5, 1))
    }

    it 'replaces the weekly hours of its date in the time zone' do
      expect(schedule.periods.on(monday).to_a).to eq [shift]
      expect(schedule.periods.on(monday + 1).to_a).to eq [
        Biz::TimeSegment.new(Time.utc(2026, 1, 6), Time.utc(2026, 1, 6, 8))
      ]
    end

    it 'does not count the replaced hours' do
      expect(
        schedule.within(Time.utc(2026, 1, 4, 15), Time.utc(2026, 1, 5, 15))
      ).to eq Biz::Duration.hours(2)
      expect(schedule.in_hours?(Time.utc(2026, 1, 5, 3))).to eq false
      expect(schedule.time(3, :hours).after(Time.utc(2026, 1, 4, 15))).to eq(
        Time.utc(2026, 1, 6, 1)
      )
    end

    it 'replaces the hours walking backwards too' do
      expect(schedule.periods.before(Time.utc(2026, 1, 5, 15)).first).to eq(
        shift
      )
    end

    it 'leaves the hours of the next day alone' do
      around_the_clock = Biz::Schedule.new do |config|
        config.hours     = %i[sun mon tue wed thu fri sat].to_h { |day|
          [day, {'00:00' => '24:00'}]
        }
        config.shifts    = {Date.new(2026, 1, 7) => {'10:00' => '18:00'}}
        config.time_zone = 'Europe/Moscow'
      end

      expect(
        around_the_clock.within(Time.utc(2026, 1, 6, 21), Time.utc(2026, 1, 8, 21))
      ).to eq Biz::Duration.hours(8 + 24)
    end
  end

  describe Biz::TimeSegment do
    let(:time_zone)  { TZInfo::Timezone.get('Asia/Tokyo') }
    let(:start_time) { Time.utc(2026, 1, 4, 23) }
    let(:end_time)   { Time.utc(2026, 1, 6, 1) }

    subject(:time_segment) {
      described_class.new(start_time, end_time, time_zone)
    }

    it 'returns the date it starts on in its time zone' do
      expect(time_segment.date).to eq Date.new(2026, 1, 5)
    end

    it 'returns the date of the start time without a time zone' do
      expect(described_class.new(start_time, end_time).date).to eq(
        Date.new(2026, 1, 4)
      )
    end

    it 'returns the date when frozen' do
      expect(time_segment.freeze.date).to eq Date.new(2026, 1, 5)
    end

    it 'leaves the time zone out of comparisons' do
      expect(time_segment).to eq described_class.new(start_time, end_time)
    end

    it 'keeps the time zone in an intersection' do
      intersection =
        time_segment & described_class.new(Time.utc(2026, 1, 5, 16), end_time + 1)

      expect(intersection.time_zone).to eq time_zone
      expect(intersection.date).to eq Date.new(2026, 1, 6)
    end

    it 'takes the time zone of the other segment when it has none' do
      intersection = described_class.after(Time.utc(2026, 1, 5, 16)) & time_segment

      expect(intersection.time_zone).to eq time_zone
      expect(intersection.date).to eq Date.new(2026, 1, 6)
    end

    it 'keeps the time zone in a difference' do
      difference =
        time_segment /
        described_class.new(Time.utc(2026, 1, 5, 3), Time.utc(2026, 1, 5, 16))

      expect(difference.map(&:time_zone)).to eq [time_zone, time_zone]
      expect(difference.map(&:date)).to eq [
        Date.new(2026, 1, 5),
        Date.new(2026, 1, 6)
      ]
    end

    it 'gives the time zone of the schedule to its segments' do
      schedule = Biz::Schedule.new do |config|
        config.hours     = {mon: {'08:00' => '17:00'}}
        config.shifts    = {Date.new(2026, 1, 6) => {'08:00' => '10:00'}}
        config.breaks    = {Date.new(2026, 1, 5) => {'08:00' => '08:30'}}
        config.holidays  = [Date.new(2026, 1, 12)]
        config.time_zone = 'Asia/Tokyo'
      end

      segments = [
        *schedule.shifts,
        *schedule.breaks,
        *schedule.holidays.map(&:to_time_segment),
        schedule.intervals.first.to_time_segment(Biz::Week.new(1044)),
        schedule.periods.after(Time.utc(2026, 1, 4, 23, 45)).first,
        schedule.periods.before(Time.utc(2026, 1, 5, 0, 15)).first,
        schedule.periods.on(Date.new(2026, 1, 5)).first
      ]

      expect(segments.map { |segment| segment.time_zone.identifier }.uniq).to eq(
        ['Asia/Tokyo']
      )
      expect(segments.map(&:date)).to eq [
        Date.new(2026, 1, 6),
        Date.new(2026, 1, 5),
        Date.new(2026, 1, 12),
        Date.new(2026, 1, 5),
        Date.new(2026, 1, 5),
        Date.new(2026, 1, 5),
        Date.new(2026, 1, 5)
      ]
    end
  end

  describe Biz::Time do
    it 'accepts an IANA identifier' do
      local = Biz::Time.new('America/Los_Angeles').local(Time.utc(2006, 7, 1, 12))

      expect(local).to be_a TZInfo::TimeWithOffset
      expect(local.utc_offset).to eq(-7 * 60 * 60)
      expect(local.zone).to eq 'PDT'
      expect(local.dst?).to eq true
      expect(local).to eq Time.utc(2006, 7, 1, 12)
    end

    it 'derives the daylight-saving part of the offset from the zone data' do
      lord_howe = Biz::Time.new('Australia/Lord_Howe')

      summer = lord_howe.local(Time.utc(2006, 1, 2, 12)).timezone_offset
      expect(summer.utc_total_offset).to eq 11 * 60 * 60
      expect(summer.base_utc_offset).to eq 10 * 60 * 60 + 30 * 60
      expect(summer.std_offset).to eq 30 * 60

      winter = lord_howe.local(Time.utc(2006, 7, 2, 12)).timezone_offset
      expect(winter.base_utc_offset).to eq 10 * 60 * 60 + 30 * 60
      expect(winter.std_offset).to eq 0
    end

    it 'matches the offsets TZInfo derives from the same zone data' do
      instants = [Time.utc(1975, 6, 1), Time.utc(2006, 1, 2, 12), Time.utc(2006, 7, 2, 12), Time.utc(2030, 7, 1)]

      %w[America/Los_Angeles Australia/Lord_Howe Europe/Dublin Africa/Casablanca Asia/Kolkata
         Antarctica/Troll America/Sao_Paulo Pacific/Chatham].each do |identifier|
        time_zone = TZInfo::Timezone.get(identifier)

        instants.each do |instant|
          expect(Biz::Time.new(identifier).local(instant).timezone_offset).to eq(
            time_zone.period_for_utc(instant).offset
          ), "#{identifier} at #{instant}"
        end
      end
    end

    it 'keeps sub-second precision in local times' do
      local = Biz::Time.new('Europe/Berlin').local(Time.utc(2006, 1, 1, 12, 0, 0.75r))

      expect(local.subsec).to eq 0.75r
      expect(local.zone).to eq 'CET'
      expect(local.dst?).to eq false
    end

    it 'does not convert the given time in place' do
      given = Time.utc(2006, 1, 2, 20).localtime('+02:00')
      schedule.time(30, :minutes).after(given)

      expect(given.utc_offset).to eq(2 * 60 * 60)
    end

    it 'accepts a TZInfo time zone' do
      expect(Biz::Time.new(TZInfo::Timezone.get('Asia/Tokyo')).local(Time.utc(2006, 7, 1, 12)).hour).to eq 21
    end

    it 'converts a date and day time with the same data as the calculations' do
      zone = Biz::Time.new('Europe/Berlin')
      date = Date.new(2026, 3, 29)

      expect(zone.on_date(date, Biz::DayTime.new(day_second(hour: 2, min: 30)))).to eq(
        Time.utc(2026, 3, 29, 1, 30)
      )
      expect(schedule.periods.on(Date.new(2006, 1, 2)).first.start_time).to eq(
        schedule.time(0, :hours).after(schedule.in_zone.on_date(Date.new(2006, 1, 2), Biz::DayTime.midnight))
      )
    end

    it 'raises a configuration error for an unknown time zone' do
      expect {
        Biz::Time.new('Mars/Olympus_Mons').local(Time.utc(2006, 1, 1))
      }.to raise_error Biz::Error::Configuration, /Mars/
    end
  end

  describe Biz::Dates do
    subject(:dates) { schedule.dates }

    it 'lists the configured weekdays' do
      expect(dates.weekdays).to eq %i[mon fri]
    end

    it 'walks backwards and forwards over business days' do
      expect(dates.before(Date.new(2006, 1, 9)).first(2)).to eq [
        Date.new(2006, 1, 2),
        Date.new(2005, 12, 30)
      ]
      expect(dates.after(Date.new(2006, 1, 2)).first(2)).to eq [
        Date.new(2006, 1, 9),
        Date.new(2006, 1, 13)
      ]
    end

    it 'knows which dates are active' do
      expect(dates.active?(Date.new(2006, 1, 2))).to eq true
      expect(dates.active?(Date.new(2006, 1, 6))).to eq false
      expect(dates.active?(Time.utc(2006, 1, 3))).to eq false
    end

    it 'moves by business days' do
      expect(dates.days(2).after(Date.new(2006, 1, 2))).to eq Date.new(2006, 1, 13)
      expect(dates.days(0).before(Date.new(2006, 1, 8))).to eq Date.new(2006, 1, 2)
      expect { dates.days(-1) }.to raise_error ArgumentError
    end

    it 'lists business days between two dates' do
      expect(dates.between(Date.new(2006, 1, 2), Date.new(2006, 1, 14))).to eq [
        Date.new(2006, 1, 2),
        Date.new(2006, 1, 9),
        Date.new(2006, 1, 13)
      ]
    end
  end
end
