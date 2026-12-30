# ADR-0007: PQC scope is adaptive cryptographic orchestration

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (scope reassessment)
- **Related:** [ADR-0001](0001-workspace-and-crate-boundaries.md),
  [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0004](0004-defer-protocol-implementation.md),
  [ADR-0008](0008-temporal-coordination-as-public-input.md),
  [ADR-0009](0009-proposed-component-additions.md)

## Context

The initial foundation described the project mainly in terms of post-quantum
migration, algorithm selection, and metadata state. That framing was too
narrow. It made post-quantum cryptography look like the project's purpose
rather than one major capability, and it left several long-term
responsibilities without an architectural home:

- **Adaptive cryptographic orchestration** beyond single-step algorithm
  selection.
- **Cryptographic state and key evolution** beyond one key record and a simple
  lifecycle status.
- **Temporal coordination** for effective dates, validity windows, rotation and
  rekey schedules, retention, and session lifetimes.
- **Classical and post-quantum cryptographic integration** through one
  provider boundary.
- **Algorithm agility and security policy** across migration, deprecation, and
  heterogeneous deployments.
- **Session lifecycle and compromise recovery** spanning multiple operations,
  keys, and points in time.
- **Simulation, benchmarking, and adversarial evaluation** as distinct
  engineering activities with distinct kinds of evidence.

The existing seven crates and their implemented behavior remain useful. The
problem is the project's self-description and the shape of the roadmap and
backlog, not the decision to start with a small, honest foundation.

## Decision

1. **PQC is a project for adaptive cryptographic orchestration.** Its purpose
   is to coordinate the use of classical and post-quantum cryptography under
   explicit security policy, cryptographic state, and public scheduling inputs.
   It does so by planning and orchestrating operations delegated to vetted
   libraries, not by implementing cryptography itself.

2. **PQC has seven capability areas**, all in scope for the long-term project:

   - adaptive cryptographic orchestration;
   - cryptographic state and key evolution;
   - temporal coordination, where time is public scheduling input and never a
     source of secret entropy;
   - classical and post-quantum cryptographic integration;
   - algorithm agility and security policy;
   - session lifecycle and compromise recovery;
   - simulation, benchmarking, and adversarial evaluation.

3. **Post-quantum cryptography is a major capability within the project, not
   the whole purpose.** PQC providers, hybrid constructions, and migration
   policy are first-class concerns. They sit alongside classical symmetric and
   asymmetric algorithms, key derivation, and all other provider-backed
   operations under the same policy, orchestration, state, and evaluation
   architecture.

4. **The existing seven crates are preserved for now.** Their implemented
   behavior and dependency boundaries remain as accepted in
   [ADR-0001](0001-workspace-and-crate-boundaries.md). Crate descriptions and
   documentation are broadened to match this decision. `pqc-pqc` is the
   current provider boundary for all algorithm classes despite its historical
   name; a provider-neutral rename or split is to be evaluated before provider
   adapters are adopted (Phase 1).

5. **Missing components are proposed, not created by this ADR.** Proposed
   additions are recorded in
   [ADR-0009](0009-proposed-component-additions.md). They are not implemented,
   are not part of the public API, and may not be added without their own
   design review and backlog gate.

6. **Temporal coordination is constrained by
   [ADR-0008](0008-temporal-coordination-as-public-input.md).** Time is public
   scheduling input. It is never used as a key, seed, nonce, IV, or source of
   entropy.

7. **Claims remain bounded.** Supporting classical and post-quantum algorithms
   is integration, not a security proof. PQC does not claim quantum resistance,
   cryptographic security levels beyond what a provider documents, audit,
   certification, or production readiness. Conditional language such as "if the
   provider implementation and parameters are sound" is still not a guarantee.

8. **Protocols remain deferred.** Broader scope is not permission to implement
   protocols, key operations, or secret handling. The Phase 2 design gate and
   [ADR-0004](0004-defer-protocol-implementation.md) still apply.

9. **Roadmap and backlog are reorganized around capabilities.** Phases 1–6
   remain sequential gates, but each now covers the broader capability model:
   provider-neutral classical/PQC substrate; orchestration, protocol, session,
   temporal, and evolution design; vetted adapters and orchestration planning;
   state/evolution/time/custody; adaptive policy/session/recovery/SDK/sim
   simulation; and benchmarking/adversarial evaluation/audit/pilots.

## Consequences

### Positive

- The project's self-description matches its original vision and no longer
  presents post-quantum cryptography migration as the entire product.
- Missing architectural concerns get explicit homes, owners, and gates instead
  of being implicit in "future work".
- PQC remains prominent without crowding out classical integration, temporal
  coordination, sessions, recovery, or evaluation.
- Existing code and crate boundaries stay valid; no rewrite is required to
  adopt the broader scope.

### Negative / trade-offs

- The project surface is larger and the roadmap is longer. Focus must come
  from phase gates, not from dropping capabilities from the vision.
- Several proposed components (`pqc-time`, `pqc-lifecycle`, `pqc-session`,
  `pqc-protocol`, `pqc-custody`, `pqc-bench`) increase coordination cost and
  may be revised before implementation.
- Broader scope increases the risk of vague or overbroad claims; documentation,
  review, and the threat model must work harder.
- Naming debt remains: `pqc-pqc` no longer describes all provider classes, and
  `pqc-sim` may eventually need to grow alongside `pqc-bench`.

## Alternatives considered

- **Keep post-quantum cryptography migration and selection as the project
  identity.** Rejected: it understates the original vision, leaves
  orchestration, time, evolution, sessions, and recovery without architectural
  direction, and encourages PQC-only thinking.
- **Rewrite the workspace immediately around new crates.** Rejected: the
  existing foundation is small, tested, and useful; speculative crates would
  freeze APIs before the Phase 1–2 designs exist.
- **Treat "adaptive" as automatic algorithm negotiation and tuning.** Rejected:
  negotiation needs reviewed protocol design, and policy is caller-owned and
  explicit; no hidden defaults or automatic trust are introduced.

## Follow-up

- [ADR-0008](0008-temporal-coordination-as-public-input.md) defines the temporal
  constraint.
- [ADR-0009](0009-proposed-component-additions.md) proposes the target
  components and keeps them explicitly unimplemented.
- PB-014 in [product-backlog.md](../product-backlog.md) tracks this reassessment.
- Phase 1 must record the provider-neutral naming/integration decision before
  adapters are added.
