# ADR-0006: State crate is metadata-only

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (initial baseline)

## Context

Key lifecycle management needs some state: which key identifiers exist, which
algorithm label they use, whether they are pending, active, retired,
compromised, or destroyed, and when they were created or expire. Mixing secret
keys into the same storage layer would expand the attack surface, complicate
auditing, and create accidental secret persistence. Key custody (OS keystores,
HSMs, encrypted storage, zeroization) is a specialized problem that has not
been designed yet.

## Decision

1. `pqc-state` stores **non-secret metadata only**: `KeyId`, algorithm
   identifier, `KeyStatus`, creation time, and optional expiry.
2. No field, method, error, or serialization in `pqc-state` accepts or returns
   secret keys, seeds, shared secrets, or private key material.
3. Timestamps are caller-supplied Unix epoch seconds. `pqc-state` never reads a
   clock.
4. Lifecycle transitions follow the documented `KeyStatus` state machine;
   `algorithm` and `created_at_epoch_secs` are immutable after insertion.
   Updates are validated by stores.
5. `MemoryStateStore` is a deterministic reference store for tests and local
   prototypes. It is not durable, concurrent, access-controlled, or encrypted.
6. Deleting a record removes metadata only. It is not key destruction and
   provides no cryptographic erasure guarantee.
7. Future durable stores and key-custody interfaces are separate designs
   (Phase 4). Custody may expose opaque handles to the engine, but secrets must
   never be written into `KeyRecord` or `StateStore`.

## Consequences

### Positive

- The state layer is easy to reason about and cannot leak key material it never
  holds.
- Storage and custody concerns can be reviewed independently.
- Missing features are explicit rather than hidden behind a "secure" store.

### Negative / trade-offs

- Early users must manage key custody themselves; the foundation cannot store
  usable keys.
- Metadata can still be operationally sensitive (identifiers, algorithms,
  lifecycle), so production storage still needs access controls.
- Lifecycle transitions are not atomic across future custody and metadata
  stores; coordination is deferred.

## Alternatives considered

- **Store encrypted private keys in `pqc-state`.** Rejected: requires a key
  custody design, adds plaintext-secret handling, and blurs responsibilities.
- **No state at all yet.** Rejected: metadata lifecycle rules are needed to
  shape policy and protocol boundaries, and a tiny reference store is low risk.
- **Wrap an existing KMS type directly.** Rejected: vendor coupling and no
  design review yet.

## Follow-up

Phase 4 tracks durable storage (PB-401, PB-402), custody boundary (PB-403),
metadata sensitivity (PB-404), and rotation/retirement workflows (PB-405).
