//! # ACE PQC
//!
//! Provider boundary between ACE and vetted cryptographic implementations.
//!
//! Despite its historical name, this crate is **not PQC-only**. It is the
//! current provider boundary and catalog for all algorithm classes ACE intends
//! to integrate: classical symmetric and asymmetric algorithms, key derivation,
//! post-quantum algorithms, and approved hybrid constructions. Post-quantum
//! cryptography is a major capability within ACE, not the whole project.
//!
//! ACE does not implement cryptographic primitives. Future cryptographic
//! operations must be delegated to maintained, established libraries behind
//! this adapter boundary (or a provider-neutral successor accepted by ADR),
//! subject to the dependency policy in `docs/adr/0003-no-custom-cryptography.md`.
//!
//! ## Current scope
//!
//! This foundation exposes only a metadata catalog through the [`Provider`]
//! trait. It contains no primitives, no key operations, and no protocol logic.
//! Operation-level traits and classical/PQC adapters will be introduced only
//! after provider evaluation, the provider naming/architecture decision, and
//! the design gates described in the product backlog.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. Not audited, not production-ready, and
//! makes no claim of quantum resistance or security.

mod provider;

pub use provider::Provider;
