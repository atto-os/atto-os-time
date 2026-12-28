# TIME-MODEL — attos-time

Contract for the AttoOS time foundation: a monotonic `u64` tick clock,
checked duration arithmetic and deadline comparison, following the
foundation-v1 rule **reject, never wrap**.

## Types

| Type | Meaning | Key operations |
|---|---|---|
| `Tick` | opaque monotonic instant (`u64`) | `checked_add`, `checked_sub`, `Ord` |
| `TickClock` | the deterministic tick source | `now`, `advance`, `advance_to`, `since` |
| `Duration` | non-negative tick span | `checked_add/sub/mul` → `Option` |
| `Deadline` | instant by which work must be complete | `is_reached`, `remaining`, `overdue_by` |
| `first_reached` | earliest reached deadline in a set | returns `Option<Deadline>` |

## Contract rules

1. **Monotonicity.** `TickClock` only moves forward. `advance(delta)` adds
   `delta`; `advance_to(target)` with `target < now` is rejected with
   `TimeError::InThePast`. Equal targets are a no-op.
2. **Reject-not-wrap (overflow).** `advance` that would push the clock past
   `u64::MAX` returns `TimeError::Overflow` and leaves the clock untouched.
   The last tick of the space (`Tick::MAX`) is reachable exactly; anything
   beyond is exhausted tick space, not a wrap to 0.
3. **Reject-not-wrap (underflow).** `Duration` subtraction and
   `Tick::checked_sub` return `None` on underflow. There are no negative
   spans and no wrap-around.
4. **Checked arithmetic everywhere.** `Tick::checked_add/sub`,
   `Duration::checked_add/sub/mul`, `TickClock::since` are total: either an
   exact value or an explicit rejection. No silent truncation.
5. **Deadline semantics.** A deadline is *reached* when `now >= deadline`
   (work must be complete **by** the deadline tick; equality counts as
   reached). `remaining(now)` and `overdue_by(now)` are exact complements:
   exactly one is `Some` at any instant, both are `Some(0)` exactly at the
   deadline tick.
6. **Ordering.** `Tick`, `Duration`, `Deadline` derive `Ord` consistent with
   their numeric values, so deadline sets can be sorted and scanned
   (`first_reached` returns the earliest reached deadline; ties resolve to
   the first minimum in iteration order).

## What is tested

- Clock starts at the epoch; advances are monotonic; zero-delta advance is
  a no-op.
- Overflow rejection at `u64::MAX`, clock unchanged on rejection,
  `Tick::MAX` reachable exactly, exhaustion after it.
- `advance_to` future/equal accepted, past rejected with the clock
  unchanged.
- `since` rejects ticks in the past instead of wrapping.
- Duration add/sub/mul boundaries (exact fit, off-by-one, `u64::MAX`
  overflow), `Sum` iterator.
- Deadline boundary equality (`remaining`/`overdue_by` both `Some(0)` at
  the deadline tick), complementarity of remaining/overdue, no wrap at
  extreme ticks, ordering, `first_reached` (empty set, none reached,
  earliest wins).
- Integration: a 100-tick period lifecycle (pending → reached → overdue),
  end-to-end reject-not-wrap, deadline-set firing order, budget
  accounting.

## What is NOT yet proven

- These are unit/integration tests of the model, **not proofs**: no
  bounded-model or property-based verification of the contract laws yet
  (e.g. "advance ∘ advance == advance(add)") — tracked as follow-up work.
- No hardware timer binding: the clock is a pure model. Calibration against
  a real timer source (and WCET measurement on qualified hardware) is
  future work in the fleet.
- No `no_std` split yet: the crate is `std`-only today; a `core`-only
  feature gate is planned when the freestanding runtime needs it.
- Tick *rate* (ticks per second) is out of scope here; it belongs to the
  hardware timer layer.