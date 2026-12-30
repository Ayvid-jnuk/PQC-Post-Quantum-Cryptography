# ADR-0001: Workspace and crate boundaries

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** ACE maintainers (initial baseline)

## Context

ACE needs to separate pure domain logic, cryptographic provider boundaries, key
metadata state, orchestration, public API, simulation, and test support. A
single crate would make it difficult to enforce that the core remains
dependency-free and free of cryptographic or I/O concerns. Too many fine-grained
crates would add coordination overhead and unstable APIs before the domain is
understood.

## Decision

Use a Rust workspace with seven crates and a one-way dependency graph:

- `ace-core`: pure domain vocabulary; **no dependencies**; no I/O, network,
  clock, randomness, or commercial SDKs.
- `ace-pqc`: provider catalog boundary; depends on `ace-core`. All future
  third-party cryptographic libraries live behind this crate.
- `ace-state`: metadata-only key lifecycle state and store contract; depends on
  `ace-core`.
- `ace-engine`: policy evaluation and deterministic selection; depends on
  `ace-core`, `ace-pqc`, and `ace-state`.
- `ace-sdk`: facade and prelude; depends on core, pqc, state, and engine; adds
  no behavior.
- `ace-sim`: deterministic scenario runner; depends on `ace-core`, `ace-pqc`,
  and `ace-engine`.
- `ace-testkit`: deterministic fixtures and a fake provider; depends on
  `ace-core` and `ace-pqc`; never part of production paths.

Rules:

1. Dependencies point toward `ace-core`; lower layers never depend on
   `ace-engine` or `ace-sdk`.
2. `ace-core` stays third-party-dependency free; CI verifies its normal
   dependency tree has one entry.
3. Cryptographic operations, when they exist, only appear behind `ace-pqc`.
4. `ace-state` never stores secret material.
5. `ace-sdk` contains no independent logic.
6. Workspace version starts at `0.1.0` with `publish = false`.

## Consequences

### Positive

- Clear review boundaries: adding a cryptographic dependency to `ace-core` is
  visibly wrong.
- `ace-core` can be audited and tested quickly.
- Application code can depend on `ace-sdk` without reaching into internals.
- Simulation and test support are isolated from production code.

### Negative / trade-offs

- More crates to version and document; workspace-wide refactors touch multiple
  manifests.
- Some helper functionality may be duplicated or moved when boundaries become
  clearer.
- `ace-sdk` re-exports several crates, so its SemVer surface is broad.

## Alternatives considered

- **Single crate with modules.** Simpler at first, but weaker enforcement of
  dependency and secret-handling boundaries, and harder to keep the core
  dependency-free.
- **Two or three crates (core + app).** Less overhead, but would mix provider,
  state, simulation, and engine concerns early.
- **Separate repositories per crate.** Too heavy for a pre-alpha project and
  would slow coordinated design.

## Follow-up

Revisit crate count and names after Phase 2 (protocol design) if a layer needs
to split, for example `ace-provider-rustcrypto` as a separate adapter crate.
