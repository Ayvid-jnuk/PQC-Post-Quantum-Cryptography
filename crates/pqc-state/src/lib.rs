//! # PQC State
//!
//! Metadata-only cryptographic key lifecycle state for PQC.
//!
//! This crate defines [`KeyId`], [`KeyRecord`], [`KeyStatus`], the [`StateStore`]
//! trait, and a deterministic in-memory reference store.
//!
//! In PQC's broader scope, this crate owns metadata records and the storage
//! contract. Temporal evaluation, key-evolution and compromise planning,
//! session lifecycle, and secret custody are proposed as separate components
//! (`pqc-time`, `pqc-lifecycle`, `pqc-session`, `pqc-custody`) in
//! `docs/adr/0009`; none of them exists yet.
//!
//! ## Security boundary
//!
//! `pqc-state` is intentionally limited to non-secret metadata: identifiers,
//! algorithm labels, lifecycle status, and caller-supplied timestamps. It does
//! **not** define, accept, persist, or destroy secret keys or key material.
//! Deleting a record removes metadata only and must never be described as
//! cryptographic erasure.
//!
//! The crate never reads a clock. Timestamps are public scheduling data supplied
//! by the caller, never a source of secret entropy (`docs/adr/0008`).
//!
//! Secret handling and key custody require a separate design and are tracked in
//! the product backlog. See `docs/security-invariants.md` and
//! `docs/adr/0006-state-crate-is-metadata-only.md`.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. The in-memory store is a reference
//! implementation for tests and local prototypes, not a durable or secure
//! database.

mod error;
mod key;
mod store;

pub use error::StateError;
pub use key::{KeyId, KeyRecord, KeyStatus};
pub use store::{MemoryStateStore, StateStore};
