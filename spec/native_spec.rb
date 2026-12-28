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
