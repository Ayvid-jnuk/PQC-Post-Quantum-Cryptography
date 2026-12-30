# ADR-0010: Deterministic temporal coordination crate (`ace-time`)

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** ACE maintainers (Sprint 1 temporal adaptive orchestration)
- **Related:** [ADR-0001](0001-workspace-and-crate-boundaries.md),
  [ADR-0005](0005-deterministic-posture-based-selection.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](0008-temporal-coordination-as-public-input.md),
  [ADR-0009](0009-proposed-component-additions.md)

## Context

[ADR-0008](0008-temporal-coordination-as-public-input.md) establishes that time
in ACE is public scheduling input, never secret entropy, and that pure layers
never read clocks. [ADR-0009](0009-proposed-component-additions.md) proposed
`ace-time` as a pure crate depending only on `ace-core`, but required a design
ADR before creating it.

Sprint 1 needs the first executable end-to-end demonstration of ACE adapting
algorithm-selection decisions as security conditions and temporal epochs
change. That requires a shared temporal vocabulary, deterministic validation
of explicitly supplied time observations, integration with policy evaluation
in `ace-engine`, and temporal scenarios with reproducible traces in `ace-sim`,
without implementing other proposed crates, cryptographic operations, or
protocols.

## Decision

1. **Create `ace-time` as a pure workspace crate** with `ace-core` as its only
   dependency. It performs no I/O, networking, randomness, or system-clock
   access and has no third-party dependencies. This implements the `ace-time`
   entry in ADR-0009 subject to the rules below.

2. **Define deterministic public time types:**
   - `Timestamp`: explicit Unix-epoch seconds (signed, so pre-epoch values and
     rollback cases are representable) with checked arithmetic.
   - `Duration`: non-negative seconds for grace periods and drift tolerances.
   - `ValidityWindow` and `WindowState`: half-open `[start, end)` windows where
     start is inclusive (effective date), end is exclusive (expiry), and
     post-expiry `Grace` is evaluated only when a caller explicitly supplies a
     grace duration.
   - `EpochId`, `Epoch`, and `EpochSchedule`: validated lowercase slug
     identifiers and ordered, non-overlapping epoch windows. Gaps are allowed
     and fail closed on evaluation. Empty, duplicate, out-of-order, and
     overlapping schedules are rejected.

3. **Make temporal validation explicit and fail-closed.** A
   `TemporalCoordinator` owns an epoch schedule and a `ClockPolicy` (maximum
   drift against an optional caller-supplied expected timestamp). Each
   `TemporalRequest` carries an optional observed timestamp and optional
   expected timestamp. Evaluation checks in documented order:
   missing timestamp, drift beyond tolerance, rollback relative to the last
   accepted timestamp, and epoch-schedule membership. Any failure returns a
   typed `TemporalError`; rejected observations do not update coordinator
   state. There is no default timestamp, default epoch, or implicit fallback.
   A successful evaluation yields a `TemporalContext` that only the
   coordinator can construct.

4. **Integrate temporal decisions with policy evaluation in `ace-engine`.**
   Add `TemporalPolicy`, mapping `(&SecurityContext, AlgorithmFamily,
   &TemporalContext) -> PolicyPosture`, and `Engine::select_algorithm_at`.
   Filtering and ranking remain identical to the existing selection contract.
   The existing `Policy` trait and `select_algorithm` API are unchanged. The
   engine never reads clocks or evaluates schedules; temporal validation
   happens in `ace-time` before policy evaluation and selection.

5. **Extend `ace-sim` with temporal scenarios and structured traces.**
   `TemporalStep` carries an explicit scheduled timestamp, optional observed
   timestamp, security context, algorithm family, policy identifier, and
   available algorithm catalog. `run_temporal_scenario` validates time through
   `TemporalCoordinator`, evaluates policy through the engine, and records
   each step's epoch, epoch transition, policy identifier, canonical catalog,
   and selection or typed error. Temporal errors fail closed with no policy
   evaluation or selection. Traces are deterministic and renderable as text.
   Existing static `Scenario` APIs are preserved.

6. **Preserve provider neutrality and crate boundaries.** No provider trait or
   descriptor field changes. No new provider dependency is introduced.
   `ace-sdk` re-exports the new pure types and facade surface but adds no
   logic. No other proposed crate (`ace-lifecycle`, `ace-session`,
   `ace-protocol`, `ace-custody`, `ace-bench`) is created.

7. **Keep time non-secret.** No temporal API derives keys, seeds, nonces, IVs,
   salts, or other secret material. Time values remain potentially wrong or
   attacker-influenced public scheduling inputs; clock validation manages
   explicit assumptions and does not authenticate time or prove freshness.

8. **Scope note.** This implements the core of PB-209 and part of PB-406 ahead
   of the nominal Phase 4 gate as an explicitly requested Sprint 1 slice.
   Cryptographic operations, key lifecycle integration, session lifecycle,
   deadlines/cryptoperiods tied to lifecycle, and protocol execution remain
   unimplemented and subject to their gates.

## Consequences

### Positive

- Temporal behavior is deterministic, testable at boundary values, and free of
  hidden clock reads across pure layers.
- Missing time, rollback, excess drift, out-of-schedule time, and invalid
  schedules fail closed with typed errors and unchanged state.
- Policy can adapt to explicit epochs and timestamps while reusing the
  existing deterministic selection and no-silent-fallback guarantees.
- `ace-sim` can demonstrate and replay epoch transitions, policy changes,
  context changes, and catalog availability changes with explainable traces.
- Provider neutrality and the existing seven-crate behavior are preserved.

### Negative / trade-offs

- Callers and integration boundaries must supply explicit timestamps and,
  where drift detection is desired, an expected timestamp; convenience clock
  adapters remain outside pure crates.
- `Timestamp` is Unix seconds without calendar or time-zone semantics; callers
  own conversion.
- Clock drift is checked only relative to a caller-supplied expected value;
  absent an expectation, only monotonicity and schedule membership are
  enforced.
- Temporal validation is an assumption-management mechanism, not a security
  guarantee against a malicious or compromised clock.

## Alternatives considered

- **Put temporal types in `ace-core`.** Rejected: keeps the core vocabulary
  small and gives temporal evaluation a focused pure crate boundary, as
  anticipated by ADR-0009.
- **Read a system clock inside the engine or coordinator.** Rejected: breaks
  determinism, replay, and simulation; violates ADR-0008.
- **Tolerate rollback or silently clamp to the last timestamp.** Rejected:
  hides clock manipulation and can make stale decisions appear fresh; rejected
  observations leave state unchanged and fail closed.
- **Treat drift as a hidden default tolerance.** Rejected: callers must state
  a `ClockPolicy`; the strict zero-tolerance policy is the default.
- **Implement all proposed crates in the sprint.** Rejected: scope creep with
  no executable need; session/lifecycle/protocol/custody work remains gated.

## Follow-up

- Update architecture, threat model T-15/T-16, security invariants, roadmap,
  product backlog (PB-209, PB-406, PB-503, PB-015), crate READMEs, and the
  temporal orchestration example.
- Extend `ace-time` with lifecycle/session-specific cryptoperiod and deadline
  integrations only when those components are designed.
