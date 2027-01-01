# ADR-0003: No custom cryptography; vetted providers only

- **Status:** Accepted (amended by [ADR-0012](0012-ml-kem-provider-integration.md),
  [ADR-0014](0014-ml-dsa-provider-integration.md), and
  [ADR-0015](0015-classical-provider-integration.md))
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (initial baseline)

> **Amendment (2026-12-31):** ADR-0012 adopts pinned `ml-kem = 0.3.3` and
> `zeroize = 1.9.2` exclusively behind the `pqc-pqc::ml_kem` provider adapter.
> Statements below that the workspace has no third-party dependencies describe
> the original baseline; the no-custom-cryptography, no-invented-construction,
> and no-`unsafe` rules remain in force. `pqc-core` remains dependency-free.
>
> **Amendment (2027-01-01):** ADR-0014 adds pinned `ml-dsa = 0.1.3` exclusively
> behind the `pqc-pqc::ml_dsa` adapter, without changing the MSRV or moving
> provider dependencies out of `pqc-pqc`.
>
> **Amendment (2027-01-01):** ADR-0015 adds pinned `x25519-dalek = 3.0.0`,
> `ed25519-dalek = 3.0.0`, and `getrandom = 0.4.4` exclusively behind the
> `pqc-pqc::x25519` and `pqc-pqc::ed25519` adapters, without changing the MSRV.
> ADR-0016 records X-Wing research only and adopts no hybrid construction.

## Context

PQC exists to orchestrate cryptographic policy, state, time, and operations
across classical and post-quantum providers, not to design or implement
primitives. Implementing lattice arithmetic, constant-time code, key
derivation, random number generation, or novel combiners in this project would
create unacceptable risk and duplicate the work of specialist libraries.
At the same time, "use a library" is not a complete policy: libraries vary in
maintenance, audit status, `unsafe` usage, secret handling, licenses, and
failure semantics.

## Decision

1. **No custom primitives.** PQC will not implement its own public-key
   algorithms, symmetric primitives, hash functions, KDFs, MACs, AEADs, RNGs,
   constant-time comparison primitives, or related low-level cryptography.
2. **No invented constructions.** Hybrid combiners, key schedules, transcript
   bindings, and protocol constructions must follow published standards or
   reviewed designs and must be specified and reviewed before implementation.
   PQC will not invent novel cryptography.
3. **Vetted adapters only.** All future primitive operations must be delegated
   to maintained, established libraries behind `pqc-pqc` adapters. Selection
   becomes an ADR after evaluating the checklist in
   [references.md](../references.md).
4. **Dependency discipline.** The initial foundation had zero third-party
   dependencies. Under the ADR-0012, ADR-0014, and ADR-0015 amendments, only
   pinned `ml-kem = 0.3.3`, `ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`,
   `ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, and `zeroize = 1.9.2` (plus
   their locked transitive crates) are approved, confined to `pqc-pqc`.
   Availability of a
   crate is not adoption; adoption requires an ADR, license review,
   `cargo-deny` pass, license allowlist update, and maintenance/audit
   evaluation.
5. **No `unsafe` in PQC code.** The workspace forbids `unsafe`. Native/FFI
   providers may only be used through well-reviewed wrappers, with the FFI and
   build surface assessed explicitly.
6. **Tests are not assurance.** Standard known-answer vectors, negative tests,
   and fuzzing are required but do not prove security. The project must not
   describe passing tests as audit or approval.

## Consequences

### Positive

- PQC stays focused on policy, orchestration, and integration.
- The risk of introducing new cryptographic flaws is reduced, though not
  eliminated: protocol logic and library misuse remain risks.
- Dependencies are introduced deliberately, with a documented rationale.

### Negative / trade-offs

- PQC is limited by provider APIs, MSRV, platform support, and performance.
- Provider gaps may force changes to adapter design or scope.
- PQC inherits the maintenance and security posture of chosen providers; if a
  provider is unmaintained or flawed, migration work is required.
- Beyond the direct ML-KEM-768, ML-DSA-65, X25519, and Ed25519 provider
  adapters added under ADR-0012, ADR-0014, and ADR-0015, no protocol,
  orchestration execution, custody, hybrid combiner/KDF, or broader
  cryptographic functionality exists; those remain gated by later phases and
  review.

## Alternatives considered

- **Implement primitives in-house for control and performance.** Rejected:
  unacceptable risk and effort; violates project principles.
- **Bind directly to a single C library.** Rejected: FFI/`unsafe` and
  single-vendor coupling; may be evaluated later behind a reviewed adapter.
- **Use any crate marked "PQC" without evaluation.** Rejected: availability is
  not assurance.

## Follow-up

Phase 1 evaluates providers (PB-101–PB-104). Before any future primitive is
used, check the current audit status and maintenance of the specific version,
not just the organization name.
