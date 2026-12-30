# ace-time

Deterministic, clock-free temporal coordination for the Adaptive Cryptographic
Engine (ACE).

## Responsibilities

- `Timestamp`: explicit Unix-epoch seconds with checked arithmetic.
- `Duration`: non-negative seconds for grace periods and drift tolerances.
- `ValidityWindow`: half-open `[start, end)` windows with an explicit grace
  state (`WindowState::BeforeStart`, `Active`, `Grace`, `Expired`).
- `EpochId`, `Epoch`, and `EpochSchedule`: validated, ordered, non-overlapping
  named epochs; gaps are allowed and fail closed when evaluated.
- `ClockPolicy`, `TemporalRequest`, `TemporalContext`, and
  `TemporalCoordinator`: evaluation of explicitly supplied time observations
  with missing-time, drift, rollback, and epoch-membership checks.

## Fail-closed behaviour

`TemporalCoordinator::evaluate` checks, in order:

1. Missing timestamp -> `TemporalError::MissingTimestamp`.
2. Drift beyond `ClockPolicy::max_drift` when an expected timestamp is supplied
   -> `TemporalError::ClockDriftExceeded`.
3. Rollback relative to the last accepted timestamp ->
   `TemporalError::ClockRollback`.
4. Timestamp outside every scheduled epoch ->
   `TemporalError::OutsideSchedule`.

Errors do not advance coordinator state. A rejected observation never falls
back to a previous timestamp, a default epoch, or a grace period unless the
caller explicitly evaluates one with `ValidityWindow::state_with_grace`.

## Boundaries

- No function reads the system clock, performs I/O, uses randomness, or depends
  on host time zone or locale. Callers supply every timestamp explicitly.
- Time is public scheduling input and is never used as a key, seed, nonce, IV,
  salt, password, or source of entropy. This crate derives no secret material.
- Validity windows and epochs are half-open: start is inclusive, end is
  exclusive. Calendar and time-zone conversion are caller concerns.
- Clock validation manages explicit assumptions; it does not authenticate time
  or prove freshness. Time remains potentially wrong or attacker-influenced.
- Dependencies: `ace-core` only, preserving the workspace's acyclic graph and
  provider neutrality.

## Status

Pre-alpha engineering foundation. Part of the Sprint 1 temporal adaptive
orchestration slice recorded in
[ADR-0010](../../docs/adr/0010-deterministic-temporal-coordination-crate.md).
Not audited and not production-ready. See the
[architecture documentation](../../docs/architecture.md) and
[threat model](../../docs/threat-model.md).
