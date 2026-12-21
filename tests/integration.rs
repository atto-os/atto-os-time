//! Public-API integration tests for attos-time: a small deterministic
//! scenario exercising clock, durations and deadlines together.

use attos_time::{Deadline, Duration, Tick, TickClock, TimeError};

#[test]
fn tick_budget_lifecycle() {
    let mut clock = TickClock::new();
    let start = clock.now();

    // A period of 100 ticks, deadline at its end.
    let period = Duration::from_ticks(100);
    let deadline = Deadline::at(start.checked_add(period.as_ticks()).unwrap());

    assert_eq!(deadline.remaining(start), Some(period));
    assert!(!deadline.is_reached(start));

    // Halfway through the period.
    clock.advance(50).unwrap();
    let now = clock.now();
    assert_eq!(deadline.remaining(now), Some(Duration::from_ticks(50)));
    assert!(!deadline.is_reached(now));

    // Elapsed time equals the amount advanced.
    assert_eq!(clock.since(start).unwrap(), Duration::from_ticks(50));

    // Reach the deadline exactly: it is reached, nothing remains, nothing
    // is overdue yet.
    clock.advance(50).unwrap();
    let now = clock.now();
    assert!(deadline.is_reached(now));
    assert_eq!(deadline.remaining(now), Some(Duration::ZERO));
    assert_eq!(deadline.overdue_by(now), Some(Duration::ZERO));

    // One tick late.
    clock.advance(1).unwrap();
    let now = clock.now();
    assert_eq!(deadline.remaining(now), None);
    assert_eq!(deadline.overdue_by(now), Some(Duration::from_ticks(1)));
}

#[test]
fn reject_not_wrap_end_to_end() {
    let mut clock = TickClock::new();

    // Past event rejected.
    clock.advance(10).unwrap();
    assert!(clock.since(Tick::new(20)).is_err());
    assert_eq!(clock.now(), Tick::new(10));

    // Tick space exhausted: rejected, never wrapped.
    clock.advance_to(Tick::MAX).unwrap();
    assert!(matches!(
        clock.advance(1),
        Err(TimeError::Overflow {
            current: u64::MAX,
            delta: 1
        })
    ));
    assert_eq!(clock.now(), Tick::MAX);
}

#[test]
fn deadline_set_fires_in_order() {
    let mut clock = TickClock::new();
    let d1 = Deadline::at(Tick::new(10));
    let d2 = Deadline::at(Tick::new(20));
    let d3 = Deadline::at(Tick::new(30));
    let set = [d1, d2, d3];

    let mut fired: Vec<Deadline> = Vec::new();
    for tick in [5, 10, 15, 20, 30, 31] {
        clock.advance_to(Tick::new(tick)).unwrap();
        // Fire every reached deadline, oldest first, skipping already-fired.
        loop {
            let pending: Vec<Deadline> =
                set.iter().filter(|d| !fired.contains(d)).copied().collect();
            match attos_time::deadline::first_reached(pending.iter(), clock.now()) {
                Some(d) => fired.push(d),
                None => break,
            }
        }
    }
    assert_eq!(fired, vec![d1, d2, d3]);
}

#[test]
fn duration_accounting_is_checked() {
    let budget = Duration::from_ticks(1_000);
    let spent = Duration::from_ticks(750);
    let left = budget.checked_sub(spent).unwrap();
    assert_eq!(left, Duration::from_ticks(250));

    // Over-budget work is rejected, not wrapped.
    assert_eq!(budget.checked_sub(Duration::from_ticks(1_001)), None);
    assert_eq!(
        Duration::from_ticks(u64::MAX).checked_add(Duration::from_ticks(1)),
        None
    );
}