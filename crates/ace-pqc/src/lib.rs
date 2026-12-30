//! # ACE PQC
//!
//! Boundary between ACE and vetted cryptographic implementations.
//!
//! ACE does not implement cryptographic primitives. Future cryptographic
//! operations must be delegated to maintained, established libraries behind
//! this crate's adapter boundary, subject to the dependency policy in
//! `docs/adr/0003-no-custom-cryptography.md`.
//!
//! ## Current scope
//!
//! This initial foundation exposes only a metadata catalog through the
//! [`Provider`] trait. It contains no primitives, no key operations, and no
//! protocol logic. Operation-level traits will be introduced only after the
//! protocol design and provider evaluation work described in the product
//! backlog.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. Not audited and not production-ready.

mod provider;

pub use provider::Provider;
