# Security Invariants

- **Status:** initial set for the pre-alpha engineering foundation and broader
  adaptive-orchestration scope
- **Last reviewed:** 2026-12-30
- **Related:** [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0009](adr/0009-proposed-component-additions.md),
  [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md),
  [ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)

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
| INV-002 | `pqc-core` has no normal third-party dependencies and performs no I/O, networking, clock, or RNG access. | Keeps the domain model pure, auditable, and independent of commercial or platform SDKs. | Empty `[dependencies]` in `crates/pqc-core/Cargo.toml`; CI fails unless `cargo tree --package pqc-core --edges normal` has exactly one line. No third-party crates exist anywhere today. | **Enforced for dependencies; review for I/O** |
| INV-003 | The initial foundation implements no cryptographic primitives, key operations, protocols, or orchestration execution. | Prevents accidental or premature security claims and protocol risk. | Scope review for `0.1.0`; dependency tree contains only workspace crates. | **Process (verified for this baseline)** |
| INV-004 | All future classical and post-quantum cryptographic primitives and operations are delegated to maintained, established libraries behind reviewed provider adapters (currently `pqc-pqc`, or a provider-neutral successor accepted by ADR). No custom primitives, combiners, KDFs, RNGs, or constant-time helpers in PQC code. | Custom cryptography is a known source of catastrophic flaws. | [ADR-0003](adr/0003-no-custom-cryptography.md), [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md), `CONTRIBUTING.md`, code review, dependency policy. Not machine-checkable in general. | **Process** |
| INV-005 | Only `Active` descriptors can be selected. `Candidate` and `Deprecated` entries are never selected. | Prevents unreviewed or retired algorithms from being chosen. | `Engine::select_algorithm` and `Orchestrator::plan` filters; integration tests `only_active_matching_family_entries_are_selectable`, `deprecated_and_candidate_algorithms_are_rejected_with_explicit_reasons`. | **Enforced by tests** |
| INV-006 | Selection respects the posture produced by the policy/request and never falls back outside its allowed classes. | Downgrade within the selection API must require an explicit policy result, not an implicit fallback. | `PolicyPosture::allows` filter in the engine and orchestrator; tests for all five postures and failure when no class matches. | **Enforced by tests** |
| INV-007 | Selection and orchestration planning are deterministic for the same catalog contents, request, context, and policy, and are independent of catalog and provider registration order. | Predictable policy evaluation and reproducible tests. | Documented ranking in `Engine` and `Orchestrator`; tests for determinism, catalog order independence, provider order independence, and explicit tie-breaks. | **Enforced by tests** |
| INV-008 | `pqc-state` records and APIs contain no secret key material, seeds, or shared secrets. | Metadata storage must not silently become a secret store or expand the impact of a state compromise. | `KeyRecord` fields are metadata only; crate docs and [ADR-0006](adr/0006-state-crate-is-metadata-only.md). Future changes require review. | **Design + review** |
| INV-009 | Metadata lifecycle transitions follow the `KeyStatus` state machine, and `algorithm` / `created_at_epoch_secs` are immutable after insertion. | Prevents inconsistent key metadata and silent key replacement. | Validated by `MemoryStateStore::update_key`; tests cover allowed transitions, invalid transitions, and immutable fields. Future stores must satisfy the same contract tests. | **Enforced for reference store** |
| INV-010 | The workspace has no dependency on a paid API, hosted control plane, telemetry endpoint, or network service. | Keeps the project open, self-contained, and usable offline. | Zero third-party dependencies; no networking code; CI core dependency check; [ADR-0002](adr/0002-core-independence-from-commercial-platform.md). Future optional integrations must be separate and off by default. | **Enforced for current tree; review for future changes** |
| INV-011 | Formatting, Clippy, tests, and rustdoc must pass with warnings denied; public items are documented. | Keeps the foundation maintainable and catches low-level defects early. | CI jobs: `cargo fmt --check`, `cargo clippy ... -D warnings`, tests on Linux/macOS/Windows, `RUSTDOCFLAGS="-D warnings" cargo doc`, MSRV check; `missing_docs = "warn"` in workspace lints. | **Enforced in CI** |
| INV-012 | Dependency changes must satisfy `deny.toml` and require explicit review. | Limits supply-chain risk and license surprises. | `cargo-deny` job; Dependabot; committed `Cargo.lock`; contribution checklist. | **Partially enforced** (Actions are tag-pinned, not SHA-pinned; `cargo-deny` does not inspect non-Rust files) |
| INV-013 | Documentation and identifiers do not claim production readiness, audit, certification, quantum resistance, or unverified security guarantees. | Misleading claims can cause unsafe deployment. | Status notices across README, crate docs, and ADRs; review. No automated check for wording. | **Process** |
| INV-014 | Time is public scheduling input, never secret entropy. No key, seed, nonce, IV, salt, or secret may be derived from or mixed with a timestamp, clock reading, duration, or schedule; pure crates never read clocks. | Predictable/reused secrets and non-deterministic planning. | [ADR-0008](adr/0008-temporal-coordination-as-public-input.md), [ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md); `pqc-time` accepts only explicit timestamps and performs no I/O, RNG, entropy derivation, or clock access; workspace dependency checks keep its dependency on `pqc-core` only. | **Enforced for current pure crates by dependency review and tests** |
| INV-015 | Secret material never appears in metadata records, orchestration plans, session metadata, simulation inputs/reports, benchmark reports, or evaluation evidence; only opaque custody handles may cross into planning layers. | Limits blast radius of state, planning, and evaluation leaks. | `KeyRecord` is metadata-only (INV-008); [ADR-0006](adr/0006-state-crate-is-metadata-only.md), [ADR-0009](adr/0009-proposed-component-additions.md); future type/review enforcement. | **Design + review; no secrets handled yet** |
| INV-016 | Classical and post-quantum algorithms are integrated through one provider boundary; hybrid or multi-algorithm constructions use only published, reviewed designs and vetted providers. No blanket quantum-resistance claim is permitted. | Avoids ad hoc combiners and misrepresented assurance. | [ADR-0003](adr/0003-no-custom-cryptography.md), [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md), review, Phase 2/3 gates. | **Process** |
| INV-017 | Simulation, benchmark, and adversarial evaluation results are labeled with what they measure and are never presented as security proof or audit evidence. | Prevents evidence from being misread as assurance. | Documentation rules, Phase 6 evidence register (PB-609), review. | **Process** |
| INV-018 | Temporal validation fails closed: missing time, clock drift beyond configured tolerance, clock rollback, and out-of-schedule timestamps return typed errors, do not advance coordinator state, and never trigger policy evaluation or selection. | Prevents stale or manipulated time from silently producing a selection. | `pqc-time` `TemporalCoordinator::evaluate` checks and `TemporalError`; `pqc-sim` trace records temporal errors without selection; tests in `pqc-time`, `pqc-engine`, and `pqc-sim` cover each failure and state preservation. | **Enforced by tests for current code** |
| INV-019 | The orchestration pipeline fails closed with typed rejection reasons for no providers, duplicate provider identifiers, unavailable providers, unsupported families, deprecated/candidate/non-selectable statuses, posture-incompatible classes, caller-unsupported capabilities, and insufficient declared categories. Plans contain only declared metadata and explain that selection does not establish cryptographic security. | Prevents unsupported, deprecated, or incompatible configurations from silently passing and keeps plans honestly labeled. | `Orchestrator::plan` eligibility checks and `RejectionReason`; tests in `pqc-engine` and `pqc-sim`; examples label metadata-only outcomes. | **Enforced by tests for current code** |

## How to verify locally

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --all-features --locked
cargo test --workspace --doc --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

# INV-002: pqc-core must have no normal dependencies (output is one line)
cargo tree --package pqc-core --edges normal --prefix none

# INV-001: no unsafe blocks or declarations in workspace Rust sources
rg -n 'unsafe' crates --glob '*.rs' || true
```

`cargo-deny check` (INV-012) is run in CI from `deny.toml`; the `[graph]`
section in that file enables all features, so no `--all-features` flag is
needed on the command line.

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
- **Provider metadata is unverified.** Descriptors are declarations by an
  adapter, including declared NIST categories.
- **No runtime secrets exist yet.** Secret-handling invariants (zeroization,
  ownership, non-cloneable types) must be added before any key operation is
  implemented.
- **Temporal core exists; lifecycle, session, and recovery rules do not.**
  INV-014 and INV-018 are enforced for the `pqc-time` core and temporal
  simulation path. Lifecycle cryptoperiods, session deadlines, cross-node time
  disagreement, and authenticated time remain future design. INV-015 to INV-017
  remain scope/process rules beyond the absence of secrets and operations.
- **Multi-step orchestration and protocol binding are not implemented.** The
  Sprint 1 pipeline plans one metadata-only configuration per request with
  explicit rejections ([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md));
  multi-step plans and operation/key/plan binding (PB-207, PB-309) remain future
  requirements.
- **Evaluation evidence is not yet tracked.** The evidence register (PB-609) is
  planned for Phase 6.

## Changing these invariants

Adding, weakening, or removing an invariant requires:

1. An ADR explaining the change and its security consequences.
2. Updates to this document and any affected threat-model entries.
3. Tests or CI checks that demonstrate the new rule.
4. Review by someone other than the author where the project has more than one
   maintainer.
