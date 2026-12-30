# ace-core

Dependency-free domain vocabulary for the Adaptive Cryptographic Engine (ACE):
algorithm identifiers and metadata, security context, policy postures, and
validation errors.

ACE's scope is adaptive cryptographic orchestration across classical and
post-quantum cryptography, including state and key evolution, temporal
coordination, algorithm agility and security policy, session lifecycle and
compromise recovery, and evaluation. `ace-core` is the stable vocabulary layer
for those capabilities. Post-quantum algorithms are represented symmetrically
with classical ones, not as the crate's organizing purpose.

## Responsibilities today

- Canonical `AlgorithmId` values.
- Metadata types such as `AlgorithmDescriptor`, `AlgorithmFamily`,
  `AlgorithmClass` (classical, post-quantum, or hybrid), `SecurityCategory`,
  and `AlgorithmStatus`.
- Caller-supplied `SecurityContext` values.
- `PolicyPosture` and its permitted algorithm classes.

## Planned evolution

Additive vocabulary for orchestration intent/plans, key evolution, sessions,
and richer policy is proposed in
[ADR-0009](../../docs/adr/0009-proposed-component-additions.md). Temporal
types live in the dedicated pure
[`ace-time`](../ace-time/README.md) crate instead of being added here
([ADR-0010](../../docs/adr/0010-deterministic-temporal-coordination-crate.md)).

## Non-responsibilities

- No cryptographic operations, protocol logic, I/O, randomness, clocks, or
  third-party dependencies.
- No temporal evaluation (proposed `ace-time`), lifecycle planning (proposed
  `ace-lifecycle`), or session logic (proposed `ace-session`).
- No secret material; `ace-core` is metadata and policy vocabulary only.
- No verification that declared algorithm metadata is accurate.

## Status

Part of the pre-alpha engineering foundation. Not independently reviewed and
not production-ready. See the [root README](../../README.md) and
[architecture documentation](../../docs/architecture.md).
