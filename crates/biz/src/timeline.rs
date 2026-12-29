use jiff::Timestamp;

use crate::{duration::Duration, time, time_segment::TimeSegment};

/// The direction a sequence of periods runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Forward,
    Backward,
}

/// Walks a sequence of business periods up to a point in time or for an
/// amount of business time.
#[derive(Clone, Debug)]
pub struct Timeline<I> {
    periods: I,
    direction: Direction,
}

impl<I> Timeline<I>
where
    I: Iterator<Item = TimeSegment>,
{
    /// A timeline over periods in the given direction.
    pub fn new(periods: I, direction: Direction) -> Timeline<I> {
        Timeline { periods, direction }
    }

    /// A timeline over chronologically ordered periods.
    pub fn forward(periods: I) -> Timeline<I> {
        Timeline::new(periods, Direction::Forward)
    }

    /// A timeline over reverse-chronologically ordered periods.
    pub fn backward(periods: I) -> Timeline<I> {
        Timeline::new(periods, Direction::Backward)
    }

    /// The direction of the timeline.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// The periods up to the terminus. A period the terminus falls into is
    /// cut at the terminus; a forward timeline whose terminus coincides with
    /// the start of a period yields that period as an empty segment.
    pub fn until(self, terminus: Timestamp) -> Until<I> {
        Until {
            periods: self.periods,
            direction: self.direction,
            terminus,
            done: false,
        }
    }

    /// The periods adding up to the duration. The last period is cut once
    /// the duration is exhausted; a zero duration yields the first moment of
    /// business time as an empty segment.
    pub fn for_duration(self, duration: Duration) -> ForDuration<I> {
        ForDuration {
            periods: self.periods,
            direction: self.direction,
            remaining: duration,
            done: false,
        }
    }
}

/// The iterator returned by [`Timeline::until`].
#[derive(Clone, Debug)]
pub struct Until<I> {
    periods: I,
    direction: Direction,
    terminus: Timestamp,
    done: bool,
}

impl<I> Iterator for Until<I>
where
    I: Iterator<Item = TimeSegment>,
{
    type Item = TimeSegment;

    fn next(&mut self) -> Option<TimeSegment> {
        while !self.done {
            let period = self.periods.next()?;

            let (period, occurred) = match self.direction {
                Direction::Forward => {
                    let period = period.clip(time::BIG_BANG, self.terminus);
                    let occurred = period.start_time() > self.terminus;
                    (period, occurred)
                }
                Direction::Backward => {
                    let period = period.clip(self.terminus, time::HEAT_DEATH);
                    let occurred = period.end_time() <= self.terminus;
                    (period, occurred)
                }
            };

            if occurred {
                self.done = true;
            } else if !period.is_disjoint() {
                return Some(period);
            }
        }

        None
    }
}

/// The iterator returned by [`Timeline::for_duration`].
#[derive(Clone, Debug)]
pub struct ForDuration<I> {
    periods: I,
    direction: Direction,
    remaining: Duration,
    done: bool,
}

impl<I> Iterator for ForDuration<I>
where
    I: Iterator<Item = TimeSegment>,
{
    type Item = TimeSegment;

    fn next(&mut self) -> Option<TimeSegment> {
        while !self.done {
            let period = self.periods.next()?;

            // A forward period that matches the remaining duration exactly is
            // yielded whole, and the walk goes on to yield the empty start of
            // the following period, so the calculated end time is the start of
            // the next business period rather than the end of this one.
            if self.direction == Direction::Forward && period.duration() == self.remaining {
                self.remaining = Duration::ZERO;
                return Some(period);
            }

            let scoped_period = match self.direction {
                Direction::Forward => {
                    let end_time =
                        time::add_seconds(period.start_time(), self.remaining.in_seconds());

                    period.clip(time::BIG_BANG, end_time)
                }
                Direction::Backward => {
                    let start_time =
                        time::add_seconds(period.end_time(), -self.remaining.in_seconds());

                    period.clip(start_time, time::HEAT_DEATH)
                }
            };

            self.remaining -= scoped_period.duration();

            if !self.remaining.is_positive() {
                self.done = true;
            }

            if !scoped_period.is_disjoint() {
                return Some(scoped_period);
            }
        }

        None
    }
}
