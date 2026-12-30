# ADR-0009: Proposed component additions for the broader PQC scope

- **Status:** Accepted (target component map; no component is implemented by this ADR; `pqc-time` was subsequently implemented by [ADR-0010](0010-deterministic-temporal-coordination-crate.md))
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (scope reassessment)
- **Related:** [ADR-0001](0001-workspace-and-crate-boundaries.md),
  [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0006](0006-state-crate-is-metadata-only.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](0008-temporal-coordination-as-public-input.md)

## Context

[ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md) widens PQC's
scope to adaptive orchestration, cryptographic state and key evolution,
temporal coordination, classical and post-quantum integration, algorithm
agility and security policy, session lifecycle and compromise recovery, and
simulation/benchmarking/adversarial evaluation.

The current seven crates cover domain vocabulary, a provider metadata
catalog, metadata-only key state, deterministic selection, a facade, a
scenario runner, and test fixtures. Several capabilities have no suitable
home in that layout:

- temporal evaluation has no shared model;
- key evolution rules would overload `pqc-state`, which should remain the
  metadata store and lifecycle record boundary;
- session lifecycle and recovery need stateful coordination that does not
  belong in a primary or provider crate;
- approved protocol implementations need a reviewed home separate from policy
  and provider code;
- secret material needs an explicit custody boundary outside metadata state;
- benchmarking real implementations has different needs and trust assumptions
  from deterministic simulation.

## Decision

Keep the seven existing crates and their current implementation. Record the
following **proposed additions** as the target component map. None is created
or exposed by this ADR; each requires a design ADR, a backlog gate, and
dependency review before implementation.

### Existing crates (roles broadened)

| Crate | Current role | Proposed evolution |
| --- | --- | --- |
| `pqc-core` | Domain vocabulary for algorithms, context, postures | Add additive vocabulary for time, sessions, key evolution, orchestration intent, and richer policy; remain dependency-free, pure, and clock-free |
| `pqc-pqc` | Provider catalog boundary | Serve as the provider boundary for **all** algorithm classes (classical, post-quantum, hybrid, symmetric) for now; evaluate a provider-neutral rename or split before adapters are adopted |
| `pqc-state` | Metadata-only key records and store contract | Add approved non-secret records (for example versions/lineage and session metadata) and shared conformance tests; never hold secrets |
| `pqc-engine` | Policy evaluation and deterministic selection | Add deterministic orchestration planning across policy, context, time, state, lifecycle, and session intent; remain free of primitives and protocol wire logic |
| `pqc-sdk` | Public facade and prelude | Remain the stable application entry point over all accepted crates; no independent logic |
| `pqc-sim` | Deterministic selection scenario runner | Simulate temporal schedules, key evolution, session lifecycles, recovery plans, and adversarial scenarios without cryptography, I/O, clocks, or timing |
| `pqc-testkit` | Provider and descriptor fixtures | Expand fixtures for time, lifecycle, session, recovery, and adversarial test cases; test/example use only |

### Proposed new crates (not implemented)

| Proposed component | Responsibility | Why a separate component is justified | Provisional dependencies | Earliest gate |
| --- | --- | --- | --- | --- |
| `pqc-time` | Deterministic temporal coordination: timestamps, durations, windows, effective dates, cryptoperiods, schedules, deadlines, grace periods | Shared by engine, lifecycle, session, state workflows, policy, and simulation; keeps clock access and calendar policy out of every crate; enforces [ADR-0008](0008-temporal-coordination-as-public-input.md) | `pqc-core` only; pure, no I/O, no clock, no RNG | Design Phase 2 (PB-209), implementation Phase 4 (PB-406) |
| `pqc-lifecycle` | Key evolution and compromise planning over metadata: versions, lineage, purposes, rotation, retirement, revocation, successor selection, propagation plans | Evolution rules will change faster than storage contracts and must not turn `pqc-state` into a policy engine or custody layer | `pqc-core`, `pqc-time`, `pqc-state`; pure | Design Phase 2 (PB-210), implementation Phase 4 (PB-407) |
| `pqc-session` | Session lifecycle and compromise-recovery state machine: session metadata, transitions, expiry, rekey due events, failure, compromise/recovery planning | Sessions span multiple operations, keys, and time; stateless selection cannot express them and a protocol crate should not own policy or lifecycle | `pqc-core`, `pqc-time`, `pqc-lifecycle`, `pqc-engine`, `pqc-state`; no secrets | Design Phase 2 (PB-208), implementation Phase 5 (PB-506, PB-507) |
| `pqc-protocol` | Reviewed protocol message processing and state machines that consume provider operations and orchestration plans | Protocol code has the highest review bar and must be isolated from policy, provider adapters, and state storage | `pqc-core`, provider boundary; exact graph set at Phase 2 | Design Phase 2; implementation Phase 3 (PB-305) only after review |
| `pqc-custody` | Secret-material boundary: opaque handles, generation/use/destruction interfaces, caller-supplied OS keystore or HSM integration | Secret handling is categorically different from metadata and must never leak into `pqc-state`; needed before any key operation | `pqc-core`; backend integrations isolated; opaque handles only | Design Phase 2/4 (PB-403), implementation Phase 4 |
| `pqc-bench` | Non-production reproducible benchmarking harness for selection/orchestration planning and real provider/session operations | Real timing and provider cost measurement are not deterministic simulation and must never be conflated with security evidence | Approved provider/engine/session crates; never a production dependency | Phase 6 (PB-607) |
| Provider-neutral boundary (candidate) | Evaluate renaming `pqc-pqc` to `pqc-provider`, or splitting neutral operation contracts from PQC and classical adapter packages | The historical name under-describes classical/symmetric/PQC provider scope; changing it now would disrupt working boundaries before provider evaluation | Decision ADR in Phase 1 | Phase 1 (PB-102) |
| Durable state backend crate(s) (candidate) | Concrete persistence backends implementing the `pqc-state` contract | Keeps storage dependencies and backend choices out of `pqc-state` and `pqc-core`; names depend on the storage ADR | `pqc-state`; selected storage dependency | Design Phase 4 (PB-409), implementation Phase 4 |

### Rules for adding proposed components

1. No proposed crate is added by this ADR. Each needs an accepted design ADR
   that names its scope, dependencies, public boundary, and failure semantics.
2. Dependencies remain acyclic and point toward `pqc-core`; no production crate
   depends on `pqc-sim`, `pqc-bench`, or `pqc-testkit`.
3. `pqc-core` remains dependency-free, pure, and free of I/O, clocks, and RNG.
4. Protocol and provider code remain separated: primitives and adapter
   operations live behind the provider boundary; reviewed wire logic lives in
   the proposed protocol crate; planning lives in the engine/session/lifecycle
   layers.
5. No proposed crate may hold secret material except the custody boundary,
   which exposes only opaque handles to other crates.
6. If `pqc-engine` grows too broad, a later ADR may split orchestration
   planning into `pqc-orchestrator`; this is not assumed now.
7. If a proposed crate is not justified at its design gate, it is not created;
   the capability stays in a smaller component instead.

## Consequences

### Positive

- Every capability area has a plausible home without prematurely creating
  crates or breaking the existing workspace.
- Temporal and lifecycle logic stay pure, deterministic, and testable.
- Secret custody is isolated before it exists, and protocol code cannot hide
  inside policy or provider crates.

### Negative / trade-offs

- Up to six new crates plus possible backend/adapter crates will increase
  maintenance and release coordination; some may be rejected or merged at
  their design gates.
- The provisional dependency graph will need review as Phase 2 designs
  mature.
- `pqc-pqc` and `pqc-sim` names become less precise as scope broadens.

## Alternatives considered

- **Put all new capabilities into `pqc-engine`.** Rejected: time, evolution,
  session lifecycle, protocol wire logic, custody, and benchmarking have
  different purity, review, and dependency needs; a single crate would blur
  them.
- **Create all proposed crates immediately.** Rejected: speculative APIs
  before Phase 1–2 design would freeze mistakes and add empty maintenance
  surface.
- **Rename `pqc-pqc` immediately.** Rejected: existing tests, docs, and
  dependency edges are valid; the rename/split should follow provider
  evaluation evidence.
- **Fold `pqc-bench` into `pqc-sim`.** Rejected for now: simulation is
  deterministic and crypto-free, while benchmarking needs real adapters and
  measurement under environmental noise.

## Follow-up

- PB-014 records this reassessment.
- Phase 1: PB-102 decides provider-neutral naming and adapter architecture.
- Phase 2: PB-207 to PB-210 specify orchestration, session/recovery, temporal,
  and key-evolution designs.
- Each design item must either propose the relevant crate with an ADR or
  explain why the capability belongs elsewhere.
- `pqc-time` is now implemented in the workspace by
  [ADR-0010](0010-deterministic-temporal-coordination-crate.md); the other
  proposed components remain unimplemented.
