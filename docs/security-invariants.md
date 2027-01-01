# Security Invariants

- **Status:** working set for the pre-alpha engineering foundation, broader
  adaptive-orchestration scope, and ML-KEM-768/ML-DSA-65/X25519/Ed25519
  provider slices
- **Last reviewed:** 2027-01-01
- **Related:** [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0009](adr/0009-proposed-component-additions.md),
  [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md),
  [ADR-0011](adr/0011-deterministic-orchestration-pipeline.md),
  [ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
  [ADR-0015](adr/0015-classical-provider-integration.md),
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)

## What an invariant means here

These are properties the codebase is expected to preserve as it evolves. Each
entry states how the property is checked and how confident we can be in that
check. "Enforced" means an automated check or type-system rule covers the
property as scoped. "Process" means it depends on review and documentation.
None of these invariants is a security proof or an audit result.

## Invariants

| ID | Invariant | Rationale | Enforcement | Status |
| --- | --- | --- | --- | --- |
| INV-001 | No `unsafe` code in workspace crates. | Memory-safety defects in a cryptographic path can be catastrophic. | `unsafe_code = "forbid"` in workspace lints; compiled in every CI job. | **Enforced** |
| INV-002 | `pqc-core` has no normal third-party dependencies and performs no I/O, networking, clock, or RNG access. | Keeps the domain model pure, auditable, and independent of commercial or platform SDKs. | Empty `[dependencies]` in `crates/pqc-core/Cargo.toml`; CI fails unless `cargo tree --package pqc-core --edges normal` has exactly one line. Third-party provider dependencies are confined to `pqc-pqc`. | **Enforced for dependencies; review for I/O** |
| INV-003 | PQC implements no cryptographic primitives, combiners, KDFs, RNGs, or protocol logic itself. The ML-KEM-768 adapter exposes key-generation, public-key import/export, encapsulation, and decapsulation solely by delegating to pinned `ml-kem = 0.3.3`; the ML-DSA-65 adapter exposes signing-key generation, verifying-key import/export, pure external randomized signing, and verification solely by delegating to pinned `ml-dsa = 0.1.3`; the X25519 adapter exposes key-generation, public-key import/export, and shared-secret derivation solely by delegating to pinned `x25519-dalek = 3.0.0`, and the Ed25519 adapter exposes key-generation, verifying-key import/export, pure deterministic signing, and strict verification solely by delegating to pinned `ed25519-dalek = 3.0.0`. Planning layers still perform no cryptographic operation and no protocol/session orchestration or hybrid combination exists. | Prevents accidental or premature security claims and protocol risk while allowing vetted provider integrations. | [ADR-0012](adr/0012-ml-kem-provider-integration.md), [ADR-0014](adr/0014-ml-dsa-provider-integration.md), [ADR-0015](adr/0015-classical-provider-integration.md); provider dependencies confined to `pqc-pqc`; adapter code review and tests; `pqc-engine` generic with no algorithm-specific imports. | **Enforced for dependency isolation and code placement; process review for adapter misuse** |
| INV-004 | All classical and post-quantum cryptographic primitives and operations are delegated to maintained, established libraries behind reviewed provider adapters (currently `pqc-pqc` with pinned `ml-kem 0.3.3`, `ml-dsa 0.1.3`, `x25519-dalek 3.0.0`, and `ed25519-dalek 3.0.0`, plus direct fallible `getrandom 0.4.4` for key generation, or a provider-neutral successor accepted by ADR). No custom primitives, combiners, KDFs, RNGs, or constant-time helpers in PQC code. | Custom cryptography is a known source of catastrophic flaws. | [ADR-0003](adr/0003-no-custom-cryptography.md), [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md), [ADR-0012](adr/0012-ml-kem-provider-integration.md), [ADR-0014](adr/0014-ml-dsa-provider-integration.md), [ADR-0015](adr/0015-classical-provider-integration.md), `CONTRIBUTING.md`, code review, dependency policy. Not machine-checkable in general. | **Process** |
| INV-005 | Only `Active` descriptors can be selected. `Candidate` and `Deprecated` entries are never selected. | Prevents unreviewed or retired algorithms from being chosen. | `Engine::select_algorithm` and `Orchestrator::plan` filters; integration tests `only_active_matching_family_entries_are_selectable`, `deprecated_and_candidate_algorithms_are_rejected_with_explicit_reasons`. | **Enforced by tests** |
| INV-006 | Selection respects the posture produced by the policy/request and never falls back outside its allowed classes. | Downgrade within the selection API must require an explicit policy result, not an implicit fallback. | `PolicyPosture::allows` filter in the engine and orchestrator; tests for all five postures and failure when no class matches. | **Enforced by tests** |
| INV-007 | Selection and orchestration planning are deterministic for the same catalog contents, request, context, and policy, and are independent of catalog and provider registration order. | Predictable policy evaluation and reproducible tests. | Documented ranking in `Engine` and `Orchestrator`; tests for determinism, catalog order independence, provider order independence, and explicit tie-breaks. | **Enforced by tests** |
| INV-008 | `pqc-state` records and APIs contain no secret key material, seeds, or shared secrets. | Metadata storage must not silently become a secret store or expand the impact of a state compromise. | `KeyRecord` fields are metadata only; crate docs and [ADR-0006](adr/0006-state-crate-is-metadata-only.md). Future changes require review. | **Design + review** |
| INV-009 | Metadata lifecycle transitions follow the `KeyStatus` state machine, and `algorithm` / `created_at_epoch_secs` are immutable after insertion. | Prevents inconsistent key metadata and silent key replacement. | Validated by `MemoryStateStore::update_key`; tests cover allowed transitions, invalid transitions, and immutable fields. Future stores must satisfy the same contract tests. | **Enforced for reference store** |
| INV-010 | The workspace has no dependency on a paid API, hosted control plane, telemetry endpoint, or network service. | Keeps the project open, self-contained, and usable offline. | Provider crates are public crates.io dependencies with permissive licenses; no PQC networking/telemetry code; `pqc-core` dependency check; [ADR-0002](adr/0002-core-independence-from-commercial-platform.md), [ADR-0012](adr/0012-ml-kem-provider-integration.md). Future optional integrations must be separate and off by default. | **Enforced for current tree; review for future changes** |
| INV-011 | Formatting, Clippy, tests, and rustdoc must pass with warnings denied; public items are documented. | Keeps the foundation maintainable and catches low-level defects early. | CI jobs: `cargo fmt --check`, `cargo clippy ... -D warnings`, tests on Linux/macOS/Windows, `RUSTDOCFLAGS="-D warnings" cargo doc`, MSRV check; `missing_docs = "warn"` in workspace lints. | **Enforced in CI** |
| INV-012 | Dependency changes must satisfy `deny.toml` and require explicit review. | Limits supply-chain risk and license surprises. | `cargo-deny` job; Dependabot; committed `Cargo.lock`; contribution checklist. | **Partially enforced** (Actions are tag-pinned, not SHA-pinned; `cargo-deny` does not inspect non-Rust files) |
| INV-013 | Documentation and identifiers do not claim production readiness, audit, certification, quantum resistance, or unverified security guarantees. | Misleading claims can cause unsafe deployment. | Status notices across README, crate docs, and ADRs; review. No automated check for wording. | **Process** |
| INV-014 | Time is public scheduling input, never secret entropy. No key, seed, nonce, IV, salt, or secret may be derived from or mixed with a timestamp, clock reading, duration, or schedule; pure crates never read clocks. | Predictable/reused secrets and non-deterministic planning. | [ADR-0008](adr/0008-temporal-coordination-as-public-input.md), [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md); `pqc-time` accepts only explicit timestamps and performs no I/O, RNG, entropy derivation, or clock access; workspace dependency checks keep its dependency on `pqc-core` only. | **Enforced for current pure crates by dependency review and tests** |
| INV-015 | Secret material never appears in metadata records, orchestration plans, session metadata, simulation inputs/reports, benchmark reports, or evaluation evidence; only opaque handles or adapter-local secret types may exist outside custody, and no custody boundary exists yet. | Limits blast radius of state, planning, and evaluation leaks. | `KeyRecord` is metadata-only (INV-008); plan/simulation trace types contain only descriptors, identifiers, policy, and operation names; ML-KEM, ML-DSA, X25519, and Ed25519 adapters redact secret `Debug` output and errors (INV-022, INV-024, INV-025, INV-026); [ADR-0006](adr/0006-state-crate-is-metadata-only.md), [ADR-0009](adr/0009-proposed-component-additions.md), [ADR-0012](adr/0012-ml-kem-provider-integration.md), [ADR-0014](adr/0014-ml-dsa-provider-integration.md), [ADR-0015](adr/0015-classical-provider-integration.md). | **Enforced by types/tests for current adapters and planning layers; review for future changes** |
| INV-016 | Classical and post-quantum algorithms are integrated through one provider boundary; hybrid or multi-algorithm constructions use only published, reviewed designs and vetted providers. No blanket quantum-resistance claim is permitted. | Avoids ad hoc combiners and misrepresented assurance. | [ADR-0003](adr/0003-no-custom-cryptography.md), [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md), review, Phase 2/3 gates. | **Process** |
| INV-017 | Simulation, benchmark, and adversarial evaluation results are labeled with what they measure and are never presented as security proof or audit evidence. | Prevents evidence from being misread as assurance. | Documentation rules, Phase 6 evidence register (PB-609), review. | **Process** |
| INV-018 | Temporal validation fails closed: missing time, clock drift beyond configured tolerance, clock rollback, and out-of-schedule timestamps return typed errors, do not advance coordinator state, and never trigger policy evaluation or selection. | Prevents stale or manipulated time from silently producing a selection. | `pqc-time` `TemporalCoordinator::evaluate` checks and `TemporalError`; `pqc-sim` trace records temporal errors without selection; tests in `pqc-time`, `pqc-engine`, and `pqc-sim` cover each failure and state preservation. | **Enforced by tests for current code** |
| INV-019 | The orchestration pipeline fails closed with typed rejection reasons for no providers, duplicate provider identifiers, unavailable providers, unsupported families, deprecated/candidate/non-selectable statuses, posture-incompatible classes, caller-unsupported capabilities, and insufficient declared categories. Plans contain only declared metadata, report only the selected available provider's declared executable operations (or none for metadata-only providers), and explain that selection does not establish cryptographic security. | Prevents unsupported, deprecated, or incompatible configurations from silently passing and keeps plans honestly labeled. | `Orchestrator::plan` eligibility checks and `RejectionReason`; `Engine` availability check and `EngineError::ProviderUnavailable`; `ExecutionPlan::executable_operations` / `Selection::executable_operations`; tests in `pqc-engine`, `pqc-sim`, and `pqc-pqc`; examples label metadata-only outcomes. | **Enforced by tests for current code** |
| INV-020 | ML-KEM-768 support is implemented only through the pinned provider adapter `pqc-pqc::ml_kem` delegating FIPS 203 operations to `ml-kem = 0.3.3`; `pqc-core` and `pqc-engine` contain no ML-KEM-specific types, encodings, or algorithms. Adapter validation uses official NIST ACVP vectors and negative tests, with recorded provenance. | Keeps primitives and encoding details isolated in a vetted adapter and provides reproducible conformance evidence. | `crates/pqc-pqc/src/ml_kem.rs`, `tests/vectors/PROVENANCE.md`, adapter unit/integration tests; workspace dependency graph; [ADR-0012](adr/0012-ml-kem-provider-integration.md). | **Enforced by tests and code review for current adapter; vectors are conformance evidence only, not assurance** |
| INV-021 | Declared provider capabilities, declared availability, and executable-operation declarations are distinct. Metadata-only providers declare no operations; each real adapter declares only its implemented operation subset (ML-KEM declares its five KEM operations; ML-DSA declares key generation plus verifying-key import/export, signing, and verification; X25519 declares key generation plus key-agreement public-key import/export and shared-secret derivation; Ed25519 declares key generation plus verifying-key import/export, signing, and verification); unavailable providers are rejected by `Engine` and `Orchestrator`; plans/selections never report operations not declared by the selected available provider; canonical discovery preserves and orders declared operation capabilities. | Prevents planning from claiming an operation is executable when the provider does not declare or expose it, or selecting an unavailable provider. | `ProviderOperations`/`AlgorithmOperationCapabilities`, `Provider::operation_capabilities` defaulting to none, per-adapter operation constants, `Engine` and `Orchestrator` checks, canonical provider sorting; tests in `pqc-pqc`, `pqc-engine`, `pqc-sim`, and `pqc-sdk`. | **Enforced by tests for current code; declarations remain unverified adapter claims** |
| INV-022 | ML-KEM secret types are opaque and non-`Clone`, redact `Debug`, expose no production secret-key serialization, and zeroize: `MlKem768SharedSecret` requires explicit `expose_secret()` and zeroizes on drop; temporary secret/randomness buffers are zeroized; errors contain no secret values. Deterministic seed/randomness helpers are non-default `test-vectors`-feature APIs with explicit non-production warnings. | Limits accidental secret leakage and predictable-randomness misuse in a real cryptographic adapter. | Types and `Drop` in `pqc-pqc/src/ml_kem.rs`; redaction/error/helper tests in `pqc-pqc/tests/ml_kem.rs`; [ADR-0012](adr/0012-ml-kem-provider-integration.md). Zeroization is best-effort at type level and not an independent audit or memory-locking guarantee. | **Enforced by types/tests for current adapter; process review for misuse and memory-level limits** |
| INV-023 | ML-DSA-65 support is implemented only through the pinned adapter `pqc-pqc::ml_dsa` delegating FIPS 204 pure external operations to `ml-dsa = 0.1.3`; `pqc-core` and `pqc-engine` contain no ML-DSA-specific types, encodings, or algorithms. The adapter validates verifying-key/signature lengths, signature encodings, and context limits, exposes no pre-hash or external-mu/internal interfaces, and checks official NIST ACVP vectors and negative cases with recorded provenance. | Keeps signature primitives and encoding details isolated in a vetted adapter and provides reproducible conformance evidence without claiming audit or production readiness. | `crates/pqc-pqc/src/ml_dsa.rs`, `crates/pqc-pqc/src/ml_dsa/tests.rs`, `crates/pqc-pqc/tests/ml_dsa.rs`, `tests/vectors/PROVENANCE.md`; workspace dependency graph; [ADR-0014](adr/0014-ml-dsa-provider-integration.md). | **Enforced by tests and code review for current adapter; vectors are conformance evidence only, not assurance** |
| INV-024 | ML-DSA secret types are opaque and non-`Clone`, redact `Debug`, expose no production signing-key/seed serialization, and zeroize on drop: `MlDsa65SigningKey` wraps only the expanded key, `MlDsa65KeyPair` is non-`Clone` and redacts its signing key; default signing uses OS-backed hedged randomness and errors contain no secret values. Deterministic seed/fixed-randomness helpers are non-default `test-vectors`-feature APIs with explicit non-production warnings; the expanded-key decoder used for ACVP vectors is private test-only support. | Limits accidental signing-key leakage and deterministic-randomness misuse in a real signature adapter. | Types in `pqc-pqc/src/ml_dsa.rs`; redaction/error/helper tests in `pqc-pqc/tests/ml_dsa.rs` and `src/ml_dsa/tests.rs`; [ADR-0014](adr/0014-ml-dsa-provider-integration.md). Zeroization is best-effort at type level and not an independent audit or memory-locking guarantee. | **Enforced by types/tests for current adapter; process review for misuse and memory-level limits** |
| INV-025 | X25519 support is implemented only through the pinned adapter `pqc-pqc::x25519` delegating RFC 7748 operations to `x25519-dalek = 3.0.0`; `pqc-core` and `pqc-engine` contain no X25519-specific types, encodings, or algorithms. The adapter validates exact 32-byte public keys, rejects low-order/non-contributory peer keys with `NonContributorySharedSecret`, maps OS randomness failures to `RandomnessUnavailable`, and returns raw shared secrets only through opaque non-`Clone` redacted zeroizing `X25519SharedSecret` values requiring explicit `expose_secret()`. No production secret-key serialization API exists; deterministic secret-byte helpers are non-default `test-vectors`-only APIs. RFC 7748 vectors and negative tests have recorded provenance. | Isolates Diffie-Hellman encodings and secret handling in a vetted adapter and prevents silent acceptance of non-contributory secrets while providing reproducible conformance evidence. | `crates/pqc-pqc/src/x25519.rs`, `crates/pqc-pqc/tests/x25519.rs`, `tests/vectors/PROVENANCE.md`; workspace dependency graph; [ADR-0015](adr/0015-classical-provider-integration.md). | **Enforced by tests and code review for current adapter; vectors are conformance evidence only, not assurance; raw shared secrets require a reviewed KDF/hybrid design** |
| INV-026 | Ed25519 support is implemented only through the pinned adapter `pqc-pqc::ed25519` delegating RFC 8032 operations to `ed25519-dalek = 3.0.0`; `pqc-core` and `pqc-engine` contain no Ed25519-specific types, encodings, or algorithms. The adapter validates exact 32-byte verifying keys including compressed-point decoding, validates exact 64-byte signatures, uses strict verification rejecting weak/small-order keys and signatures and non-canonical `S`, implements pure deterministic signing with no per-signature randomness, maps OS randomness failures to `RandomnessUnavailable`, and exposes secret signing keys only as opaque non-`Clone` redacted zeroizing types with no production secret-key serialization API. No pre-hash or context variants are exposed; deterministic seed helpers are non-default `test-vectors`-only APIs. RFC 8032 vectors and negative tests have recorded provenance. | Isolates signature encodings and key handling in a vetted adapter and prevents signature/encoding misuse while providing reproducible conformance evidence. | `crates/pqc-pqc/src/ed25519.rs`, `crates/pqc-pqc/tests/ed25519.rs`, `tests/vectors/PROVENANCE.md`; workspace dependency graph; [ADR-0015](adr/0015-classical-provider-integration.md). | **Enforced by tests and code review for current adapter; vectors are conformance evidence only, not assurance; deterministic signing has not been reviewed for fault-injection sensitivity** |

## How to verify locally

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --all-features --locked
cargo test --workspace --doc --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

# INV-002: pqc-core must have no normal dependencies (output is one line)
cargo tree --package pqc-core --edges normal --prefix none

# Provider dependencies stay behind pqc-pqc
cargo tree --package pqc-engine --edges normal
cargo tree --package pqc-pqc --edges normal

# INV-001: no unsafe blocks or declarations in workspace Rust sources
rg -n 'unsafe' crates --glob '*.rs' || true

# Run adapter tests with and without test-only deterministic helpers
cargo test -p pqc-pqc --locked
cargo test -p pqc-pqc --all-features --locked

# Supply-chain policy and current MSRV (Rust 1.87 per ADR-0013)
cargo deny check
cargo +1.87.0 check --workspace --all-targets --all-features --locked
```

`cargo-deny check` (INV-012) is run in CI from `deny.toml`; the `[graph]`
section in that file enables all features, so no `--all-features` flag is
needed on the command line. Locally, cargo-deny 0.22.3 passes with the
committed lockfile after `RUSTSEC-2026-0385` in transitive `ctutils` 0.4.2 was
resolved by updating to `ctutils` 0.4.9; that release requires Rust 1.87,
which is why the MSRV is 1.87 under
[ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md).

## Known gaps and limits

- **Invariant 004 cannot be proven by tooling.** A reviewer must check that
  new code does not implement primitives, custom combiners, RNGs, or
  constant-time helpers.
- **INV-008 is a design convention, not a type-level guarantee.** A future
  field could add secret-like bytes to a record if review misses it.
- **INV-009 covers only `MemoryStateStore`.** Durable backends do not exist and
  will need a shared contract/conformance suite.
- **GitHub Actions are referenced by tags, not commit SHAs.** This is recorded
  as a follow-up in the product backlog.
- **Policy correctness is out of scope.** The engine enforces posture
  constraints, not whether the caller's posture is appropriate for the data.
- **Provider metadata and operation capabilities are unverified.** Descriptors,
  declared availability, and declared NIST categories are adapter declarations.
  The engine can only enforce consistency over those declarations.
- **Secret handling is limited and unaudited.** The ML-KEM, ML-DSA, X25519,
  and Ed25519 adapters provide opaque, redacted, non-`Clone` secret types and
  best-effort zeroization, but there is no custody boundary, secure
  allocator/memory locking, swap or core-dump protection, or independent audit
  of zeroization. `MlKem768SharedSecret::expose_secret()` and
  `X25519SharedSecret::expose_secret()` intentionally give callers raw
  shared-secret bytes; raw X25519 shared secrets are not symmetric keys and
  require a reviewed KDF or hybrid construction. ML-DSA and Ed25519 signing
  keys have no serialization API. No key storage or production secret-key
  import/export API exists.
- **Provider behavior and side channels are not independently reviewed.**
  Official NIST ACVP vectors and RFC 7748/RFC 8032 vectors plus negative tests
  demonstrate functional conformance for the tested cases only. The
  ML-KEM/ML-DSA/X25519/Ed25519 adapters and their providers have not undergone
  side-channel, fault, fuzzing, or external security review. X-Wing hybrid
  composition is design-only research in
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md); no combiner or KDF
  is implemented.
- **Test-only deterministic helpers must stay out of production.** The
  `test-vectors` feature is non-default, but Cargo features are additive and
  downstream builds could enable it. ML-DSA default signing remains hedged with
  OS randomness and Ed25519 pure signing remains deterministic per RFC 8032;
  deterministic seed/fixed-randomness/secret-byte helpers are feature-gated
  test helpers only.
- **Temporal core exists; lifecycle, session, and recovery rules do not.**
  INV-014 and INV-018 are enforced for the `pqc-time` core and temporal
  simulation path. Lifecycle cryptoperiods, session deadlines, cross-node time
  disagreement, and authenticated time remain future design. INV-015 to INV-017
  remain scope/process rules beyond the current metadata and adapter boundaries.
- **Multi-step orchestration and protocol binding are not implemented.** The
  Sprint 1 pipeline plans one metadata-only configuration per request with
  explicit rejections ([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md));
  ADR-0012 and ADR-0014 add declared executable operations to plans/selections
  but plans still do not bind or execute operations. Multi-step plans and
  operation/key/plan binding (PB-207, PB-309) remain future requirements.
- **Evaluation evidence is not yet tracked.** The evidence register (PB-609) is
  planned for Phase 6.

## Changing these invariants

Adding, weakening, or removing an invariant requires:

1. An ADR explaining the change and its security consequences.
2. Updates to this document and any affected threat-model entries.
3. Tests or CI checks that demonstrate the new rule.
4. Review by someone other than the author where the project has more than one
   maintainer.
