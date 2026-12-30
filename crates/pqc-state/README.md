# pqc-state

Metadata-only cryptographic key lifecycle state for PQC.

## Responsibilities

- Validated `KeyId` identifiers.
- Non-secret `KeyRecord` metadata and the `KeyStatus` lifecycle state machine.
- The `StateStore` persistence contract.
- `MemoryStateStore`, a deterministic in-memory reference store for tests and
  local prototypes.

## Position in the broader scope

`pqc-state` owns records and the storage contract for cryptographic state. It
does not own lifecycle policy: temporal coordination is proposed for
`pqc-time`, key-evolution and compromise propagation planning for
`pqc-lifecycle`, sessions for `pqc-session`, and secret handling for
`pqc-custody` ([ADR-0009](../../docs/adr/0009-proposed-component-additions.md)).
Those components do not exist yet.

Timestamps in records are caller-supplied Unix epoch seconds. The crate never
reads a clock; time is public scheduling input and never a source of secret
entropy ([ADR-0008](../../docs/adr/0008-temporal-coordination-as-public-input.md)).

## Security boundary

This crate does **not** store, accept, or destroy secret keys or key material.
Deleting a record removes metadata only and is not cryptographic erasure.
Durable storage, access control, transactions, key evolution, session
metadata, and key custody are future work.

## Status

Pre-alpha engineering foundation. The in-memory store is not durable or
hardened against local attackers. See
[ADR-0006](../../docs/adr/0006-state-crate-is-metadata-only.md).
