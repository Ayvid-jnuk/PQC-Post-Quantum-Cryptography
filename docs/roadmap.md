# Roadmap

- **Status:** planning document for a pre-alpha project
- **Last reviewed:** 2026-12-30

This roadmap describes gates, not delivery dates. A phase is complete only when
its exit criteria and backlog items are satisfied. Phases may overlap in
research, but implementation gates are sequential. The detailed work items and
acceptance criteria are in [product-backlog.md](product-backlog.md).

> Nothing in this roadmap promises production readiness, certification, or a
> particular security level. Any real-world pilot requires the Phase 2 and
> Phase 6 review gates.

## Phase overview

| Phase | Objective | Status | Exit gate (summary) |
| --- | --- | --- | --- |
| **0. Engineering foundation** | Workspace, domain model, deterministic selection, metadata state, docs, CI | Baseline implemented locally; hosted CI run pending | Workspace builds, tests, lints, and docs are clean; foundation docs and ADRs accepted |
| **1. Provider evaluation and adapter contract** | Evaluate maintained libraries; define requirements for future provider adapters | Planned | Evaluation matrix, provider ADR, updated supply-chain policy, threat-model update |
| **2. Protocol scope, design, and review** | Choose a narrow protocol scope and complete an independently reviewed design before any protocol code | Planned | Scope ADR, protocol specification, hybrid/downgrade analysis, test-vector plan, independent review |
| **3. Vetted provider adapters and conformance** | Wrap evaluated libraries, implement approved protocol design, and verify against standard vectors | Planned | Adapters use only vetted libraries; standard known-answer tests, negative tests, and interoperability checks pass |
| **4. Lifecycle, persistence, and key custody** | Add durable metadata storage and a separate key-custody boundary without mixing secrets into `ace-state` | Planned | Durable store passes contract tests; custody interface reviewed; no secret material in metadata |
| **5. Adaptive policy, SDK hardening, simulation** | Expand context and policy inputs, stabilise public APIs, and improve scenario tooling | Planned | Policy validation, versioning/deprecation policy, SDK review, expanded deterministic simulations |
| **6. Adversarial testing, audit, pilot evaluation** | Subject the implementation to fuzzing, side-channel review, independent audit, and constrained pilots | Planned | Audit findings resolved or documented; side-channel and adversarial tests complete; pilot risk accepted explicitly |

## Phase 0 — Engineering foundation (current)

**Goal:** create a sound, honest skeleton on which cryptographic work can be
added without architectural regret.

Delivered in the initial baseline:

- Seven-crate workspace with dependency direction enforced by CI for
  `ace-core`.
- Domain vocabulary, provider metadata boundary, metadata-only state store,
  deterministic selection engine, SDK facade, simulation harness, and testkit.
- README, license, contribution and security policies, architecture, threat
  model, pre-design protocol constraints, security invariants, references,
  roadmap, product backlog, and ADRs.
- Formatting, linting, test, MSRV, rustdoc, and `cargo-deny` CI configuration.

Exit criteria:

- [x] Workspace builds and tests pass locally on stable Rust.
- [x] `cargo fmt --check`, Clippy with `-D warnings`, and rustdoc with
      `-D warnings` pass locally.
- [x] Foundation documentation and ADRs exist and cross-link.
- [x] No cryptographic primitives, protocol implementation, or third-party
      dependency is present.
- [x] `cargo-deny check` (0.22.3) passes locally with the committed
      `deny.toml`.
- [x] MSRV 1.85.0 check passes locally
      (`cargo +1.85.0 check --workspace --all-targets --all-features --locked`).
- [ ] First hosted CI run is green (pending repository hosting; nothing has
      been pushed).

## Phase 1 — Provider evaluation and adapter contract

**Goal:** decide which maintained library ecosystems could satisfy ACE's
requirements, without adding any cryptographic operation to the engine.

Activities:

- Score candidate providers against the checklist in
  [references.md](references.md): maintenance, audit status, `unsafe`/FFI,
  secret handling, failure semantics, license, MSRV, platform support, and
  validation scope.
- Record the chosen approach in a provider ADR and update `deny.toml` and the
  dependency policy.
- Draft requirements (not implementations) for operation-level traits: opaque
  secret types, zeroization, error semantics, and algorithm binding.
- Update the threat model and supply-chain notes.

Exit gate: provider ADR accepted, evaluation evidence recorded, no unresolved
license or maintenance blockers for the selected path, and no security claim
beyond what evidence supports.

## Phase 2 — Protocol scope, design, and review

**Goal:** produce a reviewed specification for a narrow first protocol scope
before writing protocol code.

Activities:

- Choose the first scope (key establishment, signature workflow, envelope, or
  other) and record it in an ADR with explicit non-goals.
- Specify message encodings, state machine, versioning, domain separation,
  transcript binding, failure behavior, key derivation, and downgrade
  resistance.
- Analyze hybrid combiners against current literature and state adversary
  models precisely.
- Define known-answer, negative, downgrade, and interoperability test plans.
- Obtain independent cryptographic/security review and resolve findings.

Exit gate: reviewed specification and ADR, updated threat model, test plan, and
no open critical design findings. See
[protocol-design.md](protocol-design.md#exit-criteria-before-protocol-implementation).

## Phase 3 — Vetted provider adapters and conformance

**Goal:** implement the approved design using only vetted libraries, with
verifiable behavior.

Activities:

- Adopt evaluated provider crates with pinned versions and license review.
- Implement `ace-pqc` operation adapters with explicit secret handling, error
  mapping, and no silent fallbacks.
- Implement the protocol exactly as specified, with domain separation and
  policy binding.
- Add standard known-answer tests, negative tests, fuzz targets for parsing
  surfaces, and an interoperability harness.

Exit gate: all tests pass, dependency policy passes, adapter review completed,
and any deviation from the specification is documented and reviewed.

## Phase 4 — Lifecycle, persistence, and key custody

**Goal:** make metadata state durable and define a separate boundary for secret
material.

Activities:

- Design and implement a durable `StateStore` backend with concurrency,
  transactions, backup, and access-control expectations documented.
- Extract shared contract tests for all stores.
- Write a custody ADR and interface: opaque secret handles, ownership,
  zeroization, caller-supplied storage/HSM integration, and prohibition of
  secret material in `ace-state`.
- Define rotation, retirement, compromise, and expiry workflows.

Exit gate: conformance tests pass across stores, custody boundary is reviewed,
and no secret material can enter metadata records through the public API.

## Phase 5 — Adaptive policy, SDK hardening, and simulation

**Goal:** make policy usable for real integrators without weakening the core's
independence.

Activities:

- Extend policy inputs carefully (for example peer capabilities or deployment
  profiles) with versioning and validation.
- Add policy validation and authoring guidance; any example profiles are marked
  as examples, not recommendations.
- Review `ace-sdk` ergonomics and define versioning, deprecation, and feature
  flag policies.
- Expand `ace-sim` scenarios and reports while keeping it deterministic and
  offline.

Exit gate: API review completed, policy validation tests pass, documentation
explains what is and is not guaranteed, and no commercial/network dependency
has entered the core.

## Phase 6 — Adversarial testing, audit, and pilot evaluation

**Goal:** test and review any implemented cryptography and protocol before any
real-world trial.

Activities:

- Property-based tests, fuzzing, downgrade/replay/malformed-input suites, and
  mutation testing where practical.
- Side-channel review of protocol logic and adapters, documenting residual
  risks.
- Independent security audit with remediation and a public summary within
  responsible-disclosure limits.
- Constrained pilots with explicit risk acceptance, monitoring, and exit
  criteria.
- Supply-chain hardening (for example SHA-pinned Actions, signed releases and
  SBOM if releases are produced).

Exit gate: audit findings resolved or explicitly accepted with rationale,
adversarial suites passing, and pilot scope documented as non-production unless
evidence justifies otherwise.

## Sequencing rules

- No protocol code before the Phase 2 review gate.
- No cryptographic primitives or custom combiner code ever
  ([ADR-0003](adr/0003-no-custom-cryptography.md)).
- No secret material in `ace-state`.
- No new third-party dependency without an ADR, license check, and `cargo-deny`
  pass.
- No commercial control plane, telemetry, or paid API in the core crates.
- Threat model, invariants, and backlog are updated at every phase gate.

## Not on the roadmap

- A hosted service, paid tier, or proprietary feature gate.
- Custom cryptographic primitives or protocol inventions for their own sake.
- A promise of certification or a particular timeline.
- Production support commitments while the project is pre-alpha.
