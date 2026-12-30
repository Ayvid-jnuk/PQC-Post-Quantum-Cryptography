# Product Backlog

- **Status:** initial backlog for the pre-alpha engineering foundation
- **Last updated:** 2026-12-30
- **Related:** [roadmap.md](roadmap.md), [security-invariants.md](security-invariants.md)

## How to read this backlog

Phases are **gates**: later work does not start until the gate for its
prerequisites is met. No dates or delivery commitments are implied.

**Status values**

- **Done (baseline):** implemented, tested, and documented in the initial
  foundation commit.
- **Blocked:** cannot proceed in the current environment; reason recorded.
- **Planned:** not started.

**Priority values**

- **P0:** gate blocker for the phase.
- **P1:** required before the next phase, but not the first task.
- **P2:** valuable, not gating.

**Definition of Done (applies to every item)**

1. Behavior and acceptance criteria are implemented and covered by tests, or
   the item is explicitly documentation/process-only.
2. Public APIs are documented; relevant docs, threat model, invariants, and
   ADRs are updated.
3. `cargo fmt --check`, Clippy with `-D warnings`, tests, doc tests, and rustdoc
   with `-D warnings` pass.
4. No new dependency without an ADR, license check, and `cargo-deny` pass; no
   custom cryptography; no `unsafe`.
5. Security claims match evidence. No "secure", "audited", "production-ready",
   or certification language is added without a completed review.
6. Review by someone other than the author once the project has multiple
   maintainers.

---

## Phase 0 — Engineering foundation

**Phase gate:** clean build, tests, formatting, linting, and documentation
locally; complete foundation docs; hosted CI confirmed once a remote exists.

### PB-001 — Establish the Cargo workspace and crate boundaries

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - Workspace contains `ace-core`, `ace-pqc`, `ace-state`, `ace-engine`,
    `ace-sdk`, `ace-sim`, and `ace-testkit`.
  - `cargo metadata` lists all seven packages; `cargo build --workspace
    --all-targets` succeeds.
  - Dependency direction matches [ADR-0001](adr/0001-workspace-and-crate-boundaries.md);
    `ace-core` has no dependencies.
  - Workspace lints forbid `unsafe` and warn on missing docs.

### PB-002 — Define the core domain vocabulary

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `AlgorithmId` validation, `AlgorithmFamily`, `AlgorithmClass`,
    `SecurityCategory`, `AlgorithmStatus`, `AlgorithmDescriptor`,
    `DataClassification`, `RetentionHorizon`, `SecurityContext`, and
    `PolicyPosture` exist and are documented.
  - Invalid identifiers and categories return typed errors.
  - Integration tests cover valid/invalid IDs, category mapping, descriptor
    getters, context getters, and posture class permissions.
  - `ace-core` has no third-party dependencies and performs no I/O.

### PB-003 — Add the provider metadata boundary

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `ace-pqc` defines the object-safe `Provider` catalog trait with
    `provider_id`, `descriptors`, and a default descriptor lookup.
  - Documentation states that descriptors are unverified declarations and that
    no cryptographic operations are exposed yet.
  - Tests cover provider identity, catalog access, and lookup hit/miss.

### PB-004 — Add metadata-only key lifecycle state

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `KeyId`, `KeyStatus`, `KeyRecord`, `StateError`, `StateStore`, and
    `MemoryStateStore` exist and are documented.
  - `KeyRecord` contains metadata only; no secret material fields.
  - Lifecycle transition matrix, immutability of algorithm/creation time,
    duplicate insert, missing update, listing order, and metadata deletion are
    tested.
  - Docs state that record deletion is not key destruction or erasure.

### PB-005 — Implement deterministic posture-based selection

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `Policy` trait maps `(&SecurityContext, AlgorithmFamily)` to
    `PolicyPosture`; closures with that signature implement it.
  - `Engine::select_algorithm` selects only `Active` descriptors of the
    requested family allowed by the posture.
  - Ranking is class, then category, then ascending identifier, as documented
    in [ADR-0005](adr/0005-deterministic-posture-based-selection.md).
  - Tests cover each posture, candidate/deprecated exclusion, ordering
    tie-breaks, catalog-order independence, no eligible algorithm, and
    context-adaptive policy.

### PB-006 — Expose the SDK facade and runnable example

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `ace-sdk` re-exports workspace types, keeps module aliases, and provides a
    `prelude`; it adds no logic.
  - A runnable `adaptive_selection` example uses only test fixtures and prints
    selections without crypto operations.
  - Facade tests pass.

### PB-007 — Add the deterministic simulation harness

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `Scenario`, `ScenarioOutcome`, `SimulationReport`, `run_scenarios`, and
    `run_with_engine` exist and are documented.
  - Outcome order matches input order; success and failure counts are correct.
  - Tests cover engine integration, custom evaluator, determinism, and empty
    input.
  - No I/O, cryptography, networking, or timing is used.

### PB-008 — Add test fixtures

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `TestProvider` and `descriptor` fixture helper exist and are tested.
  - Documentation marks the crate as non-production and non-cryptographic.

### PB-009 — Write foundation documentation and ADRs

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - README, LICENSE, CONTRIBUTING, SECURITY, .gitignore, architecture, threat
    model, protocol pre-design constraints, security invariants, references,
    roadmap, product backlog, and ADRs 0001–0006 exist.
  - Documents state pre-alpha status and do not claim encryption, audit,
    certification, or production readiness.
  - Internal relative links resolve.

### PB-010 — Configure formatting, linting, tests, docs, and supply-chain CI

- **Status:** Done (local) · **Priority:** P0
- **Acceptance criteria:**
  - `rustfmt.toml`, `rust-toolchain.toml`, workspace lints, and `deny.toml`
    exist.
  - CI workflow defines formatting, Clippy, cross-OS tests, doc tests, MSRV
    1.85.0, rustdoc, `cargo-deny`, and `ace-core` dependency checks.
  - Dependabot is configured for Cargo and GitHub Actions.
  - **Local note:** CI workflow was not executed on GitHub because no remote
    exists. `cargo-deny check` (0.22.3) and the MSRV 1.85.0 check were run
    locally and passed; the hosted CI run is tracked in PB-012.

### PB-012 — Confirm hosted CI, cargo-deny, and MSRV 1.85.0

- **Status:** Blocked (hosted run requires a remote repository) · **Priority:** P0
- **Acceptance criteria:**
  - First push/PR run of the CI workflow passes all jobs. *(Blocked: no remote
    exists and nothing has been pushed.)*
  - `cargo-deny check` passes with the committed `deny.toml`. *(Confirmed
    locally with cargo-deny 0.22.3.)*
  - `cargo +1.85.0 check --workspace --all-targets --all-features --locked`
    passes. *(Confirmed locally with Rust 1.85.0.)*
  - Any CI configuration fixes are committed. *(The cargo-deny invocation was
    corrected: `--all-features` is set in `deny.toml`, not passed on the
    command line.)*

### PB-013 — Pin GitHub Actions to commit SHAs

- **Status:** Planned · **Priority:** P1
- **Acceptance criteria:**
  - Every third-party action in `.github/workflows/` is pinned to a full commit
    SHA with a version comment.
  - Dependabot continues to propose updates.
  - Threat model T-04 and invariant INV-012 are updated.

---

## Phase 1 — Provider evaluation and adapter contract

**Phase gate:** accepted provider ADR, recorded evaluation evidence, updated
supply-chain policy, and no security claims beyond evidence.

### PB-101 — Evaluate provider candidates against a recorded checklist

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - At least the ecosystems listed in [references.md](references.md) are
    evaluated against all ten checklist criteria with dated sources.
  - Each candidate record notes audit scope, maintenance activity, `unsafe`/FFI
    surface, license, MSRV, platform support, and validation status.
  - Unverified vendor claims are marked as such.

### PB-102 — Decide the first provider approach in an ADR

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-101
- **Acceptance criteria:**
  - ADR states which library/providers are acceptable for prototyping, which
    are rejected and why, and under what conditions the decision is revisited.
  - No cryptographic primitive is implemented in ACE.
  - ADR is linked from the README and backlog.

### PB-103 — Update dependency and license policy for selected providers

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-102
- **Acceptance criteria:**
  - New dependencies are pinned in `Cargo.toml`/`Cargo.lock`, covered by an ADR,
    and pass `cargo-deny`.
  - `deny.toml` license allowlist and bans are updated only after review.
  - CI still proves `ace-core` has no normal dependencies.

### PB-104 — Specify operation-level adapter requirements

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-102
- **Acceptance criteria:**
  - A design document or ADR defines requirements for KEM, signature, key
    agreement, AEAD, hash/KDF operations that are in scope.
  - Secret types are opaque and non-cloneable where appropriate; ownership and
    zeroization expectations are stated.
  - Errors, algorithm binding, input validation, and "no silent fallback"
    behavior are specified.
  - No operation is implemented in this item; API is reviewed before coding.

### PB-105 — Update the threat model for selected providers

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-102
- **Acceptance criteria:**
  - Threat model T-03, T-04, T-05, T-08, T-13 are updated with provider-specific
    risks and residual gaps.
  - Supply-chain assumptions (build scripts, FFI, native libraries) are
    documented.

---

## Phase 2 — Protocol scope, design, and review

**Phase gate:** independently reviewed specification, ADR, test plan, and
updated threat model. No protocol implementation before this gate.

### PB-201 — Choose the first protocol scope in an ADR

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - ADR selects one narrow scope from [protocol-design.md](protocol-design.md)
    or justifies another.
  - Non-goals and relationship to existing standards (for example TLS, IKEv2,
    CMS) are explicit.
  - Required properties from the pre-design document are mapped to spec sections.

### PB-202 — Write the protocol specification

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-201
- **Acceptance criteria:**
  - Specification covers message encodings, state machine, versioning, domain
    separation, transcript binding, key derivation, error handling, and limits.
  - No silent fallback, implicit trust in peer algorithm choices, or undefined
    failure behavior is allowed.
  - Specification clearly labels security goals, adversary models, and
    non-goals.

### PB-203 — Analyze hybrid combiners and downgrade resistance

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-201
- **Acceptance criteria:**
  - If hybrids are in scope, candidate constructions are compared against
    current literature with cited analysis and failure conditions.
  - Downgrade scenarios are enumerated and the chosen mechanism resists each,
    or limitations are documented.
  - Analysis is reviewed by someone not authoring the design.

### PB-204 — Produce the protocol test and validation plan

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-202
- **Acceptance criteria:**
  - Plan lists authoritative known-answer vector sources, negative test cases,
    downgrade/replay/malformed-input cases, fuzzing targets, and
    interoperability partners.
  - Acceptance thresholds and vector provenance/licensing are defined.

### PB-205 — Complete independent design review

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-202, PB-203
- **Acceptance criteria:**
  - At least one qualified reviewer outside the authoring group reviews the
    design and test plan.
  - All critical/high findings are resolved; remaining findings are documented
    with rationale.
  - Review scope and outcome are recorded without overstating assurance.

### PB-206 — Refresh threat model, invariants, and roadmap

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-205
- **Acceptance criteria:**
  - Threat model, security invariants, backlog, and roadmap reflect the
    accepted protocol scope.
  - New invariants have planned enforcement mechanisms.

---

## Phase 3 — Vetted provider adapters and conformance

**Phase gate:** reviewed adapters, passing known-answer/negative/interoperability
tests, and protocol implementation matching the approved specification.

### PB-301 — Adopt evaluated provider dependencies

- **Status:** Planned · **Priority:** P0 · **Depends on:** Phase 1, Phase 2
- **Acceptance criteria:**
  - Only provider libraries accepted in the provider ADR are added.
  - Versions are pinned; `Cargo.lock`, licenses, advisories, and sources pass
    `cargo-deny`.
  - `ace-core` remains dependency-free.

### PB-302 — Implement operation adapters behind `ace-pqc`

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-104, PB-301
- **Acceptance criteria:**
  - Adapters implement the approved operation requirements using only provider
    libraries for primitives.
  - Secret material is wrapped appropriately, not logged, and zeroized per the
    reviewed contract.
  - Error mapping is explicit; no adapter silently substitutes an algorithm or
    downgrades parameters.
  - Unit and integration tests cover success, malformed input, and error paths.

### PB-303 — Add standard known-answer tests

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-302
- **Acceptance criteria:**
  - Known-answer tests use vectors from authoritative standards or
    implementations with recorded provenance and compatible licenses.
  - Parameter sets in scope each have passing vectors.
  - Tests fail loudly if adapters use wrong parameters or encodings.

### PB-304 — Add negative tests and parser fuzzing

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-302
- **Acceptance criteria:**
  - Negative tests cover wrong lengths, modified ciphertexts/signatures,
    malformed public keys, invalid versions, and boundary sizes.
  - Fuzz targets exist for every untrusted byte parser; short local runs pass
    and are documented.
  - No panic or unbounded allocation is observed on fuzzed inputs in library
    code paths.

### PB-305 — Implement the approved protocol

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-205, PB-302
- **Acceptance criteria:**
  - Implementation follows the approved specification; deviations require ADR
    or spec update and review.
  - Session transcript/domain separation and no-fallback behavior are covered by
    tests, including downgrade attempts.
  - No secret material enters `ace-state` records or logs.

### PB-306 — Build an interoperability harness

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-305
- **Acceptance criteria:**
  - Harness exercises the protocol against at least one independent
    implementation for the scoped use cases.
  - Results and any unsupported cases are documented; claims are limited to
    what was tested.

---

## Phase 4 — Lifecycle, persistence, and key custody

**Phase gate:** durable metadata store passing contract tests, reviewed custody
boundary, and documented rotation/retirement behavior.

### PB-401 — Implement a durable metadata `StateStore` backend

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Backend persists only `KeyRecord` metadata and passes the shared contract
    suite.
  - Concurrency, atomicity, durability, backup, and failure behavior are
    documented and tested.
  - No secret material is accepted or stored.

### PB-402 — Extract shared `StateStore` conformance tests

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-401
- **Acceptance criteria:**
  - A reusable suite verifies insert/get/update/delete/list, duplicate handling,
    lifecycle transitions, immutable fields, and error mapping.
  - Both `MemoryStateStore` and the durable backend run the same suite.

### PB-403 — Define the key-custody boundary

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - ADR and interface define opaque secret handles, ownership, zeroization,
    error handling, and caller-supplied OS keystore/HSM integration points.
  - The interface prohibits secret material from entering `ace-state` types.
  - Threat model and invariants are updated with secret-handling rules.

### PB-404 — Specify metadata sensitivity and access control

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-401
- **Acceptance criteria:**
  - Metadata confidentiality/integrity requirements are documented (identifiers,
    algorithm choices, timestamps can be sensitive).
  - Backend expectations for authorization, audit, and integrity are defined.
  - Any metadata encryption uses vetted libraries, never custom crypto.

### PB-405 — Define rotation, retirement, and compromise workflows

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-403
- **Acceptance criteria:**
  - Workflows specify status transitions, protocol behavior, and operator
    actions for rotation, expiry, retirement, and compromise.
  - Tests cover transitions and protocol refusal for non-usable statuses.
  - Documentation clarifies that "Destroyed" status does not prove erasure.

---

## Phase 5 — Adaptive policy, SDK hardening, and simulation

**Phase gate:** reviewed policy validation, API stability policy, and expanded
deterministic simulations.

### PB-501 — Add versioned policy inputs and validation

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Any new context or policy inputs are additive, versioned, and covered by
    unit tests.
  - Policy validation reports misconfiguration without silently changing
    posture.
  - No remote policy fetching or telemetry is introduced.

### PB-502 — Define SDK versioning and deprecation policy

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Document covers semver expectations, deprecation windows, feature flags,
    and MSRV policy.
  - Public API review checks ergonomics, error types, and `#[non_exhaustive]`
    usage.
  - No commercial/paid feature boundary exists in the SDK.

### PB-503 — Expand deterministic simulation scenarios and reports

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-501
- **Acceptance criteria:**
  - Scenarios cover policy matrix combinations, failure cases, and future
    peer-capability inputs.
  - Reports remain deterministic and offline; any serialization format is
    versioned and validated.
  - Docs continue to state that simulation is not a security evaluation.

### PB-504 — Audit core independence

- **Status:** Planned · **Priority:** P1
- **Acceptance criteria:**
  - Dependency tree, feature graph, and source imports confirm no paid API,
    hosted control plane, telemetry, or default network path.
  - Any optional integration lives in a separate opt-in crate/feature and is
    disabled by default.
  - Findings recorded in an ADR or audit note.

### PB-505 — Publish policy authoring guidance and examples

- **Status:** Planned · **Priority:** P1
- **Acceptance criteria:**
  - Guide explains what each posture does and does not guarantee, with example
    policies clearly labeled as examples.
  - Known misuse cases (for example `ClassicalOnly` for archive data) are
    highlighted.
  - No example profile is labeled recommended for all users.

---

## Phase 6 — Adversarial testing, audit, and pilot evaluation

**Phase gate:** completed adversarial/audit work, resolved or accepted findings,
and explicitly scoped pilots that do not claim production readiness.

### PB-601 — Build the adversarial test suite

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Property tests, fuzzing runs, downgrade/replay/malformed-input tests, and
    error-path tests cover the implemented protocol and adapters.
  - Failure cases never yield usable keying material or silent fallback.
  - Mutation-testing or coverage gaps are reviewed where practical.

### PB-602 — Conduct side-channel review

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Secret-dependent paths, error behavior, and library assumptions are
    reviewed by qualified reviewers.
  - Residual risks and untested platforms are documented.
  - Findings are fixed or explicitly accepted.

### PB-603 — Commission an independent security audit

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Audit scope, version/commit, and assumptions are recorded.
  - Findings are remediated or documented with risk acceptance.
  - Public summary accurately states what was and was not reviewed; no
    certification claim is made.

### PB-604 — Run constrained pilot evaluations

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-603
- **Acceptance criteria:**
  - Pilots have documented scope, data limits, monitoring, rollback, and
    explicit risk acceptance.
  - Feedback informs backlog; pilot results are not generalized beyond tested
    environments.

### PB-605 — Harden release and supply chain

- **Status:** Planned · **Priority:** P1
- **Acceptance criteria:**
  - Actions are SHA-pinned; release artifacts are built reproducibly where
    practical and signed; SBOM is produced if releases are published.
  - Publishing remains disabled until the project explicitly decides otherwise.

### PB-606 — Define release readiness criteria

- **Status:** Planned · **Priority:** P1
- **Acceptance criteria:**
  - Checklist covers audit closure, API stability, docs, CI, dependency policy,
    incident response, and claim review.
  - No release is labeled production-ready unless the checklist is met and
    independently reviewed.
