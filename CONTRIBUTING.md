# Contributing to PQC

Thank you for considering a contribution to PQC — Post-Quantum Cryptography.
This project is an early engineering foundation for adaptive cryptographic
orchestration across classical and post-quantum cryptography, with state and
key evolution, temporal coordination, algorithm agility and security policy,
session lifecycle and compromise recovery, and
simulation/benchmarking/adversarial evaluation. Post-quantum cryptography is a
major capability, not the whole project. We welcome careful design discussion,
documentation improvements, tests, and reviewed code.

Please read this guide, [SECURITY.md](SECURITY.md), and the
[security invariants](docs/security-invariants.md) before starting. By
contributing, you agree that your contributions are licensed under the
[MIT License](LICENSE).

## Ground rules

- Be respectful and constructive. Harassment, personal attacks, and
  dismissive behavior are not acceptable.
- Keep claims honest. This project is pre-alpha and does not claim secure,
  quantum-resistant, audited, certified, or production-ready cryptography. Do
  not add language that implies otherwise.
- Do not implement custom cryptographic primitives or invent novel
  constructions, combiners, KDFs, or random number generators. See
  [ADR-0003](docs/adr/0003-no-custom-cryptography.md).
- Treat time as public scheduling input, never as a source of secret entropy or
  an unverified freshness proof. See
  [ADR-0008](docs/adr/0008-temporal-coordination-as-public-input.md).
- Do not add a dependency, protocol, state backend, proposed crate, or
  orchestration execution path without an accepted ADR and review.
- Keep the core independent of paid APIs, hosted services, telemetry, and
  commercial SDKs ([ADR-0002](docs/adr/0002-core-independence-from-commercial-platform.md)).

## Before you start

Open an issue or draft discussion before a large change, especially if it
touches any of the following:

- Cargo workspace layout, crate boundaries, public API, or MSRV.
- Dependencies, licenses, CI, or supply-chain configuration.
- Cryptography, protocols, hybrid combiners, key derivation, or randomness.
- State storage, key lifecycle/evolution, key custody, or secret handling.
- Temporal coordination, schedules, validity windows, or clock assumptions.
- Orchestration plans, sessions, compromise recovery, or migration/deprecation
  policy.
- Simulation, benchmarking, adversarial evaluation, or evidence claims.
- Policy postures, selection ordering, or defaults.

An ADR is required for architectural decisions, new dependencies, protocol
scope, and changes to security boundaries. See
[docs/adr/README.md](docs/adr/README.md).

## Development setup

Prerequisites:

- Rust 1.87 or newer (edition 2024). Stable is recommended. The MSRV was
  raised from 1.85 in
  [ADR-0013](docs/adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md).
- `rustfmt` and `clippy` components (`rustup component add rustfmt clippy`).
- `git`.

Third-party dependencies are currently confined to `pqc-pqc`: pinned
`ml-kem = 0.3.3`, `ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`,
`ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, and `zeroize = 1.9.2` plus
transitive crates in `Cargo.lock`. The first build fetches those crates;
builds are offline only after they are cached. The ML-DSA and classical
provider integrations did not change the Rust 1.87 MSRV.

Run the full local checks before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --all-features --locked
cargo test -p pqc-pqc --locked
cargo test --workspace --doc --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

# Run the runnable examples
cargo run -p pqc-sdk --example adaptive_selection --locked
cargo run -p pqc-sdk --example temporal_orchestration --locked
cargo run -p pqc-sdk --example orchestration_pipeline --locked
cargo run -p pqc-sdk --example orchestration_simulation --locked
cargo run -p pqc-sdk --example ml_kem_provider --locked
cargo run -p pqc-sdk --example ml_dsa_provider --locked
cargo run -p pqc-sdk --example classical_providers --locked
```

If `cargo-deny` is installed, also run:

```sh
cargo deny check
```

Verify the MSRV with the pinned dependency graph:

```sh
cargo +1.87.0 check --workspace --all-targets --all-features --locked
```

`[graph] all-features = true` is set in `deny.toml`; cargo-deny 0.22 rejects an
`--all-features` flag on `check`.

CI also runs on the minimum supported Rust version (`1.87.0`), multiple
operating systems, and `cargo-deny`. See
[.github/workflows/ci.yml](.github/workflows/ci.yml).

## Coding guidelines

- **Formatting:** `rustfmt` with the repository `rustfmt.toml`. Do not reformat
  unrelated code in the same change.
- **Linting:** workspace Clippy lints are enforced with `-D warnings`. New code
  should not add `#[allow(...)]` without a comment explaining why.
- **Unsafe:** `unsafe_code = "forbid"` applies to the workspace. Do not weaken
  it.
- **Docs:** public items need doc comments; crate-level docs should state the
  crate's scope and limits. Doc examples are tested.
- **Errors:** use explicit, typed errors. Do not panic on caller-controlled
  input in library code. Validate at construction boundaries.
- **Enums and structs:** prefer `#[non_exhaustive]` on public enums that may
  grow, and private fields with getters for value objects.
- **Determinism:** keep selection, planning, state, temporal evaluation, and
  simulation logic deterministic. Avoid clocks, RNG, I/O, and network access in
  those layers; pass time values in explicitly and never use time as entropy.
- **Boundaries:** keep metadata free of secrets, keep protocol/provider code
  out of policy and state crates, keep algorithm-specific provider code out of
  `pqc-core` and `pqc-engine`, and keep `pqc-sim`, `pqc-bench`, and
  `pqc-testkit` out of production dependency paths.
- **Secrets and test helpers:** use opaque, non-`Clone`, redacted, zeroizing
  types for secret material; never log or serialize secrets; never add
  production secret-key import/export casually; keep deterministic seed/input
  helpers behind non-default test-only features with explicit warnings.
- **Naming:** identifiers are lowercase ASCII slugs (`ml-kem-768`, not
  `ML-KEM-768`).

## Dependencies

Third-party dependencies are currently limited to pinned `ml-kem = 0.3.3`,
`ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`, `ed25519-dalek = 3.0.0`,
`getrandom = 0.4.4`, and `zeroize = 1.9.2` (plus transitive crates locked in
`Cargo.lock`, including the security-patched `ctutils = 0.4.9`,
`curve25519-dalek = 5.1.1`, and `ed25519-dalek = 3.0.0` with no advisory
ignores), declared only by `pqc-pqc` under
[ADR-0012](docs/adr/0012-ml-kem-provider-integration.md),
[ADR-0013](docs/adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
[ADR-0014](docs/adr/0014-ml-dsa-provider-integration.md), and
[ADR-0015](docs/adr/0015-classical-provider-integration.md).
If you believe another dependency is necessary:

1. Open a discussion first. Explain what cannot be done safely without it.
2. Write an ADR covering purpose, maintenance, license, advisory history, audit
   status, `unsafe` or FFI exposure, MSRV, platform support, randomness/secret
   handling, and alternatives.
3. Prefer crates that are maintained, widely reviewed, and permissively
   licensed. `deny.toml` currently allows MIT, Apache-2.0, BSD-2/3-Clause, ISC,
   Unicode-3.0, and Zlib; adding a license requires review.
4. Pin an explicit version; wildcard versions are denied by `deny.toml`.
5. Keep `pqc-core` dependency-free and keep algorithm-specific provider crates
   out of `pqc-engine`; revisit [ADR-0001](docs/adr/0001-workspace-and-crate-boundaries.md)
   and [ADR-0002](docs/adr/0002-core-independence-from-commercial-platform.md)
   before changing either boundary.
6. Never add a dependency that contacts a service, requires a license key, or
   gates core functionality.

## Security-sensitive changes

Changes to the following need extra care, tests, and a review note:

- Policy selection rules, posture filtering, ranking, or validation.
- Descriptor metadata invariants, provider contracts, or provider naming.
- Key lifecycle transitions, timestamps, state store behavior, temporal rules,
  key evolution, sessions, or recovery plans.
- Provider adapters, cryptographic libraries, protocol code, key custody,
  capability/availability declarations, or deterministic test-only helpers.
- Simulation, benchmarking, adversarial evaluation, or public evidence claims.
- Dependency, CI, release, or supply-chain configuration.

Expectations:

- Add tests for success, failure, and boundary cases.
- Update the threat model and security invariants when scope changes.
- Update or add an ADR for design decisions.
- Do not claim security properties that tests do not demonstrate.
- For protocol or cryptographic code, wait until the relevant roadmap gate and
  design review are complete.

## Testing

- Unit tests belong near the code; cross-crate behavior goes in `tests/`.
- Tests must be deterministic and must not depend on the network or real
  clocks. Temporal behavior is tested with explicit time inputs, including
  skew, rollback, and boundary cases where relevant. Known-answer and malformed
  input tests use fixed vectors or feature-gated deterministic helpers for
  ML-KEM, ML-DSA, X25519, and Ed25519; tests that exercise OS randomness must
  assert relationships only (for example, round-trip equality), never fixed
  secret values. Run `pqc-pqc` tests both with and without `--all-features` so
  the default non-deterministic paths and the non-default `test-vectors`
  helpers are both covered.
- Do not weaken or delete tests to make a change pass; explain why an
  expectation changed.
- Prefer table-driven cases for validation and transition matrices.
- Doc examples count as tests; run `cargo test --workspace --doc`.

## Pull requests

1. Fork the repository and create a focused branch.
2. Keep commits coherent. Suggested style: `area: short imperative summary`
   (for example `engine: reject deprecated descriptors`), but this is not
   strictly enforced.
3. Include a clear PR description: problem, approach, alternatives considered,
   tests run, and any security or compatibility notes.
4. Complete the checklist:

- [ ] Scope is focused and matches an issue or backlog item when possible.
- [ ] `cargo fmt --all -- --check` passes.
- [ ] Clippy passes with `-D warnings`.
- [ ] Unit, integration, and doc tests pass.
- [ ] Rustdoc builds with warnings denied.
- [ ] Public APIs have docs; docs state limitations honestly.
- [ ] No custom cryptography, no `unsafe`, no unnoted dependency.
- [ ] Threat model, invariants, ADRs, roadmap, and backlog updated if needed.
- [ ] No security overclaims added.

5. Be responsive to review. Reviewers should explain the reasoning behind
   requested changes; authors should ask when something is unclear.

## Documentation guidelines

- Every major document starts with a status and last-reviewed date.
- Use relative links for repository files.
- Distinguish current behavior from future plans with clear wording
  ("implemented", "not yet implemented", "proposed").
- Do not describe metadata declarations as verified facts, test results as
  assurance, or simulation/benchmark outputs as security evidence.
- Do not claim quantum resistance, post-quantum security, or a security level
  beyond recorded evidence and reviewed scope.
- When describing new crates or capabilities, label them as **proposed** until
  their design ADR and phase gate are complete.
- If you cite standards or research, give enough detail to locate the source
  and note when it should be re-checked.

## Reporting security issues

Do not open public issues, discussions, or pull requests for suspected
vulnerabilities. Follow [SECURITY.md](SECURITY.md).

## Releases and publishing

Only maintainers handle releases. Crates are marked `publish = false`; do not
publish packages or push release tags without an explicit project decision and
the release-readiness checks in
[docs/product-backlog.md](docs/product-backlog.md).
