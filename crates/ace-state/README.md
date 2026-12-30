# ace-state

Metadata-only key lifecycle state for ACE.

## Responsibilities

- Validated `KeyId` identifiers.
- Non-secret `KeyRecord` metadata and the `KeyStatus` lifecycle state machine.
- The `StateStore` persistence contract.
- `MemoryStateStore`, a deterministic in-memory reference store for tests and
  local prototypes.

## Security boundary

This crate does **not** store, accept, or destroy secret keys or key material.
Deleting a record removes metadata only and is not cryptographic erasure.
Durable storage, access control, transactions, and key custody are future work.

## Status

Pre-alpha engineering foundation. The in-memory store is not durable or
hardened against local attackers. See
[ADR-0006](../../docs/adr/0006-state-crate-is-metadata-only.md).
