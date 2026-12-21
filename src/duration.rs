//! Checked duration arithmetic.
//!
//! Durations are tick counts. Every arithmetic operation is checked: nothing
//! wraps, and subtraction underflow yields `None` instead of a bogus huge
//! value.

/// A non-negative span of ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Duration(u64);

impl Duration {
    /// Zero-length duration.
    pub const ZERO: Duration = Duration(0);

    /// Construct from a raw tick count.
    pub const fn from_ticks(ticks: u64) -> Duration {
        Duration(ticks)
    }

    /// Raw tick count.
    pub const fn as_ticks(self) -> u64 {
        self.0
    }

    /// True when the duration is zero.
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Checked addition: `None` on overflow.
    pub const fn checked_add(self, other: Duration) -> Option<Duration> {
        match self.0.checked_add(other.0) {
            Some(v) => Some(Duration(v)),
            None => None,
        }
    }

    /// Checked subtraction: `None` when `other` is larger (no negative spans).
    pub const fn checked_sub(self, other: Duration) -> Option<Duration> {
        match self.0.checked_sub(other.0) {
            Some(v) => Some(Duration(v)),
            None => None,
        }
    }

    /// Checked multiplication: `None` on overflow.
    pub const fn checked_mul(self, factor: u64) -> Option<Duration> {
        match self.0.checked_mul(factor) {
            Some(v) => Some(Duration(v)),
            None => None,
        }
    }
}

impl core::iter::Sum for Duration {
    fn sum<I: Iterator<Item = Duration>>(iter: I) -> Duration {
        let mut total = Duration::ZERO;
        for d in iter {
            total = total
                .checked_add(d)
                .expect("duration sum overflowed u64 ticks");
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_add_rejects_overflow() {
        let big = Duration::from_ticks(u64::MAX);
        assert_eq!(big.checked_add(Duration::from_ticks(1)), None);
        assert_eq!(
            Duration::from_ticks(5).checked_add(Duration::from_ticks(7)),
            Some(Duration::from_ticks(12))
        );
    }

    #[test]
    fn checked_sub_rejects_underflow() {
        let short = Duration::from_ticks(3);
        let long = Duration::from_ticks(10);
        assert_eq!(long.checked_sub(short), Some(Duration::from_ticks(7)));
        // Reject, never wrap to u64::MAX-ish.
        assert_eq!(short.checked_sub(long), None);
        assert_eq!(short.checked_sub(short), Some(Duration::ZERO));
    }

    #[test]
    fn checked_mul_rejects_overflow() {
        assert_eq!(
            Duration::from_ticks(6).checked_mul(7),
            Some(Duration::from_ticks(42))
        );
        assert_eq!(Duration::from_ticks(u64::MAX).checked_mul(2), None);
    }

    #[test]
    fn ordering_matches_tick_counts() {
        assert!(Duration::from_ticks(1) < Duration::from_ticks(2));
        assert!(Duration::ZERO < Duration::from_ticks(1));
        assert!(Duration::from_ticks(2) > Duration::ZERO);
    }

    #[test]
    fn sum_panics_only_on_overflow() {
        let parts = [
            Duration::from_ticks(10),
            Duration::from_ticks(20),
            Duration::from_ticks(12),
        ];
        let total: Duration = parts.iter().copied().sum();
        assert_eq!(total, Duration::from_ticks(42));
    }
}