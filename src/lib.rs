//! attos-time — monotonic tick clock, checked duration arithmetic and
//! deadline comparison for AttoOS.
//!
//! Foundation-v1 contract (time slice): ticks only move forward. Every
//! operation that would wrap, move backwards or underflow is **rejected**
//! with an error/`None` rather than silently wrapping.

pub mod clock;
pub mod deadline;
pub mod duration;

pub use clock::{Tick, TickClock};
pub use deadline::Deadline;
pub use duration::Duration;

/// Errors for operations that reject instead of wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeError {
    /// `current + delta` exceeds `u64::MAX`; the tick space is exhausted.
    Overflow { current: u64, delta: u64 },
    /// The clock (or a duration subtraction) would move backwards.
    InThePast { at: u64, now: u64 },
}

impl core::fmt::Display for TimeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TimeError::Overflow { current, delta } => write!(
                f,
                "tick overflow: {current} + {delta} exceeds u64::MAX"
            ),
            TimeError::InThePast { at, now } => {
                write!(f, "expected tick >= {now}, got {at}")
            }
        }
    }
}

impl std::error::Error for TimeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_is_informative() {
        let e = TimeError::Overflow {
            current: u64::MAX - 1,
            delta: 5,
        };
        assert!(e.to_string().contains("overflow"));
        let e = TimeError::InThePast { at: 3, now: 9 };
        assert!(e.to_string().contains('3') && e.to_string().contains('9'));
    }
}