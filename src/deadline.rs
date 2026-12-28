//! Deadlines and their comparison against a clock.
//!
//! Convention: a deadline is *reached* at the instant `now == deadline`
//! (work must be complete **by** the deadline tick). `remaining` and
//! `overdue_by` are checked subtractions — one of them is `None` at any
//! given instant, never a wrapped value.

use crate::{Duration, Tick};

/// An instant by which work must be complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Deadline(Tick);

impl Deadline {
    /// A deadline at `tick`.
    pub const fn at(tick: Tick) -> Deadline {
        Deadline(tick)
    }

    /// The deadline tick.
    pub const fn tick(self) -> Tick {
        self.0
    }

    /// True when the clock has reached or passed this deadline.
    pub const fn is_reached(self, now: Tick) -> bool {
        now.get() >= self.0.get()
    }

    /// True when the deadline tick itself is still strictly in the future.
    pub const fn is_pending(self, now: Tick) -> bool {
        now.get() < self.0.get()
    }

    /// Ticks left until the deadline.
    ///
    /// `None` once the deadline has passed (reject, do not wrap). Returns
    /// `Some(0)` exactly at the deadline tick.
    pub fn remaining(self, now: Tick) -> Option<Duration> {
        self.0.get().checked_sub(now.get()).map(Duration::from_ticks)
    }

    /// Ticks by which the deadline has been missed.
    ///
    /// `None` while the deadline is still pending (reject, do not wrap).
    /// Returns `Some(0)` exactly at the deadline tick.
    pub fn overdue_by(self, now: Tick) -> Option<Duration> {
        now.get().checked_sub(self.0.get()).map(Duration::from_ticks)
    }
}

/// The earliest reached deadline among `deadlines`, if any is reached.
///
/// Ties resolve to the first minimum in iteration order. Returns `None` when
/// the set is empty or no deadline is reached yet.
pub fn first_reached<'a, I>(deadlines: I, now: Tick) -> Option<Deadline>
where
    I: IntoIterator<Item = &'a Deadline>,
{
    deadlines
        .into_iter()
        .copied()
        .filter(|d| d.is_reached(now))
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadline_ordering_follows_ticks() {
        let early = Deadline::at(Tick::new(10));
        let late = Deadline::at(Tick::new(20));
        assert!(early < late);
        assert!(late > early);
        let mut v = [late, early];
        v.sort();
        assert_eq!(v, [early, late]);
    }

    #[test]
    fn reached_at_equality() {
        let d = Deadline::at(Tick::new(100));
        assert!(d.is_pending(Tick::new(99)));
        assert!(!d.is_pending(Tick::new(100)));
        assert!(d.is_reached(Tick::new(100))); // boundary: equality counts
        assert!(d.is_reached(Tick::new(101)));
        assert!(!d.is_reached(Tick::new(99)));
    }

    #[test]
    fn remaining_and_overdue_are_exact_complements() {
        let d = Deadline::at(Tick::new(100));

        let now = Tick::new(60);
        assert_eq!(d.remaining(now), Some(Duration::from_ticks(40)));
        assert_eq!(d.overdue_by(now), None); // still pending

        let now = Tick::new(100);
        assert_eq!(d.remaining(now), Some(Duration::ZERO)); // boundary
        assert_eq!(d.overdue_by(now), Some(Duration::ZERO));

        let now = Tick::new(130);
        assert_eq!(d.remaining(now), None); // passed: reject, no wrap
        assert_eq!(d.overdue_by(now), Some(Duration::from_ticks(30)));
    }

    #[test]
    fn remaining_never_wraps_past_zero() {
        let d = Deadline::at(Tick::ZERO);
        let now = Tick::new(u64::MAX);
        assert_eq!(d.remaining(now), None);
        assert_eq!(d.overdue_by(now), Some(Duration::from_ticks(u64::MAX)));
    }

    #[test]
    fn first_reached_picks_earliest() {
        let a = Deadline::at(Tick::new(5));
        let b = Deadline::at(Tick::new(9));
        let c = Deadline::at(Tick::new(20));
        let all = [&a, &b, &c];

        // None reached yet.
        assert_eq!(first_reached(all.iter().copied(), Tick::new(4)), None);
        // Only `a` reached.
        assert_eq!(first_reached(all.iter().copied(), Tick::new(5)), Some(a));
        // `a` still earliest even though `b` also reached.
        assert_eq!(first_reached(all.iter().copied(), Tick::new(15)), Some(a));
        // Empty input.
        let empty: [&Deadline; 0] = [];
        assert_eq!(first_reached(empty.iter().copied(), Tick::new(99)), None);
    }
}