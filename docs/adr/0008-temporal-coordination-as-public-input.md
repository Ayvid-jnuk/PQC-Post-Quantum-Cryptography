# ADR-0008: Temporal coordination is public scheduling input

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (scope reassessment)
- **Related:** [ADR-0006](0006-state-crate-is-metadata-only.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0009](0009-proposed-component-additions.md)

## Context

PQC's longer-term responsibilities depend on time: policy effective dates,
key validity windows and cryptoperiods, rotation and rekey schedules, session
lifetimes, grace periods, retention horizons, deprecation dates, and recovery
windows. If each layer reads a system clock independently, behavior becomes
non-deterministic, hard to test, and impossible to simulate. If time is ever
mixed into key generation or used as a fallback nonce or seed, predictability
and reuse can destroy security even when the underlying primitive is sound.

Time is also public: clocks can be wrong, skewed, rolled back, or attacker
influenced. It is not a secret and does not provide entropy. PQC must use time
without treating it as trustworthy evidence of freshness, entropy, or
authenticity.

## Decision

1. **Time in PQC is public scheduling input.** It is used to evaluate *when*
   policies, keys, and sessions are valid or due for action, not to create
   secrecy.

2. **Time is never a source of secret entropy.** No key, seed, private key,
   nonce, IV, salt, password, session secret, or authentication tag may be
   derived from, seeded by, or mixed with a timestamp, clock reading, duration,
   date, or scheduling counter. Secret randomness must come from an approved
   operating-system or provider facility through a reviewed adapter, as already
   required by the threat model and provider requirements.

3. **Pure layers do not read clocks.** `pqc-core`, `pqc-engine`, `pqc-state`,
   `pqc-sim`, and any future temporal, lifecycle, or session planning code
   accept explicit time values. Read-only access to a real clock belongs at an
   integration boundary or in the caller, which passes values in. The current
   codebase already follows this rule: `KeyRecord` stores caller-supplied Unix
   epoch seconds and no crate reads a clock.

4. **Temporal evaluation is deterministic and testable.** Given the same policy
   inputs, metadata, explicit time values, and documented assumptions, a
   temporal decision must produce the same result. Time-zone and calendar
   conversion are caller concerns unless a future reviewed format explicitly
   adopts them; the foundation uses Unix epoch seconds.

5. **Temporal vocabulary is shared and explicit.** Future types are expected to
   cover timestamps, durations, validity windows, effective dates, expiry,
   cryptoperiods, schedules, grace periods, and session or recovery deadlines.
   Their exact API is deferred to the Phase 2 temporal design and the proposed
   `pqc-time` component.

6. **Clock trust is a documented assumption, not a hidden guarantee.** The
   temporal design must state how policy behaves under skew, rollback, missing
   time, or inconsistent time across nodes. Fail-closed or grace-period
   behavior is a policy decision to be designed and tested, not a property to
   claim now. Time must not be used as an authentication secret.

7. **State changes triggered by time are still metadata-only.** Expiry,
   retirement, or rotation due to a temporal decision updates metadata and
   drives orchestration plans; it does not itself create, expose, or erase
   secret material.

See [ADR-0009](0009-proposed-component-additions.md) for the proposed
`pqc-time` component.

## Consequences

### Positive

- Temporal behavior can be tested deterministically at boundary values,
  rollover points, and simulated skew/rollback scenarios.
- Secret generation cannot accidentally acquire a predictable "fallback seed"
  from the clock.
- Policy, simulation, lifecycle, and session logic can share one time model.

### Negative / trade-offs

- Callers and integration boundaries must supply time explicitly; convenience
  wrappers may be needed later and must be clearly separated from pure logic.
- Time is not a security control by itself; expiry enforcement on a system with
  an untrusted clock remains an operational assumption to document and test.
- A new shared vocabulary and crate add coordination overhead.

## Alternatives considered

- **Let each crate read the system clock.** Rejected: nondeterministic tests,
  inconsistent decisions within one operation, and no clean simulation story.
- **Use timestamps as a fallback nonce or seed.** Rejected: public values are
  predictable and can repeat across runs or hosts. No such fallback is
  permitted.
- **Treat time as a trusted freshness oracle.** Rejected: clocks drift and can
  be attacked; freshness requires protocol design and authenticated state.

## Follow-up

- Phase 2: PB-209 specifies the temporal coordination model and `pqc-time`
  boundary; update the threat model (T-15, T-16) and invariants.
- Phase 4: PB-406 implements the deterministic temporal engine after the
  design gate. The core temporal crate and its fail-closed assumptions are
  recorded in [ADR-0010](0010-deterministic-temporal-coordination-crate.md).
