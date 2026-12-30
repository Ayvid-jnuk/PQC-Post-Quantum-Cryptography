# Security Invariants

- **Status:** initial set for the pre-alpha engineering foundation
- **Last reviewed:** 2026-12-30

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
| INV-002 | `ace-core` has no normal third-party dependencies and performs no I/O, networking, clock, or RNG access. | Keeps the domain model pure, auditable, and independent of commercial or platform SDKs. | Empty `[dependencies]` in `crates/ace-core/Cargo.toml`; CI fails unless `cargo tree --package ace-core --edges normal` has exactly one line. No third-party crates exist anywhere today. | **Enforced for dependencies; review for I/O** |
| INV-003 | The initial foundation implements no cryptographic primitives, key operations, or protocols. | Prevents accidental or premature security claims and protocol risk. | Scope review for `0.1.0`; dependency tree contains only workspace crates. | **Process (verified for this baseline)** |
| INV-004 | All future cryptographic primitives and operations are delegated to maintained, established libraries behind reviewed `ace-pqc` adapters. No custom primitives, combiners, RNGs, or constant-time primitives in ACE code. | Custom cryptography is a known source of catastrophic flaws. | [ADR-0003](adr/0003-no-custom-cryptography.md), `CONTRIBUTING.md`, code review, dependency policy. Not machine-checkable in general. | **Process** |
| INV-005 | Only `Active` descriptors can be selected. `Candidate` and `Deprecated` entries are never selected. | Prevents unreviewed or retired algorithms from being chosen. | `Engine::select_algorithm` filter; integration test `only_active_matching_family_entries_are_selectable`. | **Enforced by tests** |
| INV-006 | Selection respects the posture produced by the policy and never falls back outside its allowed classes. | Downgrade within the selection API must require an explicit policy result, not an implicit fallback. | `PolicyPosture::allows` filter in the engine; tests for all four postures and failure when no class matches. | **Enforced by tests** |
| INV-007 | Selection is deterministic for the same catalog contents, family, context, and policy, and is independent of catalog order. | Predictable policy evaluation and reproducible tests. | Documented ranking (class, category, identifier) in `Engine`; tests `selection_is_deterministic_and_independent_of_catalog_order` and `preferred_posture_ranks_class_then_category_then_identifier`. | **Enforced by tests** |
| INV-008 | `ace-state` records and APIs contain no secret key material, seeds, or shared secrets. | Metadata storage must not silently become a secret store or expand the impact of a state compromise. | `KeyRecord` fields are metadata only; crate docs and [ADR-0006](adr/0006-state-crate-is-metadata-only.md). Future changes require review. | **Design + review** |
| INV-009 | Metadata lifecycle transitions follow the `KeyStatus` state machine, and `algorithm` / `created_at_epoch_secs` are immutable after insertion. | Prevents inconsistent key metadata and silent key replacement. | Validated by `MemoryStateStore::update_key`; tests cover allowed transitions, invalid transitions, and immutable fields. Future stores must satisfy the same contract tests. | **Enforced for reference store** |
| INV-010 | The workspace has no dependency on a paid API, hosted control plane, telemetry endpoint, or network service. | Keeps the project open, self-contained, and usable offline. | Zero third-party dependencies; no networking code; CI core dependency check; [ADR-0002](adr/0002-core-independence-from-commercial-platform.md). Future optional integrations must be separate and off by default. | **Enforced for current tree; review for future changes** |
| INV-011 | Formatting, Clippy, tests, and rustdoc must pass with warnings denied; public items are documented. | Keeps the foundation maintainable and catches low-level defects early. | CI jobs: `cargo fmt --check`, `cargo clippy ... -D warnings`, tests on Linux/macOS/Windows, `RUSTDOCFLAGS="-D warnings" cargo doc`, MSRV check; `missing_docs = "warn"` in workspace lints. | **Enforced in CI** |
| INV-012 | Dependency changes must satisfy `deny.toml` and require explicit review. | Limits supply-chain risk and license surprises. | `cargo-deny` job; Dependabot; committed `Cargo.lock`; contribution checklist. | **Partially enforced** (Actions are tag-pinned, not SHA-pinned; `cargo-deny` does not inspect non-Rust files) |
| INV-013 | Documentation and identifiers do not claim production readiness, audit, certification, or unverified security guarantees. | Misleading claims can cause unsafe deployment. | Status notices across README, crate docs, and ADRs; review. No automated check for wording. | **Process** |

## How to verify locally

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --all-features --locked
cargo test --workspace --doc --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

# INV-002: ace-core must have no normal dependencies (output is one line)
cargo tree --package ace-core --edges normal --prefix none

# INV-001: no unsafe blocks or declarations in workspace Rust sources
rg -n 'unsafe' crates --glob '*.rs' || true
```

`cargo-deny` (INV-012) is run in CI from `deny.toml`.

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
  adapter.
- **No runtime secrets exist yet.** Secret-handling invariants (zeroization,
  ownership, non-cloneable types) must be added before any key operation is
  implemented.

## Changing these invariants

Adding, weakening, or removing an invariant requires:

1. An ADR explaining the change and its security consequences.
2. Updates to this document and any affected threat-model entries.
3. Tests or CI checks that demonstrate the new rule.
4. Review by someone other than the author where the project has more than one
   maintainer.
