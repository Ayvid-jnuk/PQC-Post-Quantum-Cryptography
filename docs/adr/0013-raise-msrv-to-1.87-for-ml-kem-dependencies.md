# ADR-0013: Raise MSRV to Rust 1.87 for security-patched ML-KEM dependencies

- **Status:** Accepted
- **Date:** 2026-12-31
- **Deciders:** PQC maintainers (Sprint 2 ML-KEM provider slice)
- **Related:** [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0012](0012-ml-kem-provider-integration.md)

## Context

[ADR-0012](0012-ml-kem-provider-integration.md) selected
`ml-kem = 0.3.3` and `zeroize = 1.9.2` behind `pqc-pqc::ml_kem`, preferring to
preserve the workspace's Rust 1.85 MSRV where possible. Both direct crates
declare Rust 1.85 support. After the full dependency graph was locked, the
local `cargo-deny check` (cargo-deny 0.22.3) reported:

- `RUSTSEC-2026-0385` in `ctutils` 0.4.2, a transitive dependency reached
  through `hybrid-array`, which `ml-kem` enables with its `ctutils` feature.
- The advisory covers non-constant-time mask generation (`u8` through `u128`)
  and `u128` comparisons on 32-bit targets, both reachable in a
  cryptography-adjacent constant-time utility.
- The advisory requires `ctutils >= 0.4.4`. Every reviewed fixed release
  (`0.4.4` through `0.4.9`) declares `rust-version = "1.87"`, while the
  previously locked `ctutils 0.4.2` was the last release resolved for Rust
  1.85 by Cargo.

Keeping Rust 1.85 would therefore require either knowingly shipping the
vulnerable transitive version, ignoring the advisory (contrary to
`deny.toml` and the project's supply-chain invariants), or patching/forking a
constant-time crate (contrary to [ADR-0003](0003-no-custom-cryptography.md)).
The ML-KEM-768 adapter's own code did not need a breaking API change; the
constraint is the transitive constant-time dependency's MSRV.

## Decision

Raise the workspace MSRV from Rust 1.85 to **Rust 1.87**:

1. Set `[workspace.package] rust-version = "1.87"` in the root `Cargo.toml`;
   all workspace crates inherit it.
2. Update the `Cargo.lock` entry for `ctutils` from `0.4.2` to `0.4.9` (the
   latest Rust 1.87-compatible fixed release) without changing the direct
   `ml-kem = "=0.3.3"` or `zeroize = "=1.9.2"` pins.
3. Update the CI MSRV job and developer documentation to use Rust 1.87.0.
4. Keep the dependency boundary unchanged: third-party crates remain confined
   to `pqc-pqc`, and `pqc-core` remains dependency-free.

## Consequences

### Positive

- The locked dependency graph is clean under `cargo-deny check`
  (`advisories ok, bans ok, licenses ok, sources ok`) with no advisory ignore
  entry added.
- The main cryptographic dependency remains the reviewed pinned
  `ml-kem = 0.3.3`; the workspace continues to compile and test on a declared
  MSRV.
- The MSRV exception and its security rationale are explicit rather than
  implicit in an unlocked transitive update.

### Negative / trade-offs

- Contributors and CI now need Rust 1.87 or newer. The minimum supported
  compiler rises by two minor releases.
- A future `cargo-deny` advisory, or an upstream MSRV change in a provider's
  transitive dependency, may require another explicit MSRV ADR.
- Passing advisory checks does not establish that the dependencies are
  vulnerability-free, audited, or suitable for production; advisory coverage
  is point-in-time and limited to databases `cargo-deny` queries.

## Verification

- `cargo deny check` passes with the locked graph (only license-allowance
  warnings for currently unused entries; no failures).
- `cargo +1.87.0 check --workspace --all-targets --all-features --locked`
  passes.
- Formatting, Clippy, workspace tests (default and `test-vectors`), doc tests,
  rustdoc, and examples pass on the stable toolchain; `pqc-core` remains
  dependency-free and `pqc-engine` has no ML-KEM-specific dependency or code.
- No dependency is ignored in `deny.toml`; no push, deploy, or publish is
  performed as part of this decision.

## Alternatives considered

- **Keep Rust 1.85 by retaining `ctutils 0.4.2` and ignoring the advisory.**
  Rejected: knowingly shipping a dependency with a constant-time advisory in
  a cryptographic path undermines the supply-chain policy and the project's
  honesty about review.
- **Patch or vendor `ctutils` locally to compile on Rust 1.85.** Rejected:
  maintaining a fork of a constant-time utility is custom cryptography
  maintenance and would require its own review and security evidence.
- **Switch providers instead of raising MSRV.** Rejected for this slice:
  `libcrux-ml-kem 0.0.13` already required Rust 1.88 and had not been
  evaluated here, while newer `ml-kem` releases also require a higher MSRV.
  Changing providers would not preserve 1.85 and would reopen the provider
  evaluation.
- **Upgrade `ml-kem` to the latest release at the same time.** Deferred:
  the advisory fix is in the transitive `ctutils` crate and does not require
  changing the pinned provider version; a separate dependency review should
  evaluate newer `ml-kem` releases and their MSRV/features.
