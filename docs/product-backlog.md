# Product Backlog

- **Status:** backlog for the pre-alpha engineering foundation, Sprint slices,
  and broader adaptive-orchestration scope
- **Last updated:** 2027-01-01
- **Related:** [roadmap.md](roadmap.md),
  [architecture.md](architecture.md),
  [security-invariants.md](security-invariants.md),
  [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0009](adr/0009-proposed-component-additions.md),
  [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md),
  [ADR-0011](adr/0011-deterministic-orchestration-pipeline.md),
  [ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
  [ADR-0015](adr/0015-classical-provider-integration.md),
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)

## How to read this backlog

Phases are **gates**: later work does not start until the gate for its
prerequisites is met. No dates or delivery commitments are implied.

PQC's scope is adaptive cryptographic orchestration across classical and
post-quantum cryptography. Post-quantum cryptography is a major capability
within that scope, not the whole backlog. The capability map below shows where
each capability is worked.

| Capability | Phase 0 | Phase 1 | Phase 2 | Phase 3 | Phase 4 | Phase 5 | Phase 6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Adaptive orchestration | PB-005, PB-006, PB-007, PB-017, PB-018 | PB-104 | PB-207, PB-211 | PB-307, PB-309 | PB-408 | PB-501 | PB-601, PB-608 |
| State and key evolution | PB-004 | — | PB-210, PB-211 | — | PB-401, PB-402, PB-405, PB-407, PB-409 | PB-508 | PB-601, PB-608 |
| Temporal coordination | PB-004, PB-010, PB-015 | — | PB-209, PB-211 | — | PB-406 | PB-501, PB-503, PB-506 | PB-601, PB-608 |
| Classical + PQC integration | PB-002, PB-003, PB-017, PB-018, PB-019 | PB-101, PB-102, PB-103, PB-104, PB-105, PB-106 | PB-203 | PB-301, PB-302, PB-303, PB-304, PB-308 | — | PB-505, PB-508 | PB-601, PB-602 |
| Agility and security policy | PB-002, PB-005 | PB-106, PB-107 | PB-206, PB-211 | PB-309 | — | PB-501, PB-505, PB-508 | PB-609 |
| Session lifecycle and recovery | — | — | PB-208, PB-211 | PB-305 | PB-403, PB-405, PB-408 | PB-506, PB-507, PB-509 | PB-601, PB-608 |
| Simulation, benchmarking, adversarial evaluation | PB-007, PB-008 | PB-107 | PB-204 | PB-303, PB-304 | PB-402 | PB-503 | PB-601 to PB-609 |

**Status values**

- **Done (baseline):** implemented, tested, and documented in the initial
  foundation or scope-reassessment commit.
- **Done (Sprint 1):** implemented, tested, and documented in the explicitly
  scoped cross-phase Sprint 1 slices: temporal adaptive orchestration (PB-015)
  and the cryptographic orchestration pipeline (PB-016).
- **Done (Sprint 2):** implemented, tested, and documented in the explicitly
  scoped cross-phase Sprint 2 slice: vetted ML-KEM-768 provider adapter and
  declared operation capabilities (PB-017).
- **Done (Sprint 3):** implemented, tested, and documented in the explicitly
  scoped cross-phase Sprint 3 slice: vetted ML-DSA-65 signature provider
  adapter and signature operation capabilities (PB-018).
- **Done (Sprint 4):** implemented, tested, and documented in the explicitly
  scoped cross-phase Sprint 4 slice: vetted X25519 and Ed25519 classical
  provider adapters, key-agreement operation vocabulary, and design-only
  X25519 + ML-KEM hybrid research (PB-019, ADR-0015, ADR-0016).
- **In progress:** partially implemented with remaining criteria recorded.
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
5. Security claims match evidence. No "secure", "quantum-resistant",
   "post-quantum secure", "audited", "production-ready", or certification
   language is added without a completed review.
6. Time is treated as public scheduling input, never as secret entropy.
7. No secret material enters metadata records, plans, session records,
   simulations, benchmarks, or evaluation reports.
8. Review by someone other than the author once the project has multiple
   maintainers.

---

## Phase 0 — Engineering foundation and scope baseline

**Phase gate:** clean build, tests, formatting, linting, and documentation
locally; complete foundation docs; broader scope and proposed components
accepted in ADRs; hosted CI confirmed once a remote exists.

### PB-001 — Establish the Cargo workspace and crate boundaries

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - Workspace contains `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-engine`,
    `pqc-sdk`, `pqc-sim`, and `pqc-testkit`.
  - `cargo metadata` lists all seven packages; `cargo build --workspace
    --all-targets` succeeds.
  - Dependency direction matches [ADR-0001](adr/0001-workspace-and-crate-boundaries.md);
    `pqc-core` has no dependencies.
  - Workspace lints forbid `unsafe` and warn on missing docs.
  - [ADR-0009](adr/0009-proposed-component-additions.md) records proposed
    future crates without adding them to the workspace.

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
  - `pqc-core` has no third-party dependencies and performs no I/O.

### PB-003 — Add the provider metadata boundary

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `pqc-pqc` defines the object-safe `Provider` catalog trait with
    `provider_id`, `descriptors`, and a default descriptor lookup.
  - Documentation states that `pqc-pqc` is the current provider boundary for
    all algorithm classes (classical, post-quantum, hybrid, symmetric), that
    the name is historical, and that a provider-neutral rename/split is
    proposed.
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
  - Docs state that timestamps are caller-supplied, that no crate reads a
    clock, that there is no temporal evaluation yet, and that record deletion
    is not key destruction or erasure.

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
  - Documentation describes this as one selection step within the broader
    orchestration vision, not the whole engine.

### PB-006 — Expose the SDK facade and runnable example

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `pqc-sdk` re-exports workspace types, keeps module aliases, and provides a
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
  - Documentation describes this as the seed of a broader deterministic
    simulation capability, not a benchmark or security evaluation.

### PB-008 — Add test fixtures

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - `TestProvider` and `descriptor` fixture helper exist and are tested.
  - Documentation marks the crate as non-production and non-cryptographic.

### PB-009 — Write foundation documentation and ADRs

- **Status:** Done (baseline, updated by PB-014) · **Priority:** P0
- **Acceptance criteria:**
  - README, LICENSE, CONTRIBUTING, SECURITY, .gitignore, architecture, threat
    model, protocol pre-design constraints, security invariants, references,
    roadmap, product backlog, and ADRs 0001–0009 exist.
  - Documents state pre-alpha status and do not claim encryption, quantum
    resistance, audit, certification, or production readiness.
  - Internal relative links resolve.

### PB-010 — Configure formatting, linting, tests, docs, and supply-chain CI

- **Status:** Done (local) · **Priority:** P0
- **Acceptance criteria:**
  - `rustfmt.toml`, `rust-toolchain.toml`, workspace lints, and `deny.toml`
    exist.
  - CI workflow defines formatting, Clippy, cross-OS tests, doc tests, MSRV
    (initially 1.85.0; currently 1.87.0 under
    [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md)),
    rustdoc, `cargo-deny`, and `pqc-core` dependency checks.
  - Dependabot is configured for Cargo and GitHub Actions.
  - **Local note:** CI workflow was not executed on GitHub because no remote
    exists. `cargo-deny check` (0.22.3) and the current MSRV check (Rust
    1.87.0) were run locally and passed; the hosted CI run is tracked in
    PB-012.

### PB-012 — Confirm hosted CI, cargo-deny, and MSRV check

- **Status:** Blocked (hosted run requires a remote repository) · **Priority:** P0
- **Acceptance criteria:**
  - First push/PR run of the CI workflow passes all jobs. *(Blocked: no remote
    exists and nothing has been pushed.)*
  - `cargo-deny check` passes with the committed `deny.toml`. *(Confirmed
    locally with cargo-deny 0.22.3 after updating transitive `ctutils` to
    0.4.9 for `RUSTSEC-2026-0385`.)*
  - `cargo +1.87.0 check --workspace --all-targets --all-features --locked`
    passes. *(Confirmed locally with Rust 1.87.0; MSRV raised from 1.85 by
    ADR-0013.)*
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

### PB-014 — Reassess scope and record the broader capability architecture

- **Status:** Done (baseline) · **Priority:** P0
- **Acceptance criteria:**
  - [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md)
    reframes PQC as adaptive cryptographic orchestration across classical and
    post-quantum cryptography; post-quantum cryptography is a major capability,
    not the whole purpose.
  - [ADR-0008](adr/0008-temporal-coordination-as-public-input.md) records that
    time is public scheduling input and never a source of secret entropy.
  - [ADR-0009](adr/0009-proposed-component-additions.md) identifies missing
    components (`pqc-time`, `pqc-lifecycle`, `pqc-session`, `pqc-protocol`,
    `pqc-custody`, `pqc-bench`, provider-neutral decision, durable backend
    candidate) and justifies each without adding crates.
  - README, architecture, threat model, roadmap, backlog, protocol pre-design
    constraints, invariants, references, crate docs, CONTRIBUTING, and SECURITY
    are consistent with the broader scope.
  - No protocol, primitive, key operation, or new crate is introduced.
  - Existing tests and checks pass.

---

## Cross-phase sprint slice — Sprint 1: Temporal adaptive orchestration

This explicitly scoped slice was requested ahead of the nominal Phase 4 gate to
produce the first executable end-to-end demonstration of temporal adaptation.
It adds only the deterministic temporal coordination crate and its integration
with the engine and simulator; it adds no cryptography, protocol execution,
custody, session engine, or other proposed crate.

### PB-015 — Implement temporal adaptive orchestration sprint slice

- **Status:** Done (Sprint 1) · **Priority:** P0 · **Depends on:** ADR-0008, ADR-0010
- **Acceptance criteria:**
  - `pqc-time` is a deterministic, clock-free crate depending only on
    `pqc-core`, with explicit timestamps, durations, validity windows,
    grace periods, named epochs, validated schedules, and fail-closed
    missing-time, drift, rollback, and out-of-schedule handling
    ([ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md)).
  - `pqc-engine` provides `TemporalPolicy` and `Engine::select_algorithm_at`
    while preserving the existing `Policy` and `select_algorithm` contract and
    deterministic ranking.
  - `pqc-sim` simulates changing security contexts, policy identifiers,
    algorithm availability, and epoch transitions over explicit time inputs,
    producing structured deterministic traces with selections, errors, epochs,
    and transitions.
  - A runnable `temporal_orchestration` example progresses through multiple
    epochs with different eligible selections and includes a static baseline
    without temporal coordination.
  - Tests cover deterministic replay, epoch boundaries, clock rollback, drift,
    missing timestamps, unavailable algorithms, invalid schedules/transitions,
    policy changes, and fail-closed behavior.
  - Provider neutrality, existing crate boundaries, existing tests, and zero
    third-party dependencies are preserved; no custom cryptography, actual
    encryption, key exchange, or secret material is introduced.

---

## Cross-phase sprint slice — Sprint 1: Cryptographic orchestration pipeline

This explicitly scoped slice was requested ahead of the nominal Phase 2/3
gates to turn deterministic algorithm selection into a working orchestration
pipeline. It adds request vocabulary, explicit provider capability discovery,
eligibility evaluation, deterministic plan production, explicit rejection
reasons, simulation scenarios, and examples. It adds no cryptography, key
operations, protocol execution, custody, session engine, or proposed crate
([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)).

### PB-016 — Implement cryptographic orchestration pipeline sprint slice

- **Status:** Done (Sprint 1) · **Priority:** P0 · **Depends on:** ADR-0005, ADR-0011
- **Acceptance criteria:**
  - `pqc-core` defines `CryptographicRequest` with algorithm family,
    `SecurityRequirements` (posture plus optional minimum declared category),
    data sensitivity and retention via `SecurityContext`, and
    `SupportedCapabilities`; `PolicyPosture::HybridPreferred` is additive and
    selects only provider-declared hybrid metadata.
  - `pqc-pqc` exposes explicit `ProviderAvailability` and `ProviderDescriptor`
    capability snapshots, with existing provider fixtures defaulting to
    available.
  - `pqc-engine` provides `Orchestrator::discover_capabilities` and
    `Orchestrator::plan`, producing a deterministic `ExecutionPlan` containing
    request, selected configuration, provider identifier, `PolicyDecision`, and
    an explicitly non-security metadata explanation.
  - Unavailable providers, duplicate provider identifiers, unsupported
    families, deprecated/candidate/non-selectable algorithms,
    posture-incompatible classes, caller-unsupported capabilities, and
    insufficient declared categories cannot pass silently and are reported as
    deterministic `RejectionReason`s with no eligible configurations.
  - Ranking is deterministic and independent of catalog/provider registration
    order; security requirements changing between requests produce
    correspondingly different plans or rejections.
  - `pqc-sim` adds orchestration scenarios and reproducible structured traces;
    runnable `orchestration_pipeline` and `orchestration_simulation` examples
    cover classical, post-quantum-preferred, hybrid-preferred, unavailable
    provider, deprecated algorithm rejection, no eligible configuration, and
    changing security requirements.
  - Tests cover all of the above; provider neutrality, existing selection and
    temporal contracts, crate boundaries, and zero third-party dependencies are
    preserved. No custom cryptography, invented hybrid constructions, real
    encryption, key exchange, or secret material is introduced.

---

## Cross-phase sprint slice — Sprint 2: Vetted ML-KEM-768 provider integration

This explicitly scoped slice was requested ahead of the nominal Phase 1/3
provider gates to integrate one real, vetted FIPS 203 ML-KEM implementation and
to make provider capability declarations honest. It adds only a pinned
provider dependency behind the existing provider boundary, generic operation
capability declarations, a direct ML-KEM-768 adapter, planning/simulation
support for declared executable operations and unavailable-provider rejection,
and tests/vectors/docs. It adds no protocol, peer authentication, key custody,
key storage/serialization, hybrid combiner, KDF, session engine, or other
proposed crate ([ADR-0012](adr/0012-ml-kem-provider-integration.md)).

### PB-017 — Implement vetted ML-KEM-768 provider adapter and operation capabilities

- **Status:** Done (Sprint 2) · **Priority:** P0 · **Depends on:** ADR-0003,
  ADR-0012
- **Acceptance criteria:**
  - Provider library candidates are evaluated for maintenance, advisories,
    FIPS 203 status, license, MSRV, randomness handling, platform support, and
    FFI/`unsafe` exposure; the selected `ml-kem = 0.3.3` and direct
    `zeroize = 1.9.2` are pinned in manifests/`Cargo.lock` and confined to
    `pqc-pqc`; `pqc-core` remains dependency-free and `pqc-engine` contains no
    ML-KEM-specific code. Local `cargo-deny` review found
    `RUSTSEC-2026-0385` in transitive `ctutils` 0.4.2; `Cargo.lock` pins
    fixed `ctutils` 0.4.9 and
    [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md) records
    the resulting MSRV rise to Rust 1.87.
  - `pqc-pqc` exposes generic `ProviderOperation`, `ProviderOperations`, and
    `AlgorithmOperationCapabilities` plus descriptor/provider operations
    (`operation_capabilities`, `operations_for`, builders). Metadata-only
    providers default to no operations.
  - `pqc-pqc::ml_kem` implements `MlKem768Provider` with keypair generation,
    validated public-key import/export, encapsulation, ciphertext validation,
    decapsulation, typed errors, explicit availability with fail-closed
    `ProviderUnavailable`, and opaque non-`Clone` redacted zeroizing secret
    types with no production secret-key serialization API.
  - Public-key lengths/encodings and ciphertext lengths are validated;
    valid-length modified ciphertexts follow FIPS 203 implicit rejection;
    fallible provider/OS randomness failures return `RandomnessUnavailable`.
  - Non-default `test-vectors` helpers provide deterministic seed/fixed-`m`
    inputs for known-answer tests with documented non-production warnings.
  - Official NIST ACVP ML-KEM-768 keygen, encapsulation, decapsulation
    (including implicit rejection), encapsulation-key-check, and
    decapsulation-key-check fixtures are committed with provenance and pass;
    negative tests cover malformed lengths/encodings, unavailable provider,
    randomness-facing types, and no secret material in `Debug`/error output.
  - `Engine` and `Orchestrator` reject unavailable providers, expose declared
    `executable_operations` on `Selection` and `ExecutionPlan` only from the
    selected available provider, canonicalize operation capabilities, and keep
    metadata-only plans free of invented operations. Simulator traces and SDK
    examples show the distinctions.
  - ADRs, threat model, security invariants, architecture, README, SECURITY,
    CONTRIBUTING, roadmap, references, and crate docs are updated without
    production-readiness, audit, or quantum-resistance claims.
  - Formatting, Clippy, workspace tests (with and without `test-vectors`), doc
    tests, rustdoc, examples, MSRV 1.87 (raised from 1.85 by ADR-0013),
    dependency isolation, and supply-chain checks (`cargo-deny check`) pass
    locally; no push/deploy/publish is performed.

---

## Cross-phase sprint slice — Sprint 3: Vetted ML-DSA-65 provider integration

This explicitly scoped slice was requested ahead of the nominal Phase 1/3
provider gates to integrate one real, vetted FIPS 204 ML-DSA implementation and
extend provider capability discovery for signature operations. It adds only a
pinned provider dependency behind the existing provider boundary, signature
operation vocabulary, a direct ML-DSA-65 adapter, SDK/example/docs updates,
and tests/vectors. It adds no protocol, peer authentication, trust/identity
binding, key custody, key storage/serialization, pre-hash/external-mu
interface, hybrid combiner, KDF, session engine, or other proposed crate
([ADR-0014](adr/0014-ml-dsa-provider-integration.md)).

### PB-018 — Implement vetted ML-DSA-65 provider adapter and signature capabilities

- **Status:** Done (Sprint 3) · **Priority:** P0 · **Depends on:** ADR-0003,
  ADR-0014
- **Acceptance criteria:**
  - FIPS 204 provider candidates are evaluated for maintenance, security
    advisories, license, MSRV, randomness handling, maturity, and FFI/`unsafe`
    exposure in [ADR-0014](adr/0014-ml-dsa-provider-integration.md); pinned
    `ml-dsa = 0.1.3` with features `alloc`, `getrandom`, and `zeroize` is
    confined to `pqc-pqc`; no MSRV change is required; `pqc-core` remains
    dependency-free and `pqc-engine` contains no ML-DSA-specific code.
  - `ProviderOperation` appends `VerifyingKeyImport`, `VerifyingKeyExport`,
    `Signing`, and `Verification` while preserving KEM operation names,
    ordering, and labels; `ProviderOperations` holds the nine bits; ML-KEM
    declares only its five KEM operations; metadata-only providers still
    declare none.
  - `pqc-pqc::ml_dsa` implements `MlDsa65Provider` with signing-key generation,
    validated verifying-key import/export, pure external hedged signing with a
    bounded context, validated signature import, verification, typed errors,
    explicit availability with fail-closed `ProviderUnavailable`, and opaque
    non-`Clone` redacted zeroizing signing-key/keypair types with no production
    secret-key serialization API.
  - Verifying-key length (1952), signature length/encoding (3309), and context
    length (255) are validated; verification returns typed rejection;
    randomness failures map to `RandomnessUnavailable`, distinct from
    `SigningFailed`.
  - Non-default `test-vectors` helpers provide deterministic seed/signing and
    fixed-randomness inputs for known-answer tests with non-production
    warnings; the ACVP expanded-key decoder is private test-only support.
  - Official NIST ACVP ML-DSA-65 keygen, deterministic/randomized siggen, and
    sigver fixtures are committed with recorded provenance and pass; tests cover
    valid verification, modified message/context/key/signature rejection,
    malformed public keys/signatures, unavailable-provider and randomness
    failures, and secret redaction/lifecycle expectations.
  - ADRs, threat model, security invariants, architecture, README, SECURITY,
    CONTRIBUTING, roadmap, references, protocol design notes, and crate docs are
    updated without production-readiness, audit, or quantum-resistance claims;
    a runnable `ml_dsa_provider` SDK example is added.
  - Formatting, Clippy, workspace tests (with and without features), doc tests,
    rustdoc, examples, MSRV 1.87, dependency isolation, and `cargo-deny check`
    pass locally; no push/deploy/publish is performed.

---

## Cross-phase sprint slice — Sprint 4: Vetted classical provider integration

This explicitly scoped slice was requested ahead of the nominal Phase 1/3
provider gates to integrate vetted classical X25519 key-agreement and Ed25519
signature adapters alongside the post-quantum providers, extend provider
capability discovery for key-agreement operations, and record hybrid
composition research without implementing it. It adds only pinned provider
dependencies behind the existing provider boundary, key-agreement operation
vocabulary, direct X25519/Ed25519 adapters, SDK/example/docs updates,
RFC 7748/RFC 8032 vectors and tests, and design-only X25519 + ML-KEM hybrid
research. It adds no protocol, peer authentication, trust/identity binding, key
custody, key storage/serialization, symmetric/KDF adapter, hybrid combiner,
session engine, or other proposed crate
([ADR-0015](adr/0015-classical-provider-integration.md),
[ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)).

### PB-019 — Implement vetted X25519 and Ed25519 provider adapters and key-agreement capabilities

- **Status:** Done (Sprint 4) · **Priority:** P0 · **Depends on:** ADR-0003,
  ADR-0015, ADR-0016
- **Acceptance criteria:**
  - Classical provider candidates are evaluated for maintenance, advisories,
    license, MSRV, randomness handling, FFI/`unsafe` exposure, and standards
    coverage in [ADR-0015](adr/0015-classical-provider-integration.md); pinned
    `x25519-dalek = 3.0.0` with `static_secrets` and `ed25519-dalek = 3.0.0`
    with default features, plus direct fallible `getrandom = 0.4.4`, are
    confined to `pqc-pqc`; no MSRV change is required; `pqc-core` remains
    dependency-free and `pqc-engine` contains no X25519/Ed25519-specific code.
  - `ProviderOperation` appends `KeyAgreementPublicKeyImport`,
    `KeyAgreementPublicKeyExport`, and `SharedSecretDerivation` while preserving
    existing operation names, ordering, and labels; `ProviderOperations` holds
    the twelve bits; existing adapters keep their declared subsets and
    metadata-only providers still declare none.
  - `pqc-pqc::x25519` implements `X25519Provider` with key generation,
    validated public-key import/export, shared-secret derivation, typed
    errors, explicit availability with fail-closed `ProviderUnavailable`,
    non-contributory/low-order rejection, and opaque non-`Clone` redacted
    zeroizing secret-key/shared-secret/keypair types with explicit exposure and
    no production secret-key serialization API.
  - `pqc-pqc::ed25519` implements `Ed25519Provider` with key generation,
    validated verifying-key import/export, pure deterministic signing,
    validated signature import, strict verification, typed errors, explicit
    availability with fail-closed `ProviderUnavailable`, and opaque non-`Clone`
    redacted zeroizing signing-key/keypair types with no production secret-key
    serialization API.
  - Key generation uses fallible OS randomness and maps failures to
    `RandomnessUnavailable`; non-default `test-vectors` helpers provide
    deterministic seed/secret-byte inputs with non-production warnings; default
    tests exercise random APIs.
  - Official RFC 7748 X25519 and RFC 8032 Ed25519 fixtures are committed with
    recorded provenance and pass; negative tests cover malformed lengths,
    low-order/non-contributory X25519 inputs, weak/small-order signature
    verification rejection, unavailable-provider and randomness failures, and
    secret redaction.
  - `Engine`/`Orchestrator` planning and discovery handle the real classical
    adapters alongside ML-KEM-768 and ML-DSA-65 without algorithm-specific
    logic; SDK re-exports, facade tests, and a runnable
    `classical_providers` example cover direct use and declared capabilities.
  - [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md) records X-Wing
    research, exact inputs/outputs, limitations, and review gates as
    design-only work with no combiner/KDF implementation.
  - ADRs, threat model, security invariants, architecture, README, SECURITY,
    CONTRIBUTING, roadmap, references, protocol design notes, and crate docs
    are updated without production-readiness, audit, or quantum-resistance
    claims.
  - Formatting, Clippy, workspace tests (with and without features), doc tests,
    rustdoc, examples, MSRV 1.87, dependency isolation, and `cargo-deny check`
    pass locally; no push/deploy/publish is performed.

---

## Phase 1 — Cryptographic substrate and provider-neutral integration

**Phase gate:** accepted provider and naming ADR(s), recorded evaluation
evidence across classical and post-quantum categories, updated supply-chain
policy, catalog metadata and conformance requirements, and no security or
quantum-resistance claims.

### PB-101 — Evaluate provider candidates across classical and post-quantum categories

- **Status:** In progress (ML-KEM, ML-DSA, and X25519/Ed25519 evaluations recorded in ADR-0012, ADR-0014, and ADR-0015) · **Priority:** P0
- **Progress:** [ADR-0012](adr/0012-ml-kem-provider-integration.md) evaluates
  RustCrypto `ml-kem` releases, `libcrux-ml-kem`, and `pqcrypto` bindings for
  the ML-KEM-768 Sprint 2 slice;
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md) evaluates
  RustCrypto `ml-dsa`, `libcrux-ml-dsa`, PQClean/legacy bindings, and the
  custom-implementation alternative for the ML-DSA-65 Sprint 3 slice; and
  [ADR-0015](adr/0015-classical-provider-integration.md) evaluates
  `x25519-dalek`, `ed25519-dalek`, direct `curve25519-dalek` assembly,
  FFI-backed alternatives, and custom implementation for the Sprint 4
  classical provider slice. [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)
  records X-Wing research for future hybrid evaluation only. Evaluation of
  classical symmetric, hash/KDF, other post-quantum categories/parameter sets,
  and the complete coverage matrix remains pending.
- **Acceptance criteria:**
  - Candidate ecosystems listed in [references.md](references.md) and any
    proposed additions are evaluated against all checklist criteria with dated
    sources.
  - Evaluation covers classical symmetric, classical asymmetric/key agreement,
    hash/KDF, post-quantum KEM and signatures, and any hybrid-related
    components in scope.
  - Each candidate record notes audit scope, maintenance activity, `unsafe`/FFI
    surface, license, MSRV, platform support, random-number handling, and
    validation status.
  - A coverage matrix shows which candidates could satisfy required families
    and parameter sets; gaps are explicit.
  - Unverified vendor claims are marked as such.

### PB-102 — Decide provider architecture and naming in an ADR

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-101
- **Acceptance criteria:**
  - ADR states which libraries/providers are acceptable for prototyping across
    classical and PQC categories, which are rejected and why, and under what
    conditions the decision is revisited.
  - ADR decides whether `pqc-pqc` remains the single provider boundary or is
    renamed to a provider-neutral name (`pqc-provider` candidate) and/or split
    into a neutral contract crate plus class-specific adapter crates.
  - Dependency direction, public boundary, and non-production adapter crates
    are specified.
  - No cryptographic primitive is implemented in PQC.
  - ADR is linked from README, architecture, and backlog.

### PB-103 — Update dependency and license policy for selected providers

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-102
- **Acceptance criteria:**
  - New dependencies are pinned in `Cargo.toml`/`Cargo.lock`, covered by an ADR,
    and pass `cargo-deny`.
  - `deny.toml` license allowlist and bans are updated only after review.
  - CI still proves `pqc-core` has no normal dependencies.

### PB-104 — Specify operation-level adapter requirements

- **Status:** In progress (adapter requirements recorded in ADR-0012, ADR-0014, and ADR-0015 for KEM, signature, and key-agreement operations; AEAD and hash/KDF requirements remain pending) · **Priority:** P0 · **Depends on:** PB-102
- **Progress:** ADR-0012 (ML-KEM), ADR-0014 (ML-DSA), and ADR-0015
  (X25519/Ed25519) record operation-level requirements for opaque secret types,
  zeroization, typed errors, input validation, no silent fallback, approved
  randomness, and deterministic test-only helpers. Requirements for classical
  AEAD and hash/KDF operations are still to be defined.
- **Acceptance criteria:**
  - A design document or ADR defines requirements for classical and
    post-quantum KEM, signature, key agreement, AEAD, and hash/KDF operations
    that are in scope.
  - Secret types are opaque and non-cloneable where appropriate; ownership and
    zeroization expectations are stated.
  - Errors, algorithm binding, input validation, and "no silent fallback"
    behavior are specified.
  - Randomness is permitted only from approved provider/OS facilities through
    reviewed adapters; time is explicitly forbidden as an entropy source.
  - No operation is implemented in this item; API is reviewed before coding.

### PB-105 — Update the threat model for selected providers

- **Status:** In progress (threat model updated for ML-KEM-768, ML-DSA-65, X25519, and Ed25519 in ADR-0012/ADR-0014/ADR-0015; symmetric/KDF and hybrid provider risks remain pending) · **Priority:** P1 · **Depends on:** PB-102
- **Progress:** T-03, T-04, T-05, T-06, T-08, T-11 to T-13, T-16, T-21 to
  T-24 and the adapter assumptions were updated as the pinned ML-KEM-768,
  ML-DSA-65, X25519, and Ed25519 slices landed, including advisory history,
  secret-handling limits, raw shared-secret boundaries, and design-only hybrid
  research. Additional providers need the same review.
- **Acceptance criteria:**
  - Threat model T-03, T-04, T-05, T-08, T-13, T-21, and T-22 are updated with
    provider-specific risks and residual gaps.
  - Supply-chain assumptions (build scripts, FFI, native libraries) are
    documented.
  - Assurance language is limited to recorded evidence; no quantum-resistance
    claim is made.

### PB-106 — Design agility catalog metadata for classical, PQC, and symmetric algorithms

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-101
- **Acceptance criteria:**
  - Proposed catalog metadata covers class (classical, post-quantum, hybrid),
    family, usage role (KEM, signature, key agreement, AEAD, hash/KDF),
    parameters where needed, declared category, lifecycle status, and
    deprecation/migration hints.
  - Metadata remains provider-declared and unverified; no field implies a
    security guarantee.
  - Additions are additive and versionable; existing `AlgorithmDescriptor` and
    selection contract remain valid or a reviewed migration is specified.
  - PQC and classical metadata are represented symmetrically.
  - No cryptographic operation is added.

### PB-107 — Define provider conformance and validation evidence requirements

- **Status:** In progress (per-adapter vector provenance and negative tests recorded for ML-KEM-768, ML-DSA-65, X25519, and Ed25519; cross-provider requirements and platform coverage remain pending) · **Priority:** P0 · **Depends on:** PB-102
- **Progress:** `crates/pqc-pqc/tests/vectors/PROVENANCE.md` records RFC 7748,
  RFC 8032, and NIST ACVP fixture sources, retrieval dates, transforms, and hashes,
  and the adapters include negative and failure-semantics tests. Formal
  cross-provider conformance requirements and a platform matrix remain to be
  written.
- **Acceptance criteria:**
  - Requirements define authoritative known-answer vector sources, negative and
    boundary tests, provenance/licensing records, failure-semantics tests, and
    platform coverage for each approved provider.
  - Evidence is recorded per adapter and version; use of a validated library is
    not presented as validation of PQC.
  - Benchmarks and functional conformance tests are distinguished from
    security evidence.
  - Requirements feed Phase 3 test and interoperability items.

---

## Phase 2 — Adaptive orchestration, protocol, session, and temporal design

**Phase gate:** independently reviewed specifications and ADRs for the first
protocol, orchestration model, session lifecycle and compromise recovery,
temporal coordination, and key evolution; updated threat model, invariants, and
test plan. No protocol, orchestration execution, or secret-handling
implementation before this gate.

### PB-201 — Choose the first protocol scope in an ADR

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - ADR selects one narrow scope from [protocol-design.md](protocol-design.md)
    or justifies another.
  - Non-goals and relationship to existing standards (for example TLS, IKEv2,
    CMS) are explicit.
  - Required properties from the pre-design document are mapped to spec sections.
  - The scope's relationship to orchestration plans, sessions, keys, and
    temporal inputs is stated.

### PB-202 — Write the protocol specification

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-201
- **Acceptance criteria:**
  - Specification covers message encodings, state machine, versioning, domain
    separation, transcript binding, key derivation, error handling, and limits.
  - No silent fallback, implicit trust in peer algorithm choices, or undefined
    failure behavior is allowed.
  - Specification clearly labels security goals, adversary models, and
    non-goals; no quantum-resistance or absolute security claim is made.

### PB-203 — Analyze hybrid constructions and downgrade resistance

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-201
- **Acceptance criteria:**
  - If hybrids are in scope, candidate constructions (classical, PQC, and
    hybrid) are compared against current literature with cited analysis and
    failure conditions.
  - Downgrade scenarios across classical, PQC, and hybrid classes are
    enumerated and the chosen mechanism resists each, or limitations are
    documented.
  - No custom combiner or KDF is invented.
  - Analysis is reviewed by someone not authoring the design.

### PB-204 — Produce the protocol, orchestration, session, and temporal test plan

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-202
- **Acceptance criteria:**
  - Plan lists authoritative known-answer vector sources, negative test cases,
    downgrade/replay/malformed-input cases, fuzzing targets, and
    interoperability partners.
  - Plan covers temporal boundaries (skew, rollback, expiry), session
    transition failures, compromise/recovery failures, and key-evolution edge
    cases.
  - Acceptance thresholds and vector provenance/licensing are defined.

### PB-205 — Complete independent design review

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-202, PB-203
- **Acceptance criteria:**
  - At least one qualified reviewer outside the authoring group reviews the
    protocol design, hybrid analysis, and orchestration/session interactions.
  - All critical/high findings are resolved; remaining findings are documented
    with rationale.
  - Review scope and outcome are recorded without overstating assurance.

### PB-206 — Refresh threat model, invariants, and roadmap after protocol design

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-205
- **Acceptance criteria:**
  - Threat model, security invariants, backlog, and roadmap reflect the
    accepted protocol scope and orchestration/session interactions.
  - New invariants have planned enforcement mechanisms.

### PB-207 — Specify the adaptive orchestration model

- **Status:** In progress (Sprint 1 single-request pipeline slice documented in ADR-0011) · **Priority:** P0 · **Depends on:** PB-201
- **Progress:** ADR-0011 records the caller-facing request, provider
  capability discovery, deterministic eligibility/ranking, metadata-only
  execution plan, and explicit rejection reasons for one request. Multi-step
  plan ordering, operation/key/session binding, failure policy, and composition
  with lifecycle/session state remain to be designed.
- **Acceptance criteria:**
  - A design document or ADR defines orchestration intent, policy and context
    evaluation, candidate plan generation, deterministic plan selection,
    plan explanation, and failure policy.
  - Plans are non-secret metadata; they bind steps to required capability
    classes/families, key references, session references, and temporal
    constraints, not to secret material.
  - Definition covers operation ordering, required versus optional steps,
    mismatch/failure behavior (fail closed, no silent substitution), and
    composition with provider descriptors and lifecycle status.
  - Planner purity is specified: no primitives, I/O, clocks, or RNG in
    planning; explicit time inputs only.
  - The design states whether orchestration planning remains in `pqc-engine` or
    splits into `pqc-orchestrator`.
  - No orchestration execution code is implemented in this item.

### PB-208 — Specify session lifecycle and compromise recovery

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-201
- **Acceptance criteria:**
  - Design defines non-secret session descriptors/identifiers and a state
    machine covering establishment, active use, rekey due/in progress, expiry,
    close, failure, suspected/confirmed compromise, containment, recovery, and
    re-establishment.
  - Transition triggers include explicit time inputs, policy/orchestration
    events, caller/operator actions, and failure signals; PQC does not claim to
    detect compromise by itself.
  - Design covers stale-session rejection, replay boundaries, partial failure,
    containment, revocation propagation, successor activation, recovery
    criteria, and rollback/monitoring limits.
  - Interaction with `pqc-protocol`, `pqc-lifecycle`, `pqc-state`, `pqc-time`,
    and `pqc-custody` is specified; no secrets enter session metadata.
  - A decision records whether the capability lives in proposed `pqc-session`
    or another reviewed component.

### PB-209 — Specify temporal coordination and the `pqc-time` boundary

- **Status:** Done (Sprint 1, ADR-0010) · **Priority:** P0 · **Depends on:** ADR-0008
- **Note:** The design is recorded in
  [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md), covering
  public time types, the explicit input boundary, fail-closed skew/rollback/
  missing-time behavior, and the separate-crate decision.
- **Acceptance criteria:**
  - Design defines public time types (timestamps, durations, validity windows,
    effective dates, cryptoperiods, schedules, deadlines, grace periods) and
    the explicit time-input/injected-source boundary.
  - Pure evaluation is deterministic, clock-free, I/O-free, and independent of
    locale/time zone unless explicitly adopted and specified.
  - Behavior under skew, rollback, missing time, and cross-node disagreement is
    specified as policy inputs/assumptions, including fail-closed versus grace
    decisions; no freshness or authenticity guarantee is claimed from time.
  - Design restates and tests that time is never used as key, seed, nonce, IV,
    salt, or entropy.
  - A decision records whether `pqc-time` is justified as a separate crate and
    its provisional dependencies.
  - No temporal engine is implemented in this item.

### PB-210 — Specify key evolution and data re-protection planning

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-201
- **Acceptance criteria:**
  - Design defines key versions/generations, purposes, lineage, predecessor/
    successor relations, validity windows, rotation, retirement, revocation,
    and compromise propagation in non-secret metadata.
  - Design distinguishes metadata status transitions from cryptographic
    destruction and makes no erasure claim.
  - Re-protection/migration planning (for example rotating old data under a new
    key or algorithm) is specified only in terms of reviewed protocols and
    vetted providers; no automatic re-encryption is implied.
  - Rules for old-data access, orphaned data, missing lineage, and conflicting
    state are specified.
  - A decision records whether the capability lives in proposed `pqc-lifecycle`
    or another reviewed component.
  - No evolution implementation is added in this item.

### PB-211 — Update threat model, invariants, and evaluation plan for broader designs

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-207, PB-208, PB-209, PB-210
- **Acceptance criteria:**
  - Threats T-02, T-06, T-07, T-09, T-12, T-14 to T-23 are revisited with the
    accepted designs; new threats are added where needed.
  - Invariants for time-as-input, no secrets in plans/sessions, plan binding,
    recovery semantics, and evaluation evidence are recorded with planned
    enforcement.
  - Test and evaluation plan covers temporal, lifecycle, session, recovery,
    orchestration, and classical/PQC integration failure modes.

---

## Phase 3 — Vetted providers, approved protocol, and orchestration kernel

**Phase gate:** reviewed adapters, passing known-answer/negative/interoperability
tests, protocol implementation matching the approved specification, and
deterministic orchestration planning with plan binding matching the approved
design.

### PB-301 — Adopt evaluated provider dependencies

- **Status:** Planned · **Priority:** P0 · **Depends on:** Phase 1, Phase 2
- **Acceptance criteria:**
  - Only provider libraries accepted in the provider ADR are added, covering
    the approved classical and post-quantum operations.
  - Versions are pinned; `Cargo.lock`, licenses, advisories, and sources pass
    `cargo-deny`.
  - `pqc-core` remains dependency-free.

### PB-302 — Implement operation adapters behind the provider boundary

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-104, PB-301
- **Acceptance criteria:**
  - Adapters implement the approved operation requirements using only provider
    libraries for primitives, across the approved classical and post-quantum
    operations.
  - If ADR-0009's naming decision changed the provider crate, adapters live in
    the accepted provider-neutral/class-specific crates.
  - Secret material is wrapped appropriately, not logged, and zeroized per the
    reviewed contract.
  - Error mapping is explicit; no adapter silently substitutes an algorithm or
    downgrades parameters; randomness comes only from approved provider/OS
    facilities.
  - Unit and integration tests cover success, malformed input, and error paths.

### PB-303 — Add standard known-answer tests

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-302
- **Acceptance criteria:**
  - Known-answer tests use vectors from authoritative standards or
    implementations with recorded provenance and compatible licenses.
  - Parameter sets in scope for classical and post-quantum algorithms each have
    passing vectors.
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
  - Protocol code lives in the reviewed component (proposed `pqc-protocol` or
    an accepted alternative), not inside policy, state, or provider adapters.
  - Session transcript/domain separation and no-fallback behavior are covered by
    tests, including downgrade attempts.
  - No secret material enters `pqc-state` records, plans, sessions, or logs.

### PB-306 — Build an interoperability harness

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-305
- **Acceptance criteria:**
  - Harness exercises the protocol against at least one independent
    implementation for the scoped use cases.
  - Results and any unsupported cases are documented; claims are limited to
    what was tested.

### PB-307 — Implement deterministic orchestration planning

- **Status:** In progress (Sprint 1 single-request pipeline implemented) · **Priority:** P0 · **Depends on:** PB-207
- **Progress:** `Orchestrator::plan` produces deterministic, explainable,
  metadata-only `ExecutionPlan`s or typed rejections from requests and explicit
  provider descriptors, with orchestration simulation traces. Multi-step plans,
  state/lifecycle/temporal/session inputs, and plan binding remain pending.
- **Acceptance criteria:**
  - Given policy, context, provider catalog, metadata state, explicit temporal
    inputs, and session intent, the engine produces an explainable plan or a
    typed error.
  - Planning is deterministic for the same explicit inputs, independent of
    catalog order, free of hidden defaults and silent fallback, and contains no
    primitives, I/O, clocks, or RNG.
  - Plans contain no secret material and bind to metadata/opaque handles only.
  - Unit/property tests cover determinism, ordering, missing capabilities,
    incompatible constraints, temporal-edge inputs, and failure paths.
  - The API is documented as planning only; no operation executes here.

### PB-308 — Implement approved classical, PQC, and hybrid constructions

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-203, PB-302
- **Acceptance criteria:**
  - Any hybrid construction or multi-algorithm composition is implemented
    exactly as approved from published, reviewed designs using vetted
    providers; no custom combiner or KDF is introduced.
  - Component ciphertexts, public keys, transcript, and context binding follow
    the approved design; component failure never yields usable keying material.
  - Tests cover each approved classical, post-quantum, and hybrid combination,
    including failure and downgrade cases.
  - Documentation states the analyzed adversary models and limitations; no
    blanket quantum-resistance claim is made.

### PB-309 — Bind protocol and provider operations to plans and key records

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-305, PB-307
- **Acceptance criteria:**
  - An operation executes only when its descriptor, algorithm, plan step, key
    record identity, and key status match the selected plan and policy.
  - Mismatches, deprecated/inactive keys, or unavailable providers fail closed
    with typed errors; no silent substitution or downgrade occurs.
  - Executed steps can produce non-secret metadata receipts suitable for
    state/session updates; receipts contain no secret material.
  - Tests cover wrong descriptor, plan tampering, stale key status, skipped
    steps, and provider substitution.

---

## Phase 4 — State, key evolution, temporal coordination, and custody

**Phase gate:** durable metadata store passing contract tests, reviewed custody
boundary, deterministic clock-free temporal engine, key-evolution model and
workflows, and documented metadata/custody coordination semantics. No secret
material may enter metadata records.

### PB-401 — Implement a durable metadata `StateStore` backend

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Backend persists only approved non-secret metadata records and passes the
    shared contract suite.
  - Concurrency, atomicity, durability, backup, and failure behavior are
    documented and tested.
  - No secret material is accepted or stored.
  - Any persistence dependency is approved by ADR and passes `cargo-deny`.

### PB-402 — Extract shared `StateStore` conformance tests

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-401
- **Acceptance criteria:**
  - A reusable suite verifies insert/get/update/delete/list, duplicate handling,
    lifecycle transitions, immutable fields, and error mapping.
  - Both `MemoryStateStore` and the durable backend run the same suite.
  - Suites can be extended for approved session/evolution records without
    weakening existing checks.

### PB-403 — Define the key-custody boundary

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - ADR and interface define opaque secret handles, ownership, zeroization,
    error handling, and caller-supplied OS keystore/HSM integration points.
  - A decision records whether the boundary is proposed `pqc-custody` or an
    accepted alternative.
  - The interface prohibits secret material from entering `pqc-state`,
    orchestration plans, session metadata, and evaluation reports.
  - Secret generation/use uses approved randomness only; time is not an input
    to secret generation.
  - Threat model and invariants are updated with secret-handling rules.

### PB-404 — Specify metadata sensitivity and access control

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-401
- **Acceptance criteria:**
  - Metadata confidentiality/integrity requirements are documented (key
    identifiers, algorithm choices, timestamps, lineage, session metadata, and
    plans can be sensitive).
  - Backend expectations for authorization, audit, retention, and integrity are
    defined.
  - Any metadata encryption uses vetted libraries, never custom crypto.

### PB-405 — Define and test rotation, retirement, and compromise workflows

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-403
- **Acceptance criteria:**
  - Workflows specify metadata transitions, orchestration/session effects, and
    operator actions for rotation, expiry, retirement, revocation, and
    compromise propagation.
  - Tests cover transitions and refusal of non-usable statuses by protocol and
    orchestration paths.
  - Documentation clarifies that `Destroyed` status and record deletion do not
    prove erasure.
  - Recovery/re-protection effects are listed with explicit limits.

### PB-406 — Implement deterministic temporal coordination (`pqc-time` candidate)

- **Status:** In progress (Sprint 1 core implemented) · **Priority:** P0 · **Depends on:** PB-209
- **Progress:** `pqc-time` is implemented with explicit timestamps, durations,
  half-open validity windows, explicit grace periods, validated epoch
  schedules, and fail-closed clock coordinator; `pqc-engine` evaluates
  temporal policies against validated contexts; `pqc-sim` produces
  deterministic temporal traces; tests cover boundaries, rollback, drift,
  missing time, invalid schedules, and deterministic replay. Lifecycle-specific
  cryptoperiods and session/key deadlines remain pending `pqc-lifecycle` and
  `pqc-session` designs.
- **Acceptance criteria:**
  - Pure crate/module evaluates validity windows, effective dates,
    cryptoperiods, schedules, deadlines, and grace periods from explicit public
    time inputs.
  - No system clock read, I/O, network, RNG, or time-derived secret exists in
    the implementation; dependency policy matches the accepted design.
  - Deterministic boundary tests cover interval edges, expiry, grace periods,
    rollover, and simulated skew/rollback per the design.
  - Documentation states time assumptions and limits; time is explicitly not
    an entropy or freshness guarantee.
  - If a separate `pqc-time` crate is created, it is added by ADR and the
    workspace dependency rules are updated.

### PB-407 — Implement key evolution metadata and planning (`pqc-lifecycle` candidate)

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-210, PB-401
- **Acceptance criteria:**
  - Metadata and pure planning cover versions/generations, lineage, purposes,
    successor/predecessor relations, rotation, retirement, revocation, and
    compromise propagation as designed.
  - Existing `KeyRecord` data can be represented or migrated through a documented,
    reviewed path; immutability and lifecycle invariants are preserved.
  - Planning is deterministic, metadata-only, and produces explicit plans or
    typed errors; it never holds secret material.
  - Tests cover lineage cycles, missing successors, premature retirement,
    revoked/compromised propagation, and old-data access cases.
  - If a separate `pqc-lifecycle` crate is created, it is added by ADR.

### PB-408 — Define and implement metadata–custody coordination

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-403, PB-407
- **Acceptance criteria:**
  - Ordering and idempotency for rotation/creation, activation, use, retirement,
    revocation, and destruction across metadata and opaque custody handles are
    documented.
  - Failure and crash scenarios are specified and tested with a fake custody
    handle; partial states, retries, and reconciliation are explicit.
  - Documentation does not claim atomicity, rollback, or recovery guarantees
    unless demonstrated and scoped.
  - No secret material crosses into metadata types, logs, or errors.

### PB-409 — Isolate durable state backend crate(s)

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-401
- **Acceptance criteria:**
  - A storage ADR decides whether concrete backend(s) live in separate crates
    (proposed) or elsewhere, with names, dependencies, and default features.
  - Backend crate(s) depend on `pqc-state` without pushing storage dependencies
    into `pqc-core` or `pqc-state`'s pure contract.
  - Backend passes the shared conformance suite and `cargo-deny`; no hosted or
    network service is required by default.

---

## Phase 5 — Adaptive policy, session lifecycle, recovery, SDK, and simulation

**Phase gate:** reviewed policy validation, session lifecycle and recovery
implementation matching design, SDK stability policy, and expanded
deterministic simulation. No commercial, network, or secret-bearing dependency
enters the core.

### PB-501 — Add versioned policy inputs and validation

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - New context or policy inputs (for example deployment profile, regulatory
    constraints, retention, explicit temporal windows, lifecycle state) are
    additive, versioned, and covered by unit tests.
  - Policy inputs accept explicit time values where needed and never cause a
    hidden clock read; time remains a scheduling input, not entropy.
  - Policy validation reports misconfiguration without silently changing
    posture or falling back.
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

- **Status:** In progress (Sprint 1 temporal and orchestration-pipeline scenarios) · **Priority:** P1 · **Depends on:** PB-501
- **Progress:** `pqc-sim` supports temporal scenarios with explicit scheduled
  and observed timestamps, epoch schedules, policy identifiers, catalog
  availability changes, epoch transitions, deterministic structured traces,
  and deterministic text rendering. It also supports orchestration scenarios
  over caller-facing requests and explicit provider descriptors, tracing plans
  and rejection reasons. Lifecycle, session, recovery, and future
  peer-capability scenarios remain pending.
- **Acceptance criteria:**
  - `pqc-sim` scenarios cover policy matrix combinations, temporal schedules
    and edge times, key evolution, session lifecycles, recovery plans, failure
    cases, and future peer-capability inputs.
  - Simulation remains deterministic, offline, clock-free, crypto-free, and
    free of wall-clock timing; time is an explicit scenario input.
  - Reports remain deterministic; any serialization format is versioned and
    validated.
  - Docs state simulation is a planning aid, not a security evaluation or
    benchmark.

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
  - Guide explains what each posture does and does not guarantee across
    classical, post-quantum, and hybrid classes, with example policies clearly
    labeled as examples.
  - Known misuse cases (for example `ClassicalOnly` for long-lived data,
    treating a declared NIST category as proof, or treating time as entropy)
    are highlighted.
  - No example profile is labeled recommended for all users, and no
    quantum-resistance claim is made.

### PB-506 — Implement session lifecycle engine (`pqc-session` candidate)

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-208, PB-305, PB-406, PB-407
- **Acceptance criteria:**
  - Non-secret session metadata, states, and transitions match the accepted
    design; session keys/secrets never appear in session records.
  - Time-driven triggers (expiry, rekey due, grace periods) consume explicit
    temporal inputs; no system clock, I/O, or RNG exists in the session
    planning layer.
  - Integration with orchestration plans, key lifecycle records, and protocol
    execution uses explicit bindings; invalid transitions and stale references
    fail closed.
  - Tests cover the full transition matrix, boundary times, failure paths, and
    deterministic replay.
  - If a separate `pqc-session` crate is created, it is added by ADR.

### PB-507 — Implement compromise recovery orchestration

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-208, PB-506
- **Acceptance criteria:**
  - Recovery accepts explicit caller/operator compromise or failure signals;
    docs state PQC does not detect compromise or guarantee recovery.
  - Containment, revocation/compromise propagation, session termination,
    successor activation, re-establishment planning, and recovery verification
    steps follow the accepted design and integrate with custody/state safely.
  - Tests cover partial failure, stale keys/sessions, repeated signals,
    split-brain, and recovery interrupted by time boundaries.
  - No claim of complete remediation or erasure is made.

### PB-508 — Implement policy-driven migration and deprecation planning

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-501, PB-407
- **Acceptance criteria:**
  - Algorithms/providers can be marked deprecated or retired in catalog/policy
    data, and plans identify affected keys, sessions, and data classes.
  - Migration schedules use explicit temporal inputs and distinguish policy
    planning from actual data re-protection.
  - Any re-protection requires approved protocols and vetted providers; no
    automatic re-encryption or quantum-resistance guarantee is implied.
  - Tests cover classical-to-PQC, PQC-to-successor, hybrid transitions, and
    unmigratable/unknown states.

### PB-509 — Persist non-secret session metadata

- **Status:** Planned · **Priority:** P1 · **Depends on:** PB-401, PB-506
- **Acceptance criteria:**
  - Approved session metadata records persist through the `StateStore`
    contract or a reviewed companion store; no session keys or secrets are
    stored.
  - Retention, expiry cleanup, and list/query behavior are documented and
    tested; deletion is not represented as cryptographic erasure.
  - Conformance tests cover restart, stale records, and invalid transitions.

---

## Phase 6 — Benchmarking, adversarial evaluation, audit, and pilots

**Phase gate:** benchmark and adversarial evaluation results recorded with
scope and limits, findings resolved or accepted, independent audit complete,
and explicitly scoped pilots that do not claim production readiness.

### PB-601 — Build the adversarial test suite

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Property tests, fuzzing runs, downgrade/replay/malformed-input tests, and
    error-path tests cover implemented providers, protocol, orchestration, and
    session/evolution code.
  - Adversarial cases include time skew/rollback, stale sessions, provider
    substitution, compromise propagation, recovery failure, and premature key
    retirement.
  - Failure cases never yield usable keying material or silent fallback.
  - Mutation-testing or coverage gaps are reviewed where practical.

### PB-602 — Conduct side-channel and timing review

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Secret-dependent paths, error behavior, session/temporal handling, and
    library assumptions are reviewed by qualified reviewers.
  - Residual risks and untested platforms are documented.
  - Findings are fixed or explicitly accepted.

### PB-603 — Commission an independent security audit

- **Status:** Planned · **Priority:** P0
- **Acceptance criteria:**
  - Audit scope, version/commit, and assumptions are recorded, covering the
    implemented components and their orchestration/session/temporal/evolution
    interactions as applicable.
  - Findings are remediated or documented with risk acceptance.
  - Public summary accurately states what was and was not reviewed; no
    certification or quantum-resistance claim is made.

### PB-604 — Run constrained pilot evaluations

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-603
- **Acceptance criteria:**
  - Pilots have documented scope, data limits, monitoring, rollback, clock and
    time assumptions, and explicit risk acceptance.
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
    incident response, evaluation evidence, and claim review.
  - No release is labeled production-ready unless the checklist is met and
    independently reviewed.

### PB-607 — Build reproducible benchmarking harness (`pqc-bench` candidate)

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-302, PB-307, PB-506
- **Acceptance criteria:**
  - Harness measures selection/orchestration planning and approved provider,
    protocol, and session operations with fixed, documented inputs.
  - Environment, versions, parameters, warm-up, and measurement methodology are
    recorded; results are reproducible within stated variance.
  - Inputs and reports never contain secret material; benchmark builds are
    non-production and not part of production dependency paths.
  - Documentation states results are performance/cost evidence only, not
    side-channel or security evidence.
  - If a separate `pqc-bench` crate is created, it is added by ADR.

### PB-608 — Run adversarial evaluation exercises

- **Status:** Planned · **Priority:** P0 · **Depends on:** PB-601
- **Acceptance criteria:**
  - Scenario corpus covers policy misuse, time manipulation, downgrade,
    provider/plan substitution, replay, stale sessions, compromise propagation,
    recovery failure, and resource exhaustion.
  - Exercises combine automated scenarios with documented manual/red-team review
    of assumptions and operator workflows.
  - Findings are triaged into backlog items with severity and evidence; negative
    results (cases handled as designed) are recorded without being called proof.
  - Evaluation materials contain no production secrets.

### PB-609 — Maintain an evaluation evidence register

- **Status:** Planned · **Priority:** P1
- **Depends on:** PB-601, PB-603, PB-607, PB-608
- **Acceptance criteria:**
  - Register maps public claims to tests, benchmarks, adversarial findings,
    audit reports, or design rationale, with commit/version and scope.
  - Functional, performance, and security evidence are clearly distinguished;
    simulation is not listed as security evidence.
  - Out-of-scope conditions and known residual risks are recorded alongside
    positive results.
  - Updated at every phase gate and before any release or public claim.
