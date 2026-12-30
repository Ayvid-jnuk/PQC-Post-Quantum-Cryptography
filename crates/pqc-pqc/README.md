# pqc-pqc

Provider boundary between PQC and vetted cryptographic libraries.

Despite its name, this crate is **not PQC-only**. It is the current provider
boundary and metadata catalog for all algorithm classes PQC intends to
integrate: classical symmetric and asymmetric algorithms, key derivation,
post-quantum algorithms, and approved hybrid constructions. Post-quantum
cryptography is a major capability within the project, not the whole project.

## Current scope

The initial foundation exposes only the `Provider` catalog trait plus explicit
`ProviderAvailability` and `ProviderDescriptor` metadata snapshots. It declares
algorithm metadata for any `AlgorithmClass` and contains **no cryptographic
primitives, key operations, or protocol operations**. Availability and
capabilities are declared metadata, not live health checks or security claims.

Operation-level traits, classical and PQC adapters, and contributor crates
will be added only after:

1. Provider candidates across classical and post-quantum categories are
   evaluated under the dependency policy.
2. A provider architecture and naming ADR decides whether this crate remains
   the single provider boundary or is renamed/split into a provider-neutral
   contract plus class-specific adapter crates (ADR-0009).
3. Approved protocol, orchestration, and session designs pass their review
   gates.
4. Test vectors, failure semantics, secret-handling, and temporal constraints
   are defined.

Candidate libraries and selection criteria are tracked in
[docs/references.md](../../docs/references.md),
[docs/adr/0003-no-custom-cryptography.md](../../docs/adr/0003-no-custom-cryptography.md),
and [docs/adr/0007-adaptive-cryptographic-orchestration-scope.md](../../docs/adr/0007-adaptive-cryptographic-orchestration-scope.md).
Listing a library is not an endorsement or adoption decision.

## Status

Pre-alpha engineering foundation. Not audited, not production-ready, and makes
no claim of quantum resistance or security.
