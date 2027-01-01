# Roadmap

- **Status:** planning document for a pre-alpha project
- **Last reviewed:** 2027-01-01
- **Scope basis:** [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0009](adr/0009-proposed-component-additions.md),
  [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md),
  [ADR-0011](adr/0011-deterministic-orchestration-pipeline.md),
  [ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
  [ADR-0015](adr/0015-classical-provider-integration.md),
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)

This roadmap describes gates, not delivery dates. A phase is complete only when
its exit criteria and backlog items are satisfied. Phases may overlap in
research, but implementation gates are sequential. The detailed work items and
acceptance criteria are in [product-backlog.md](product-backlog.md).

PQC's scope is **adaptive cryptographic orchestration across classical and
post-quantum cryptography**, covering state and key evolution, temporal
coordination, algorithm agility and security policy, session lifecycle and
compromise recovery, and simulation/benchmarking/adversarial evaluation.
Post-quantum cryptography is a major capability in this roadmap, not the whole
roadmap.

> Nothing in this roadmap promises production readiness, certification,
> quantum resistance, or a particular security level. Any real-world pilot
> requires the Phase 2 and Phase 6 review gates.

## Capability coverage by phase

| Capability | Phase 0 | Phase 1 | Phase 2 | Phase 3 | Phase 4 | Phase 5 | Phase 6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Adaptive orchestration | Selection + Sprint 1 single-request orchestration pipeline + Sprint 2 declared executable operations | Operation contracts | Orchestration design | Multi-step planning + plan binding | State/custody coordination | Policy/richer planning, SDK | Adversarial plans |
| State and key evolution | Metadata lifecycle | — | Evolution design | — | Evolution model + workflows | Migration planning | Compromise-path evaluation |
| Temporal coordination | Caller timestamps + Sprint 1 `pqc-time` core and temporal selection simulation | — | Time design (core recorded in ADR-0010) | — | Temporal engine (core implemented in Sprint 1; lifecycle/session consumers pending) | Time-driven sessions/rekey | Clock-abuse evaluation |
| Classical + PQC integration | Metadata classes + Sprint 2 ML-KEM-768 adapter + Sprint 3 ML-DSA-65 adapter + Sprint 4 X25519/Ed25519 adapters and X-Wing research | Provider evaluation + naming | Hybrid/downgrade design | Vetted adapters + approved hybrids | — | Migration/deprecation policy | Adversarial provider tests |
| Algorithm agility and policy | Postures + selection | Catalog metadata | Policy extension requirements | Plan binding | — | Versioned policy + migration | Claim/evidence review |
| Session lifecycle and recovery | — | — | Session/recovery design | Operation prerequisites | Custody/time/state prerequisites | Session engine + recovery workflows | Replay/recovery evaluation |
| Simulation, benchmarking, adversarial evaluation | Selection simulation | — | Design test plans | KAT/negative/fuzz tests | Fake-custody/time tests | Expanded simulation | Benchmarks, adversarial corpus, audit, pilots |

## Phase overview

| Phase | Objective | Status | Exit gate (summary) |
| --- | --- | --- | --- |
| **0. Engineering foundation and scope baseline** | Workspace, domain model, deterministic selection, metadata state, simulation, docs, CI, scope reassessment, plus Sprint 1 temporal/orchestration-pipeline slices, Sprint 2 ML-KEM-768 provider slice, Sprint 3 ML-DSA-65 signature slice, and Sprint 4 X25519/Ed25519 classical provider slice | Baseline, Sprint 1, Sprint 2, Sprint 3, and Sprint 4 slices implemented locally; hosted CI run pending | Workspace builds, tests, lints, and docs clean; broader scope and proposed components accepted in ADRs |
| **1. Cryptographic substrate and provider-neutral integration** | Evaluate classical and post-quantum library ecosystems; define provider boundary, operation requirements, and agility metadata | Planned | Evaluation matrix, provider/naming ADR, catalog metadata design, updated supply-chain policy and threat model |
| **2. Adaptive orchestration, protocol, session, and temporal design** | Complete independently reviewed designs for orchestration, the first protocol, session lifecycle and recovery, temporal coordination, and key evolution | Planned | Reviewed specs/ADRs, hybrid/downgrade/time/recovery analysis, test plan, updated threat model |
| **3. Vetted providers, approved protocol, and orchestration kernel** | Wrap evaluated classical/PQC libraries, implement approved protocol and hybrid constructions, and build deterministic orchestration planning and plan binding | Planned | Reviewed adapters, standard vectors, negative/fuzz/interoperability tests, deterministic plan tests |
| **4. State, key evolution, temporal coordination, and custody** | Add durable metadata storage, a separate custody boundary, deterministic temporal evaluation, and key-evolution workflows | Planned | Durable store passes contract tests; custody/time/evolution designs reviewed and implemented; no secrets in metadata |
| **5. Adaptive policy, session lifecycle, recovery, SDK, and simulation** | Expand policy and migration planning, implement session lifecycle and recovery workflows, harden the SDK, and expand simulation | Planned | Policy validation, session/recovery tests, API review, deterministic temporal/lifecycle/session simulations |
| **6. Benchmarking, adversarial evaluation, audit, and pilots** | Add reproducible benchmarks, adversarial evaluation corpus, side-channel review, independent audit, and constrained pilots | Planned | Evidence recorded with scope/limits; audit findings resolved; adversarial suites pass; pilots explicitly non-production |

## Phase 0 — Engineering foundation and scope baseline (current)

**Goal:** create a sound, honest skeleton on which the broader adaptive
cryptographic orchestration architecture can be built without architectural
regret.

Delivered in the baseline:

- Seven-crate workspace with dependency direction enforced by CI for
  `pqc-core`.
- Domain vocabulary, provider metadata boundary, metadata-only state store,
  deterministic selection engine, SDK facade, simulation harness, and testkit.
- README, license, contribution and security policies, architecture, threat
  model, pre-design protocol constraints, security invariants, references,
  roadmap, product backlog, and ADRs 0001–0006 (extended by ADRs 0007–0009
  in the scope reassessment).
- Formatting, linting, test, MSRV, rustdoc, and `cargo-deny` CI configuration.
- Scope reassessment: README, architecture, threat model, roadmap, backlog, and
  crate docs reframed around adaptive cryptographic orchestration; ADR-0007
  (scope), ADR-0008 (temporal coordination), and ADR-0009 (proposed component
  additions) accepted. No new crates or cryptographic behavior added.
- Sprint 1 cross-phase slice (PB-015): deterministic `pqc-time` crate with
  explicit timestamps, windows, epochs, schedules, grace periods, and
  fail-closed clock validation ([ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md));
  temporal policy integration in `pqc-engine`; temporal scenarios and
  structured traces in `pqc-sim`; runnable `temporal_orchestration` example
  with a static baseline; tests for determinism, boundaries, rollback, drift,
  missing time, invalid schedules, availability changes, policy changes, and
  fail-closed behavior. No cryptography, session/lifecycle engine, or other
  proposed crate added.
- Sprint 1 cryptographic orchestration pipeline slice (PB-016): caller-facing
  `CryptographicRequest`, explicit provider descriptors and availability,
  deterministic `Orchestrator::plan` producing structured `ExecutionPlan`s or
  explicit `RejectionReason`s ([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)),
  `HybridPreferred` posture over declared metadata only, orchestration scenario
  traces in `pqc-sim`, runnable examples, and tests. Still metadata-only with
  no cryptography, primitives, invented hybrids, or secret material.
- Sprint 2 cross-phase slice (PB-017): pinned RustCrypto `ml-kem = 0.3.3`
  adapter in `pqc-pqc::ml_kem` with key generation, public-key import/export,
  encapsulation, ciphertext validation, decapsulation, opaque redacted
  zeroizing secret types, NIST ACVP vector provenance/tests, and a
  non-default `test-vectors` feature
  ([ADR-0012](adr/0012-ml-kem-provider-integration.md)); generic provider
  operation-capability declarations; `executable_operations` in selections and
  plans derived only from the selected available provider; unavailable-provider
  rejection in `Engine` and `Orchestrator`; simulator trace and example
  updates. The local `cargo-deny` run then found `RUSTSEC-2026-0385` in
  transitive `ctutils` 0.4.2; `Cargo.lock` pins the fixed `ctutils` 0.4.9 and
  the workspace MSRV rises to Rust 1.87 under
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md). No
  protocol, custody, key storage, hybrid combiner, KDF, session engine, or new
  crate.
- Sprint 3 cross-phase slice (PB-018): pinned RustCrypto `ml-dsa = 0.1.3`
  adapter in `pqc-pqc::ml_dsa` for FIPS 204 ML-DSA-65 pure external
  signing-key generation, verifying-key import/export validation, hedged
  signing, verification, opaque non-`Clone` redacted zeroizing signing-key
  types, typed errors, NIST ACVP keygen/siggen/sigver vector
  provenance/tests, and a non-default `test-vectors` feature
  ([ADR-0014](adr/0014-ml-dsa-provider-integration.md)); four signature
  operations appended to `ProviderOperation` (nine total) with ML-KEM declaring
  only its five KEM operations; ML-DSA example and SDK re-exports. No MSRV
  change, protocol, peer authentication, custody, key storage, pre-hash/
  external-mu interface, hybrid combiner, KDF, session engine, or new crate.
- Sprint 4 cross-phase slice (PB-019): pinned dalek `x25519-dalek = 3.0.0`
  and `ed25519-dalek = 3.0.0` adapters in `pqc-pqc::x25519` and
  `pqc-pqc::ed25519` for RFC 7748 key agreement and RFC 8032 pure signatures,
  with fallible direct `getrandom = 0.4.4` key generation, opaque non-`Clone`
  redacted zeroizing secret/shared-secret types, explicit raw shared-secret
  exposure boundary, non-contributory X25519 rejection, strict Ed25519
  verification, typed fail-closed errors, RFC 7748/RFC 8032 vector
  provenance/tests, three appended key-agreement operations (twelve total),
  orchestration coexistence tests, and a `classical_providers` SDK example
  ([ADR-0015](adr/0015-classical-provider-integration.md)); design-only
  X-Wing research and review gates in
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md) with no combiner or
  KDF implementation. The new classical graph pins `curve25519-dalek 5.1.1`
  (fix for `RUSTSEC-2026-0620`) and `ed25519-dalek 3.0.0` (fix for
  `RUSTSEC-2022-0093`) with no advisory ignores; no MSRV change, protocol,
  symmetric/KDF adapter, custody, hybrid combiner, session engine, or new crate.

Exit criteria:

- [x] Workspace builds and tests pass locally on stable Rust.
- [x] `cargo fmt --check`, Clippy with `-D warnings`, and rustdoc with
      `-D warnings` pass locally.
- [x] Foundation documentation and ADRs exist and cross-link.
- [x] No custom cryptographic primitives or protocol implementation is present;
      third-party dependencies are limited to pinned provider crates adopted
      under ADR-0012, ADR-0014, and ADR-0015 (plus direct `getrandom`) and
      confined to `pqc-pqc`.
- [x] `cargo-deny check` (0.22.3) passes locally with the committed
      `deny.toml` after updating transitive `ctutils` to 0.4.9 for
      `RUSTSEC-2026-0385`.
- [x] MSRV 1.87.0 check passes locally
      (`cargo +1.87.0 check --workspace --all-targets --all-features --locked`),
      as recorded in
      [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md).
- [x] Scope reassessment documented: post-quantum cryptography is a major
      capability, not the whole purpose; seven capability areas and proposed
      components recorded.
- [ ] First hosted CI run is green (pending repository hosting; nothing has
      been pushed).

## Phase 1 — Cryptographic substrate and provider-neutral integration

**Goal:** decide which maintained library ecosystems satisfy PQC's classical
and post-quantum needs, how the provider boundary should be named and
structured, and what metadata and evidence future adapters must provide.

Activities:

- Score candidate providers against the checklist in
  [references.md](references.md) across algorithm categories: classical
  symmetric, classical asymmetric/key agreement, hash/KDF, post-quantum KEM and
  signatures, and hybrid-related components. Record dated evidence, audit
  scope, maintenance, `unsafe`/FFI, secret handling, failure semantics, license,
  MSRV, platform support, and validation scope. The ML-KEM-768, ML-DSA-65, and
  X25519/Ed25519 evaluations are recorded in
  [ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md), and
  [ADR-0015](adr/0015-classical-provider-integration.md), with the transitive
  advisory/MSRV outcome in
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md) and
  design-only X25519 + ML-KEM hybrid research in
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md); the broader
  cross-category evaluation (symmetric, hash/KDF, other post-quantum parameter
  sets) remains open.
- Record the provider approach in an ADR, including whether `pqc-pqc` remains
  the single provider boundary or is renamed/split into a neutral contract and
  class-specific adapters.
- Define operation-level adapter requirements for classical and post-quantum
  operations: opaque secret types, zeroization, error semantics, algorithm
  binding, no silent fallback, and randomness only from approved provider/OS
  facilities.
- Define catalog metadata needed for agility across classical, post-quantum,
  hybrid, and symmetric algorithms, including status, deprecation, and
  migration hints, without adopting a full policy format prematurely.
- Define provider conformance and validation evidence requirements (known-answer
  vectors, negative cases, provenance, platform notes).
- Update the threat model and supply-chain policy.

Exit gate: accepted provider/naming ADR(s), evaluation evidence recorded for
both classical and post-quantum categories, catalog metadata and conformance
requirements accepted, no unresolved license or maintenance blockers for the
selected path, and no security or quantum-resistance claim beyond evidence.

## Phase 2 — Adaptive orchestration, protocol, session, and temporal design

**Goal:** produce independently reviewed designs for the broader engine before
any protocol, orchestration execution, key operation, or secret handling is
implemented.

Activities:

- Choose the first protocol scope (key establishment, signature workflow,
  envelope, or other) and record it in an ADR with explicit non-goals.
- Specify message encodings, state machine, versioning, domain separation,
  transcript binding, failure behavior, key derivation, and downgrade
  resistance; analyze hybrid combiners against current literature.
- Specify the **adaptive orchestration model**: intent, policy and context
  evaluation, candidate plan generation, deterministic plan selection,
  explainability, failure policy, and binding to descriptors, keys, sessions,
  and custody handles.
- Specify **session lifecycle and compromise recovery**: non-secret session
  metadata, states and transitions, time-driven expiry/rekey, failure handling,
  caller/operator-supplied compromise signals, containment, recovery, and
  re-establishment, with explicit limits.
- Specify **temporal coordination** under ADR-0008: time types, injected time
  boundary, validity windows, cryptoperiods, schedules, deadlines, grace
  periods, and skew/rollback assumptions.
- Specify **key evolution**: versions/generations, lineage, purposes, rotation,
  retirement, revocation, compromise propagation, successor selection, and
  data re-protection planning.
- Define known-answer, negative, downgrade, temporal-edge, session, recovery,
  and interoperability test plans.
- Obtain independent cryptographic/security review and resolve findings.

Exit gate: reviewed specifications and ADRs for protocol, orchestration,
sessions/recovery, temporal coordination, and key evolution; updated threat
model and invariants; test and evaluation plan; no open critical design
findings. See
[protocol-design.md](protocol-design.md#exit-criteria-before-protocol-implementation).
No protocol, orchestration execution, or secret-handling implementation before
this gate.

## Phase 3 — Vetted providers, approved protocol, and orchestration kernel

**Goal:** implement the approved design using only vetted libraries, with
verifiable behavior and deterministic, explainable planning.

Activities:

- Adopt evaluated provider crates with pinned versions and license review for
  the approved classical and post-quantum algorithms.
- Implement provider operation adapters behind the accepted provider boundary
  with explicit secret handling, error mapping, and no silent fallbacks.
- Implement the approved protocol exactly as specified, with domain separation
  and policy binding.
- Implement approved hybrid constructions only as specified and reviewed,
  using vetted libraries; never design a combiner ad hoc.
- Implement deterministic orchestration planning in `pqc-engine`: produce
  explainable plans from policy, context, catalog, metadata, explicit time, and
  session intent; reject mismatches rather than fall back.
- Bind operation execution to selected plans and key records; fail closed on
  descriptor, plan, or key-status mismatch.
- Add standard known-answer tests, negative tests, property tests, fuzz targets
  for parsing surfaces, and an interoperability harness.

Exit gate: all tests pass, dependency policy passes, adapter and orchestrator
reviews completed, and any deviation from approved specifications is documented
and reviewed.

## Phase 4 — State, key evolution, temporal coordination, and custody

**Goal:** make cryptographic state durable, time-aware, evolvable, and
separated from secret custody.

Activities:

- Design and implement a durable `StateStore` backend (in a separate backend
  crate if accepted by ADR) with concurrency, transactions, backup, and
  access-control expectations documented; extract shared contract tests.
- Write the custody ADR and interface (proposed `pqc-custody`): opaque secret
  handles, ownership, zeroization, caller-supplied OS keystore/HSM integration,
  and prohibition of secret material in `pqc-state`, plans, and sessions.
- Extend the accepted temporal design and implemented `pqc-time` core with
  lifecycle cryptoperiods and session/key deadline consumers once
  `pqc-lifecycle` and `pqc-session` exist; evaluate schedules, windows,
  effective dates, and deadlines using explicit public time inputs only.
- Implement the accepted key-evolution model (proposed `pqc-lifecycle` or a
  reviewed alternative): metadata versions, lineage, purposes, rotation,
  retirement, revocation, and compromise propagation plans.
- Define and test metadata/custody coordination semantics: ordering,
  idempotency, partial-failure reconciliation, and explicit limits; do not
  assume atomicity that has not been demonstrated.
- Define access-control, confidentiality, and integrity expectations for
  metadata and plans.

Exit gate: conformance tests pass across stores, custody boundary is reviewed,
temporal engine and key-evolution planning match their designs with passing
tests, no secret material can enter metadata records through the public API, and
temporal rules are shown to be deterministic and clock-free inside pure crates.

## Phase 5 — Adaptive policy, session lifecycle, recovery, SDK, and simulation

**Goal:** make the broader engine usable for integrators through explicit
policy, session and recovery workflows, a stable facade, and rich deterministic
simulation.

Activities:

- Extend policy inputs carefully (for example deployment profile, regulatory
  constraints, retention, explicit temporal windows, lifecycle state) with
  versioning and validation.
- Define policy-driven migration and deprecation planning, including classical
  to post-quantum and hybrid paths, without automatic unreviewed data
  re-protection or quantum-resistance claims.
- Implement the accepted session lifecycle and compromise-recovery design
  (proposed `pqc-session`), including time-driven expiry and rekey triggers,
  caller/operator compromise signals, containment, successor activation, and
  recovery plans with explicit limits.
- Define non-secret session metadata persistence and retention rules.
- Add policy validation and authoring guidance; any example profiles are marked
  as examples, not recommendations.
- Review `pqc-sdk` ergonomics and define versioning, deprecation, and feature
  flag policies.
- Expand `pqc-sim` to deterministic temporal, lifecycle, session, recovery, and
  adversarial what-if scenarios while keeping it offline, clock-free, and
  crypto-free.

Exit gate: API review completed, policy validation tests pass, session and
recovery workflows pass transition/failure tests, simulation reports are
deterministic and clearly non-security, and no commercial/network dependency has
entered the core.

## Phase 6 — Benchmarking, adversarial evaluation, audit, and pilots

**Goal:** evaluate the broader engine rigorously, with distinct evidence for
performance, adversarial behavior, and independent security review, before any
real-world trial.

Activities:

- Property-based tests, fuzzing, downgrade/replay/malformed-input suites, and
  mutation testing where practical; include temporal edge cases, stale
  sessions, compromise propagation, recovery failure, and key-evolution faults.
- Build a reproducible benchmarking harness (proposed `pqc-bench`) for
  orchestration planning and approved provider/session operations, recording
  environment, versions, inputs, and limits; benchmark results are performance
  evidence only and exclude secrets.
- Build an adversarial evaluation corpus and exercises (policy misuse, time
  manipulation, provider substitution, downgrade, recovery failures, resource
  exhaustion) and document findings.
- Maintain an evaluation evidence register linking claims to tests, benchmarks,
  adversarial findings, and audit scope.
- Review side-channel and timing behavior of protocol logic, adapters, session
  handling, and error paths, documenting residual risks.
- Commission an independent security audit with remediation and a public
  summary within responsible-disclosure limits.
- Run constrained pilots with explicit risk acceptance, monitoring, and exit
  criteria; harden supply chain (SHA-pinned Actions, signed releases and SBOM
  if releases are produced).

Exit gate: audit findings resolved or explicitly accepted with rationale,
adversarial suites passing, benchmark and evaluation scope recorded without
overclaiming, and pilot scope documented as non-production unless evidence
justifies otherwise.

## Sequencing rules

- No protocol code before the Phase 2 review gate.
- No cryptographic primitives or custom combiner/KDF/RNG code ever
  ([ADR-0003](adr/0003-no-custom-cryptography.md)).
- No secret material in `pqc-state`, orchestration plans, session metadata, or
  evaluation reports; custody handles stay opaque.
- No proposed crate is added without an accepted design ADR and its phase gate.
- Time is public scheduling input, never a source of secret entropy; pure
  crates never read clocks ([ADR-0008](adr/0008-temporal-coordination-as-public-input.md)).
- No new third-party dependency without an ADR, license check, and `cargo-deny`
  pass; current provider dependencies are pinned and confined to `pqc-pqc`
  ([ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
  [ADR-0015](adr/0015-classical-provider-integration.md)).
- No commercial control plane, telemetry, or paid API in the core crates.
- No claim of quantum resistance, audit, or production readiness without
  evidence and review.
- Threat model, invariants, and backlog are updated at every phase gate.

## Not on the roadmap

- A hosted service, paid tier, or proprietary feature gate.
- Custom cryptographic primitives, combiners, or protocol inventions for their
  own sake.
- A promise of certification, quantum resistance, or a particular timeline.
- Production support commitments while the project is pre-alpha.
- Autonomous compromise detection or unqualified recovery guarantees.
