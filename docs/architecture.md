# Architecture

- **Status:** engineering foundation and target architecture (pre-alpha)
- **Last reviewed:** 2026-12-30
- **Related ADRs:** [0001](adr/0001-workspace-and-crate-boundaries.md),
  [0002](adr/0002-core-independence-from-commercial-platform.md),
  [0003](adr/0003-no-custom-cryptography.md),
  [0004](adr/0004-defer-protocol-implementation.md),
  [0005](adr/0005-deterministic-posture-based-selection.md),
  [0006](adr/0006-state-crate-is-metadata-only.md),
  [0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [0008](adr/0008-temporal-coordination-as-public-input.md),
  [0009](adr/0009-proposed-component-additions.md),
  [0010](adr/0010-deterministic-temporal-coordination-crate.md),
  [0011](adr/0011-deterministic-orchestration-pipeline.md)

## Purpose of this document

This document describes PQC's capability model, what the current foundation
actually implements, and how the broader adaptive cryptographic orchestration
architecture is expected to fit together. It separates **implemented**
components from **proposed** components and design work. It is a design map,
not a security assurance document.

## Scope and capability model

PQC is a project for **adaptive cryptographic orchestration**: it coordinates
the use of classical and post-quantum cryptography under explicit security
policy, cryptographic state, and public scheduling inputs. It delegates every
cryptographic primitive and operation to vetted libraries behind reviewed
adapters ([ADR-0003](adr/0003-no-custom-cryptography.md)).

The scope was reassessed in
[ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md). Post-quantum
cryptography is a major capability within the project, not the whole purpose
and not the organizing principle for every layer.

| Capability | Architectural meaning | Current status | Planned home |
| --- | --- | --- | --- |
| **Adaptive cryptographic orchestration** | Compile policy, context, state, time, and intent into explicit, deterministic plans; coordinate approved operations, sessions, and recovery without executing primitives in planning code | One-step selection and deterministic single-request orchestration pipeline implemented in `pqc-engine`; multi-step orchestration proposed | `pqc-engine` (orchestration planning), proposed `pqc-session`, `pqc-protocol` |
| **Cryptographic state and key evolution** | Non-secret records and planning for key versions, lineage, purposes, rotation, retirement, revocation, compromise propagation, and re-protection | Minimal record + status machine implemented in `pqc-state`; evolution model proposed | `pqc-state` (records/storage contract), proposed `pqc-lifecycle` |
| **Temporal coordination** | Deterministic evaluation of effective dates, validity windows, cryptoperiods, rotation/rekey schedules, session lifetimes, deadlines, and grace periods using public time input | Deterministic `pqc-time` windows, epochs, schedules, grace periods, and fail-closed clock validation; temporal policy evaluation in `pqc-engine`; temporal simulation traces in `pqc-sim` | `pqc-time`; lifecycle/session consumers via `pqc-engine`, future `pqc-lifecycle`, `pqc-session` |
| **Classical and post-quantum integration** | One provider boundary for classical symmetric/asymmetric algorithms, KDFs, post-quantum algorithms, and approved hybrid constructions | Metadata catalog accepts `Classical`, `PostQuantum`, and `Hybrid` classes; no operations or adapters | `pqc-pqc` today; provider-neutral rename/split to be decided in Phase 1 |
| **Algorithm agility and security policy** | Explicit postures, deterministic ordering, no hidden defaults or silent fallback, versioned policy inputs, deprecation and migration planning | `Policy` trait, five postures including `HybridPreferred`, deterministic selection and orchestration eligibility, active-only filtering, and explicit rejection reasons implemented | `pqc-core` (policy vocabulary), `pqc-engine` (evaluation), `pqc-sdk` facade |
| **Session lifecycle and compromise recovery** | State machine and plans for establishment, active use, rekey, expiry, close, failure, containment, recovery, and re-establishment | Not implemented; no session types exist | Proposed `pqc-session`, with `pqc-protocol`, `pqc-lifecycle`, `pqc-custody`, `pqc-time` |
| **Simulation, benchmarking, and adversarial evaluation** | Deterministic what-if simulation; reproducible measurement of real implementations; adversarial scenario corpus and review | Deterministic selection, temporal, and orchestration-pipeline simulation with structured traces, plus fixtures, implemented | `pqc-sim` and `pqc-testkit` expand; proposed `pqc-bench`; evaluation program spans all layers |

## Design principles

1. **Policy is separate from implementation.** Security policy, orchestration
   plans, and domain vocabulary must not depend on which library implements an
   algorithm.
2. **Planning is deterministic; execution touches the outside world.** Policy
   selection, orchestration planning, temporal evaluation, lifecycle planning,
   and simulation are pure functions of explicit inputs. Randomness, clocks,
   I/O, persistence, and provider calls live at edges.
3. **Time is public scheduling input, never entropy.** No key, seed, nonce,
   IV, salt, or secret is derived from time. Pure crates never read clocks.
   See [ADR-0008](adr/0008-temporal-coordination-as-public-input.md).
4. **Metadata and secrets are separate.** `pqc-state` and all planning layers
   handle non-secret metadata only. Secret material belongs behind a future
   custody boundary and is referenced by opaque handles.
5. **No custom cryptography.** PQC does not implement primitives, combiners,
   KDFs, constant-time helpers, or random number generators. It may implement
   reviewed orchestration and protocol logic that *uses* vetted provider
   operations.
6. **No invented guarantees.** Metadata, simulation, benchmarks, and
   adversarial tests describe what they observed; they do not prove security or
   quantum resistance.
7. **Provider neutrality across algorithm classes.** The provider boundary
   serves classical, post-quantum, hybrid, and symmetric algorithms equally.
   Post-quantum cryptography is a major capability, not a separate
   architecture.
8. **Review before execution.** Protocol, provider, custody, and orchestration
   execution code follow phase gates, ADRs, test vectors, and independent design
   review.

## Non-goals

- Implementing cryptographic primitives or inventing new constructions.
- Claiming that using post-quantum algorithms or hybrid constructions makes a
  system "quantum resistant" or secure.
- Shipping a wire protocol, key operation, or secret-handling implementation in
  the current foundation.
- Becoming a certified cryptographic module or replacing existing standards
  such as TLS, IKEv2, or CMS.
- Providing a hosted control plane, paid API, telemetry, or proprietary feature
  gate in the core crates.
- Treating simulation, benchmarking, or adversarial testing as a substitute for
  independent security review.

## Current foundation (implemented)

The workspace currently has eight crates. The dependency rules and original
boundaries are recorded in
[ADR-0001](adr/0001-workspace-and-crate-boundaries.md); their roles are
broadened by
[ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md) without
changing current behavior.

| Crate | Layer | Allowed dependencies | Current responsibility |
| --- | --- | --- | --- |
| `pqc-core` | Domain | **none** | IDs, metadata, context, postures, cryptographic request vocabulary, validation errors |
| `pqc-pqc` | Provider boundary | `pqc-core` | Provider catalog trait, explicit availability and provider descriptors for all algorithm classes; future vetted-library adapters |
| `pqc-state` | State | `pqc-core` | Metadata-only key records, lifecycle rules, store contract |
| `pqc-time` | Temporal | `pqc-core` | Deterministic clock-free timestamps, durations, windows, epochs, schedules, and fail-closed temporal validation |
| `pqc-engine` | Orchestration | `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-time` | Policy evaluation, temporal policy evaluation, deterministic selection, and single-request orchestration pipeline with plans and rejection reasons |
| `pqc-sdk` | Facade | `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-time`, `pqc-engine` | Re-exports and common prelude; no added logic |
| `pqc-sim` | Simulation | `pqc-core`, `pqc-pqc`, `pqc-time`, `pqc-engine` | Deterministic static, temporal, and orchestration-pipeline scenario runner with structured traces |
| `pqc-testkit` | Test support | `pqc-core`, `pqc-pqc` | Test provider and fixture helpers, including declared availability; not production code |

### Dependency rules

1. **`pqc-core` is the root and has no dependencies.** It does not depend on
   `std` I/O, networking, clocks, randomness, serialization, async runtimes, or
   any commercial SDK. It uses only `std` formatting and string types today.
2. **Dependencies point inward toward `pqc-core`.** No lower layer depends on
   `pqc-engine` or `pqc-sdk`; future crates must preserve an acyclic graph.
3. **The provider boundary owns all third-party cryptographic libraries.**
   `pqc-pqc` is the current boundary for classical, post-quantum, hybrid, and
   symmetric provider metadata and future adapters. Despite the historical
   name, it is not PQC-only; a rename/split to a provider-neutral boundary is a
   Phase 1 decision ([ADR-0009](adr/0009-proposed-component-additions.md)).
4. **`pqc-state` owns metadata state only.** It must not become a secret store.
5. **`pqc-time` is pure public scheduling logic.** It depends only on
   `pqc-core`, never reads clocks, and never derives secret material.
6. **`pqc-engine` plans and orchestrates; it does not implement cryptography.**
   It evaluates policy, filters and ranks declared metadata, and is the proposed
   home of deterministic orchestration planning.
7. **`pqc-sdk` adds no behavior.** It is a convenience and stability boundary.
8. **`pqc-sim`, `pqc-bench`, and `pqc-testkit` are non-production aids.** They
   must never be reachable from production cryptography paths.

Workspace lints enforce `unsafe_code = "forbid"`; CI verifies that `pqc-core`
has no normal dependencies. See
[security-invariants.md](security-invariants.md).

### 1. Domain vocabulary (`pqc-core`)

- `AlgorithmId`: lowercase ASCII slug (for example `ml-kem-768`), validated at
  construction. An identifier is only a label, never evidence of availability
  or assurance.
- `AlgorithmDescriptor`: declared metadata — identifier, `AlgorithmFamily`,
  `AlgorithmClass`, optional `SecurityCategory` (NIST category 1–5 as declared
  by a provider), and `AlgorithmStatus`.
- `AlgorithmClass`: `Classical`, `PostQuantum`, `Hybrid`.
- `AlgorithmStatus`: `Candidate` (not selectable), `Active` (selectable),
  `Deprecated` (never newly selected).
- `SecurityContext`: caller-supplied `DataClassification` and
  `RetentionHorizon`.
- `PolicyPosture`: `ClassicalOnly`, `HybridPreferred`,
  `PostQuantumPreferred`, `PostQuantumRequired`, `HybridRequired`.
- `SecurityRequirements`: requested posture and optional minimum declared NIST
  category.
- `SupportedCapabilities`: the algorithm classes the caller declares it
  supports.
- `CryptographicRequest`: caller-facing request combining family, security
  requirements, data sensitivity/retention context, and supported capabilities.

`pqc-core` does not verify that any descriptor is true. It defines vocabulary
and local validation only. Temporal vocabulary lives in the separate pure
`pqc-time` crate. Session and evolution vocabulary and multi-step plan types
remain future additive work under proposed designs.

### 2. Provider boundary (`pqc-pqc`)

`Provider` is a read-only catalog trait:

- `provider_id() -> &str`
- `descriptors() -> &[AlgorithmDescriptor]`
- `availability() -> ProviderAvailability` (defaults to `Available` for
  existing metadata-only fixtures)
- `provider_descriptor() -> ProviderDescriptor` (explicit non-secret snapshot
  of identifier, availability, and declared algorithms)
- default `descriptor(&AlgorithmId) -> Option<&AlgorithmDescriptor>`

`ProviderAvailability` is `Available` or `Unavailable`. `ProviderDescriptor`
can also be constructed directly by callers or the simulator for explicit
provider discovery. Neither declaration is a live health check or a security
claim.

No operation-level trait exists yet. Defining key, ciphertext, signature, or
error types before protocol design and provider evaluation would freeze an API
around an unvalidated model. The catalog is class-neutral: it can describe
classical, post-quantum, hybrid, or symmetric algorithms, but tests only use
fixtures.

### 3. Metadata state (`pqc-state`)

- `KeyId`: validated opaque identifier.
- `KeyRecord`: identifier, algorithm identifier, `KeyStatus`, creation and
  optional expiry timestamps (Unix epoch seconds supplied by the caller).
- `KeyStatus`: `Pending`, `Active`, `Retired`, `Compromised`, `Destroyed`, with
  an explicit transition function.
- `StateStore`: persistence contract for records.
- `MemoryStateStore`: deterministic in-memory reference implementation.

The crate has no field for secret keys, seeds, or shared secrets. It never reads
a clock. Deleting a record removes metadata only and is not cryptographic
erasure. Key versions, lineage, rotation planning, and session records are not
implemented; see proposed `pqc-lifecycle` and `pqc-session`. See
[ADR-0006](adr/0006-state-crate-is-metadata-only.md).

### 4. Policy selection (`pqc-engine`)

`Policy` maps `(&SecurityContext, AlgorithmFamily)` to `PolicyPosture`.
`TemporalPolicy` maps `(&SecurityContext, AlgorithmFamily, &TemporalContext)`
to `PolicyPosture` for time-aware evaluation. `Engine<P, S>` owns a provider
and a metadata state store and exposes `select_algorithm` and
`select_algorithm_at` (the temporal counterpart).

Selection algorithm:

1. Evaluate `policy.posture(context, family)`.
2. Filter the provider catalog to descriptors where:
   - `descriptor.family() == family`,
   - `descriptor.status().is_selectable()` (that is, `Active`), and
   - `posture.allows(descriptor.class())`.
3. Sort remaining candidates by:
   - descending class rank. For `PostQuantumPreferred` the rank is
     `PostQuantum` (3) > `Hybrid` (2) > `Classical` (1); for
     `HybridPreferred` it is `Hybrid` (3) > `PostQuantum` (2) > `Classical`
     (1). Other postures allow only one class, so class rank is constant after
     filtering;
   - descending declared category level, with `None` ranked below category 1;
   - ascending `AlgorithmId` (lexicographic) as the final deterministic
     tie-break.
4. Return the first candidate as `Selection { algorithm, posture }`, or
   `EngineError::NoEligibleAlgorithm { family, posture }`.

Consequences:

- The result depends only on the catalog contents, request, context, policy
  result, and this documented ordering; catalog order does not matter.
- `Candidate` and `Deprecated` entries cannot be selected.
- A posture cannot fall back to a disallowed class inside this API.
- The engine has no default policy. If the caller supplies a weak policy (for
  example `ClassicalOnly` for long-lived data), the engine will follow it. The
  policy is the caller's responsibility.
- `select_algorithm_at` applies the same filtering and ranking with the
  posture produced by a `TemporalPolicy` and a validated `TemporalContext`.
  Temporal failures occur in `pqc-time` before policy evaluation; the engine
  itself never reads clocks or evaluates schedules.
- This is **one selection step**. It does not plan multi-step orchestration,
  manage sessions, negotiate with peers, or execute operations.

### 4a. Orchestration pipeline (`pqc-engine`)

`Orchestrator` turns a caller-facing `CryptographicRequest` into a structured
`ExecutionPlan` or an `OrchestrationError::NoEligibleConfiguration` with
explicit `RejectionReason`s ([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)).

Pipeline stages:

1. **Request and policy decision.** The request supplies family, security
   requirements (posture plus optional minimum declared NIST category), data
   sensitivity and retention (`SecurityContext`), and caller-supported
   capabilities. `PolicyDecision` records the effective posture, minimum
   category, and supported classes.
2. **Capability discovery.** Providers are captured as explicit
   `ProviderDescriptor` values from adapters or supplied directly. Discovery
   sorts providers by identifier and each catalog by algorithm identifier;
   duplicate provider identifiers are rejected explicitly.
3. **Eligibility evaluation.** Unavailable providers are recorded as
   `ProviderUnavailable`. For available providers, only descriptors matching the
   requested family are considered. `Candidate`, `Deprecated`, or other
   non-selectable statuses are rejected explicitly. Remaining descriptors must
   satisfy the posture, caller-supported capabilities, and minimum declared
   category (an absent category does not satisfy a minimum).
4. **Deterministic selection.** Eligible configurations are ranked by posture
   class rank, descending declared category (absent below category 1),
   ascending algorithm identifier, then ascending provider identifier. Catalog
   and provider registration order do not affect the result.
5. **Plan production.** `ExecutionPlan` contains the original request, selected
   configuration descriptor, provider identifier, `PolicyDecision`, and a
   deterministic explanation. The explanation explicitly states that this is a
   metadata plan and does not establish cryptographic security or imply that an
   operation ran.
6. **Rejection production.** When no configuration is eligible, every
   unavailable provider and ineligible matching algorithm is recorded as a
   typed `RejectionReason`: no providers, duplicate provider, unavailable
   provider, unsupported family, deprecated/candidate/non-selectable status,
   posture-incompatible class, caller-unsupported class, or insufficient
   declared category.

`HybridPreferred` and `HybridRequired` act only on provider metadata declaring
`AlgorithmClass::Hybrid`; PQC does not synthesise hybrid constructions or
combiners. The pipeline is pure, provider-neutral, clock-free, I/O-free, and
crypto-free. It plans one configuration for one request and does not bind
multi-step operations, inspect key records, or execute anything.

### 5. Public facade (`pqc-sdk`)

Re-exports the workspace surface and a `prelude` module. No additional behavior.
The API is pre-1.0 and unstable.

### 6. Simulation (`pqc-sim`)

Static selection: `Scenario` combines a name, `SecurityContext`, and
`AlgorithmFamily`. `run_scenarios` accepts custom evaluation logic;
`run_with_engine` evaluates scenarios through an engine and policy. Outcomes
preserve input order and record either a `Selection` or an `EngineError`.

Temporal scenarios: `TemporalScenario` combines a name, an `pqc-time`
`EpochSchedule`, a `ClockPolicy`, and ordered `TemporalStep`s. Each step
supplies explicit scheduled/observed timestamps, a `SecurityContext`, family,
policy identifier, and algorithm catalog. `run_temporal_scenario` validates
time through `TemporalCoordinator`, resolves a `TemporalPolicy`, selects via
`Engine::select_algorithm_at`, and records a deterministic trace containing
the accepted epoch, epoch transition, policy identifier, canonical catalog,
and selection or typed `TemporalError`/`EngineError`. Temporal failures fail
closed with no policy evaluation or selection. Traces are reproducible and
renderable as text.

Orchestration scenarios: `OrchestrationScenario` combines a name and ordered
`OrchestrationStep`s. Each step carries a caller-facing `CryptographicRequest`
and explicit `ProviderDescriptor`s with declared availability and catalogs.
`run_orchestration_scenario` evaluates each step through `Orchestrator`,
records canonical discovered providers, and stores either an `ExecutionPlan`
or an `OrchestrationError` with rejection reasons. Traces are deterministic and
renderable as text.

The simulator uses no cryptography, network, I/O, wall-clock timing, clock
reads, or randomness; scenario timestamps are explicit inputs. It is a
policy-inspection and testing aid, not a security evaluation.

### 7. Test support (`pqc-testkit`)

`TestProvider` and the `descriptor(...)` helper build deterministic fixtures
for tests and examples, including declared provider availability. This crate
is not a cryptographic provider.

## Data flow: current selection path

```text
caller
  │  AlgorithmFamily + SecurityContext + &dyn Policy
  ▼
Engine::select_algorithm
  │
  ├─► Policy::posture(context, family) ──► PolicyPosture
  │
  ├─► Provider::descriptors() ──► filter Active + family + posture
  │
  ├─► deterministic rank (class, category, id)
  │
  └─► Selection { algorithm: AlgorithmDescriptor, posture }  OR  EngineError
```

No secret material, peer input, network response, clock, or randomness enters
this path.

## Data flow: orchestration pipeline

```text
CryptographicRequest (family, SecurityRequirements, SecurityContext, SupportedCapabilities)
  │
  ▼
Orchestrator::plan(&request)
  │
  ├─► PolicyDecision::from_request ──► posture, minimum category, capabilities
  ├─► discover_capabilities ──► canonical ProviderDescriptor snapshots
  ├─► evaluate availability, Active status, family, posture, capabilities, category
  │      └─► unavailable/ineligible entries ──► RejectionReason(s)
  ├─► deterministic rank (class, category, algorithm id, provider id)
  │
  ├─► Ok(ExecutionPlan { request, provider_id, configuration, policy_decision, explanation })
  └─► Err(NoEligibleConfiguration { family, posture, reasons })
```

No secret material, peer input, network response, clock, randomness, or
cryptographic operation enters this path.

## Data flow: temporal selection path

```text
caller-supplied explicit time observation + expected time (optional)
  │
  ▼
TemporalCoordinator::evaluate(&TemporalRequest)      (pqc-time, no clock)
  │  checks missing time, drift, rollback, epoch membership
  ├─► Err(TemporalError)  ──► fail closed; state unchanged; no selection
  │
  └─► Ok(TemporalContext { timestamp, epoch })
        │
        ▼
  TemporalPolicy::posture(context, family, &temporal)  (pqc-engine)
        │  PolicyPosture
        ▼
  same deterministic filter/rank/select contract
        │
        └─► Selection { algorithm, posture } OR EngineError
```


## Target architecture (proposed components remain unimplemented)

The broader scope adds capabilities that do not exist yet. The component map
below is recorded as a target in
[ADR-0009](adr/0009-proposed-component-additions.md). `pqc-time` is now
implemented in the workspace ([ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md)),
and the single-request orchestration pipeline lives in `pqc-engine`
([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)); the other
proposed crates are not and may only be added through their phase gates and
design ADRs.

```mermaid
flowchart TD
    APP[Application / operator] --> SDK[pqc-sdk<br/>facade]

    SDK --> ENGINE[pqc-engine<br/>policy, selection & orchestration planning]
    SDK --> SESSION[pqc-session - proposed<br/>session lifecycle & recovery]
    SDK --> STATE[pqc-state<br/>metadata-only records]
    SDK --> TIME[pqc-time<br/>deterministic temporal coordination]
    SDK --> PROTOCOL[pqc-protocol - proposed<br/>reviewed protocols]
    SDK --> CUSTODY[pqc-custody - proposed<br/>opaque secret handles]

    ENGINE --> CORE[pqc-core<br/>domain vocabulary]
    ENGINE --> TIME
    ENGINE --> LIFECYCLE[pqc-lifecycle - proposed<br/>key evolution planning]
    ENGINE --> PROVIDER[pqc-pqc / proposed provider-neutral boundary<br/>catalog & future adapters]
    ENGINE --> STATE
    ENGINE -. opaque handles .-> CUSTODY

    SESSION --> CORE
    SESSION --> TIME
    SESSION --> LIFECYCLE
    SESSION --> ENGINE
    SESSION --> STATE

    LIFECYCLE --> CORE
    LIFECYCLE --> TIME
    LIFECYCLE --> STATE

    PROTOCOL --> CORE
    PROTOCOL --> PROVIDER
    PROTOCOL --> TIME

    CUSTODY --> BACKEND[OS keystore / HSM / caller callback]

    PROVIDER --> LIBS[Vetted libraries<br/>classical, symmetric, PQC, hybrid]

    SIM[pqc-sim<br/>deterministic simulation] -.-> ENGINE
    SIM -.-> TIME
    SIM -.-> LIFECYCLE
    SIM -.-> SESSION
    SIM -.-> STATE

    BENCH[pqc-bench - proposed<br/>real-implementation benchmarks] -.-> PROVIDER
    BENCH -.-> ENGINE
    BENCH -.-> SESSION

    TESTKIT[pqc-testkit<br/>fixtures] -.-> SIM
    TESTKIT -.-> PROTOCOL
```

### Proposed crate additions

| Component | Responsibility | Justification | Status |
| --- | --- | --- | --- |
| `pqc-lifecycle` | Key evolution and compromise planning: versions, lineage, purposes, rotation, retirement, revocation, successor selection, propagation plans | Keeps `pqc-state` a storage/record boundary and gives evolution policy a pure planning home | Proposed; design Phase 2 (PB-210), implementation Phase 4 (PB-407) |
| `pqc-session` | Session lifecycle and compromise-recovery state machine and planning over metadata | Sessions span keys, time, operations, and recovery; stateless selection cannot express them | Proposed; design Phase 2 (PB-208), implementation Phase 5 (PB-506, PB-507) |
| `pqc-protocol` | Reviewed protocol message encodings, state machines, and transcript handling using provider operations | Protocol code has the highest review bar and must be isolated from policy, adapters, and state | Proposed; implementation Phase 3 (PB-305) only after the Phase 2 gate |
| `pqc-custody` | Opaque secret handles; generation, use, and destruction interfaces; OS keystore/HSM/caller integration | Categorically different from metadata; required before any key operation | Proposed; design PB-403, implementation Phase 4 |
| `pqc-bench` | Reproducible benchmarking of planning and real adapter/session implementations | Real timing/cost measurement is not deterministic simulation and must not be presented as security evidence | Proposed; Phase 6 (PB-607) |
| Provider-neutral boundary | Rename `pqc-pqc` to `pqc-provider` or split neutral contracts from class-specific adapter crates | Historical name does not describe classical/symmetric/PQC scope; change deferred until provider evaluation | Decision Phase 1 (PB-102) |
| Durable state backend crate(s) | Concrete backend(s) implementing `pqc-state` | Keeps storage dependencies and backend choices out of `pqc-state`/`pqc-core` | Design/implementation Phase 4 (PB-409) |

Exact APIs and dependencies of the remaining proposed crates are subject to
their phase gates and design review. The implemented `pqc-time` crate is
documented above; lifecycle/session-specific deadline and cryptoperiod
consumers remain future work. If a proposed crate is not justified, the
capability stays in a smaller component. If `pqc-engine` becomes too broad, a
later ADR may split orchestration planning into `pqc-orchestrator`.

### Capability architecture

#### Adaptive cryptographic orchestration

Orchestration is PQC's organizing capability. The intended flow is:

```text
intent + security context + policy + metadata state + explicit time
        │
        ▼
policy evaluation (requirements and constraints)
        │
        ▼
candidate orchestration plan(s) over catalog capabilities
        │
        ▼
deterministic validation and selection of an explainable plan
        │
        ▼
execution coordination through approved protocol, provider, and custody boundaries
```

A plan describes *which* kinds of operations, keys, sessions, and lifecycle
actions are required and under which constraints; it contains no secret
material and performs no cryptography. Execution must bind to the selected plan
and descriptor, fail closed on mismatch, and never silently substitute an
algorithm. Planning is deterministic for the same explicit inputs. Whether
policy is expressed as Rust traits, a declarative format, or both is an open
design question (PB-501).

Orchestration does not imply automatic peer negotiation or autonomous trust.
Negotiation, if ever supported, requires reviewed protocol design. Compromise
signals come from callers or operators; PQC is not an intrusion-detection
system.

#### Classical and post-quantum cryptographic integration

The provider boundary treats classical symmetric/asymmetric algorithms, KDFs,
post-quantum algorithms, and hybrid constructions as first-class provider
capabilities. Provider descriptors declare class, family, optional category,
and status; these declarations are unverified metadata. All primitives and
constructions come from evaluated libraries or reviewed combinations built from
them. Hybrid designs require published analysis and independent review
([protocol-design.md](protocol-design.md)).

Post-quantum cryptography is a major capability: it drives provider
evaluation, postures, migration planning, and hybrid analysis. It does not
define the whole architecture or justify claims of quantum resistance.

#### Algorithm agility and security policy

The implemented postures and deterministic selection order are the first
policy primitive. Planned extensions include versioned policy inputs (deployment
profile, regulatory constraints, retention, explicit temporal windows,
lifecycle state), migration and deprecation planning, and policy authoring
guidance. Policy remains caller-owned and explicit. No hidden default, remote
policy fetch, telemetry, or automatic relaxation is planned. Policy validation
should report misconfiguration rather than silently changing a posture.

#### Cryptographic state and key evolution

`pqc-state` remains the metadata record and storage contract. Proposed
`pqc-lifecycle` would own pure planning over those records and explicit time,
covering key versions/generations, purposes, lineage, rotation, retirement,
revocation, compromise propagation, successor selection, and re-protection
planning. Secret material never enters either crate. Coordination between
metadata updates and custody actions needs defined ordering, idempotency, and
reconciliation semantics (PB-408) rather than an assumed atomic transaction.
No erasure guarantee follows from deleting metadata or marking a key
`Destroyed`.

#### Temporal coordination

Temporal coordination is shared infrastructure. `pqc-time` evaluates explicit,
caller-supplied time values against validity windows, epochs, schedules, and
explicit grace periods, with fail-closed checks for missing time, drift beyond
a caller-supplied tolerance, rollback, and out-of-schedule timestamps. It never
reads a system clock itself, never uses time as entropy, and produces
deterministic outcomes for the same inputs. `pqc-engine` evaluates
`TemporalPolicy` against a validated `TemporalContext`, and `pqc-sim` replays
temporal scenarios with structured traces. Skew, rollback, missing time, and
inconsistent time across nodes remain documented assumptions and policy inputs
(T-15, T-16), not hidden guarantees. Lifecycle cryptoperiods, session
lifetimes, and integration boundaries that read an operating-system clock
remain future work outside the pure crates.

#### Session lifecycle and compromise recovery

Sessions are stateful, time-aware coordination contexts. A future
`pqc-session` component is expected to model non-secret session metadata and a
state machine covering establishment, active use, rekey due, expiry, close,
failure, suspected or confirmed compromise, containment, recovery, and
re-establishment. The exact states and transitions are design work (PB-208),
not fixed here. Recovery uses caller/operator-supplied compromise signals,
metadata transitions, revocation, successor activation, and re-establishment
plans; partial failure and stale keys or sessions must be handled explicitly.
PQC cannot detect compromise by itself and does not promise recovery.

#### Simulation, benchmarking, and adversarial evaluation

These are three different activities with different evidence:

| Activity | Home | What it can show | What it cannot show |
| --- | --- | --- | --- |
| Deterministic simulation | `pqc-sim` (existing, expanded) | Policy, temporal, lifecycle, session, and recovery planning behavior on explicit scenarios; reproducibility and edge cases | Security of any provider, protocol, or real deployment |
| Benchmarking | `pqc-bench` (proposed) | Runtime, latency, memory, or cost of real implementations under recorded conditions | Side-channel resistance, security, or correctness by itself |
| Adversarial evaluation | `pqc-sim` scenarios, `pqc-testkit` fixtures, fuzz/property tests, independent review | Whether specified misuse, downgrade, replay, temporal, compromise, or recovery cases are handled as designed | A security proof or absence of unknown flaws |

Simulation stays deterministic, offline, clock-free, and crypto-free.
Benchmarking may use real providers and host timing but reports only measured
performance under stated conditions. Adversarial evaluation spans the
workspace and external review. None of these replaces the audit and review
gates.

### Boundary expectations for future crypto and orchestration code

Any future operation-level provider interface or execution path must at minimum
address:

- **Secret handling:** ownership, zeroization, and non-cloneable types for
  secret material; opaque handles at orchestration layers.
- **Error semantics:** explicit failure without leaking secret-dependent detail
  or silently falling back to another algorithm.
- **Policy and plan binding:** operations bind to the selected descriptor, key
  record, and orchestration plan; no silent substitution or downgrade.
- **Input validation:** ciphertext, public key, signature, identifier, and
  encoding lengths validated at the adapter or protocol boundary when required
  by the standard.
- **Randomness:** sourced only from an approved operating-system or provider
  facility through a reviewed adapter, never from PQC code and never from time.
- **Temporal handling:** explicit time inputs, documented skew/rollback
  assumptions, no time-derived secrets.
- **Testing:** standard known-answer tests, negative tests, property tests, and
  fuzzing of parsing surfaces.

These are requirements to design against, not claims about existing code.

## Determinism and purity

The current foundation is deterministic and side-effect free with respect to
external systems:

- No I/O, networking, threads, async runtime, system clock, or RNG is used in
  `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-engine`, `pqc-sdk`, or `pqc-sim`.
- The in-memory store mutates only caller-owned memory.
- Tests rely on fixed values and do not depend on timing.

`pqc-time` and the temporal simulation path preserve this property today.
Future pure planning crates (`pqc-lifecycle`, `pqc-session`) and expanded
simulation must preserve it as well. Provider adapters and custody will need
randomness and external calls; those operations must stay outside the pure
planning path so that planning, policy, and simulation remain reproducible.

## API and versioning posture

- Workspace version: `0.1.0`, `publish = false`.
- MSRV: Rust `1.85` (edition 2024). The MSRV may rise when vetted dependencies
  require it, with an ADR and changelog note.
- Pre-1.0: breaking changes are allowed in minor releases, but must be
  documented.
- `pqc-core` is intended to be the most stable interface; `pqc-sdk` is the
  recommended application entry point once stabilised.
- `#[non_exhaustive]` is used on public enums to allow additive evolution.

## Open architectural questions

1. What is the first concrete protocol scope: key establishment only, signature
   workflows, or an envelope format? Each has different review needs.
2. Should provider naming become `pqc-provider`, or should neutral contracts and
   PQC/classical adapters split into separate crates?
3. Should policy be Rust traits, a versioned declarative format, or both, and
   how should plans be explained and validated without a network service?
4. How should peer capabilities be represented without making downgrade
   handling implicit?
5. How should orchestration plans represent ordering, failure policy, and
   recovery without embedding cryptographic constructions?
6. How should cross-node time disagreement, authenticated time sources, and
   grace-period policy be handled beyond the explicit per-coordinator
   assumptions and fail-closed checks implemented in `pqc-time`?
7. Where do session records live, who owns transitions, and how are they
   reconciled with custody and orchestration state?
8. What is the boundary between `pqc-state` metadata, proposed `pqc-lifecycle`
   planning, and proposed `pqc-custody` handles?
9. Which provider ecosystem(s) meet the evaluation bar for the first classical
   and PQC adapters, and how will evidence and vectors be sourced and versioned?
10. How should benchmarking and adversarial evaluation results be recorded so
    they inform decisions without being mistaken for security assurance?

Answers require ADRs and review. Until then, the workspace stays at the
metadata and selection foundation described above.
