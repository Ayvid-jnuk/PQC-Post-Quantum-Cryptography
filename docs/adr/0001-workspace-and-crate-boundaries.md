# ADR-0001: Workspace and crate boundaries

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (initial baseline)

## Context

PQC needs to separate pure domain logic, cryptographic provider boundaries, key
metadata state, orchestration, public API, simulation, and test support. A
single crate would make it difficult to enforce that the core remains
dependency-free and free of cryptographic or I/O concerns. Too many fine-grained
crates would add coordination overhead and unstable APIs before the domain is
understood.

## Decision

Use a Rust workspace with seven crates and a one-way dependency graph:

- `pqc-core`: pure domain vocabulary; **no dependencies**; no I/O, network,
  clock, randomness, or commercial SDKs.
- `pqc-pqc`: provider catalog boundary; depends on `pqc-core`. All future
  third-party cryptographic libraries live behind this crate.
- `pqc-state`: metadata-only key lifecycle state and store contract; depends on
  `pqc-core`.
- `pqc-engine`: policy evaluation and deterministic selection; depends on
  `pqc-core`, `pqc-pqc`, and `pqc-state`.
- `pqc-sdk`: facade and prelude; depends on core, pqc, state, and engine; adds
  no behavior.
- `pqc-sim`: deterministic scenario runner; depends on `pqc-core`, `pqc-pqc`,
  and `pqc-engine`.
- `pqc-testkit`: deterministic fixtures and a fake provider; depends on
  `pqc-core` and `pqc-pqc`; never part of production paths.

Rules:

1. Dependencies point toward `pqc-core`; lower layers never depend on
   `pqc-engine` or `pqc-sdk`.
2. `pqc-core` stays third-party-dependency free; CI verifies its normal
   dependency tree has one entry.
3. Cryptographic operations, when they exist, only appear behind `pqc-pqc`.
4. `pqc-state` never stores secret material.
5. `pqc-sdk` contains no independent logic.
6. Workspace version starts at `0.1.0` with `publish = false`.

## Consequences

### Positive

- Clear review boundaries: adding a cryptographic dependency to `pqc-core` is
  visibly wrong.
- `pqc-core` can be audited and tested quickly.
- Application code can depend on `pqc-sdk` without reaching into internals.
- Simulation and test support are isolated from production code.

### Negative / trade-offs

- More crates to version and document; workspace-wide refactors touch multiple
  manifests.
- Some helper functionality may be duplicated or moved when boundaries become
  clearer.
- `pqc-sdk` re-exports several crates, so its SemVer surface is broad.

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
to split, for example `pqc-provider-rustcrypto` as a separate adapter crate.
