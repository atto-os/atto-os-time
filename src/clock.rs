//! Monotonic tick source.
//!
//! [`Tick`] is an opaque u64 instant. [`TickClock`] is the only way to move
//! time forward: `advance` adds a delta and **rejects** (rather than wraps)
//! when the tick space is exhausted; `advance_to` rejects ticks that lie in
//! the past.

use crate::TimeError;

/// A monotonic instant measured in hardware ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Tick(u64);

impl Tick {
    /// The epoch: every clock starts here.
    pub const ZERO: Tick = Tick(0);
    /// Largest representable tick.
    pub const MAX: Tick = Tick(u64::MAX);

    /// Construct from a raw tick value.
    pub const fn new(value: u64) -> Tick {
        Tick(value)
    }

    /// Raw tick value.
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Checked addition: `None` when the tick space would overflow.
    pub const fn checked_add(self, delta: u64) -> Option<Tick> {
        match self.0.checked_add(delta) {
            Some(v) => Some(Tick(v)),
            None => None,
        }
    }

    /// Checked subtraction: `None` when `delta` would go past the epoch.
    pub const fn checked_sub(self, delta: u64) -> Option<Tick> {
        match self.0.checked_sub(delta) {
            Some(v) => Some(Tick(v)),
            None => None,
        }
    }
}

/// A deterministic, monotonic tick clock.
///
/// All mutation goes through checked operations; a rejected call leaves the
/// clock untouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TickClock {
    now: Tick,
}

impl TickClock {
    /// A clock at the epoch.
    pub fn new() -> TickClock {
        TickClock { now: Tick::ZERO }
    }

    /// Current tick.
    pub fn now(&self) -> Tick {
        self.now
    }

    /// Advance the clock by `delta` ticks.
    ///
    /// # Errors
    /// [`TimeError::Overflow`] when `now + delta` exceeds `u64::MAX`. The
    /// clock is left unchanged on rejection.
    pub fn advance(&mut self, delta: u64) -> Result<Tick, TimeError> {
        match self.now.checked_add(delta) {
            Some(next) => {
                self.now = next;
                Ok(next)
            }
            None => Err(TimeError::Overflow {
                current: self.now.get(),
                delta,
            }),
        }
    }

    /// Move the clock to `target`.
    ///
    /// # Errors
    /// [`TimeError::InThePast`] when `target < now`. Equal targets are a
    /// no-op and succeed. The clock is left unchanged on rejection.
    pub fn advance_to(&mut self, target: Tick) -> Result<Tick, TimeError> {
        if target < self.now {
            Err(TimeError::InThePast {
                at: target.get(),
                now: self.now.get(),
            })
        } else {
            self.now = target;
            Ok(target)
        }
    }

    /// Duration elapsed between `earlier` and now.
    ///
    /// # Errors
    /// [`TimeError::InThePast`] when `earlier > now` (reject, do not wrap).
    pub fn since(&self, earlier: Tick) -> Result<crate::Duration, TimeError> {
        match self.now.get().checked_sub(earlier.get()) {
            Some(delta) => Ok(crate::Duration::from_ticks(delta)),
            None => Err(TimeError::InThePast {
                at: earlier.get(),
                now: self.now.get(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_starts_at_epoch() {
        let clock = TickClock::new();
        assert_eq!(clock.now(), Tick::ZERO);
        assert_eq!(clock.now().get(), 0);
    }

    #[test]
    fn advance_moves_forward_monotonically() {
        let mut clock = TickClock::new();
        assert_eq!(clock.advance(5).unwrap(), Tick::new(5));
        assert_eq!(clock.advance(0).unwrap(), Tick::new(5)); // zero delta is a no-op
        assert_eq!(clock.advance(7).unwrap(), Tick::new(12));
        assert_eq!(clock.now(), Tick::new(12));
    }

    #[test]
    fn advance_rejects_overflow_without_wrapping() {
        let mut clock = TickClock::new();
        clock.advance(u64::MAX - 1).unwrap();
        let err = clock.advance(2).unwrap_err();
        assert_eq!(
            err,
            TimeError::Overflow {
                current: u64::MAX - 1,
                delta: 2
            }
        );
        // Rejection leaves the clock untouched (no wrap to 0 or 1).
        assert_eq!(clock.now(), Tick::new(u64::MAX - 1));
        // The last tick in the space is still reachable exactly.
        assert_eq!(clock.advance(1).unwrap(), Tick::MAX);
        // Now the space is exhausted: any further advance is rejected.
        assert!(clock.advance(1).is_err());
        assert_eq!(clock.now(), Tick::MAX);
    }

    #[test]
    fn advance_to_accepts_future_and_equal() {
        let mut clock = TickClock::new();
        assert_eq!(clock.advance_to(Tick::new(10)).unwrap(), Tick::new(10));
        assert_eq!(clock.advance_to(Tick::new(10)).unwrap(), Tick::new(10)); // equal: no-op
        assert_eq!(clock.advance_to(Tick::new(3)).unwrap_err(), TimeError::InThePast { at: 3, now: 10 });
        assert_eq!(clock.now(), Tick::new(10)); // unchanged after rejection
    }

    #[test]
    fn since_rejects_ticks_in_the_past() {
        let mut clock = TickClock::new();
        clock.advance(100).unwrap();
        let d = clock.since(Tick::new(40)).unwrap();
        assert_eq!(d.as_ticks(), 60);
        // earlier > now: reject, never wrap to a huge duration.
        assert_eq!(
            clock.since(Tick::new(101)).unwrap_err(),
            TimeError::InThePast { at: 101, now: 100 }
        );
    }

    #[test]
    fn tick_checked_arithmetic() {
        assert_eq!(Tick::new(5).checked_add(3), Some(Tick::new(8)));
        assert_eq!(Tick::new(5).checked_add(u64::MAX), None);
        assert_eq!(Tick::new(5).checked_sub(5), Some(Tick::ZERO));
        assert_eq!(Tick::new(5).checked_sub(6), None);
    }

    #[test]
    fn tick_orders_naturally() {
        assert!(Tick::new(1) < Tick::new(2));
        assert!(Tick::MAX > Tick::ZERO);
        let mut v = [Tick::new(3), Tick::ZERO, Tick::new(9)];
        v.sort();
        assert_eq!(v, [Tick::ZERO, Tick::new(3), Tick::new(9)]);
    }
}