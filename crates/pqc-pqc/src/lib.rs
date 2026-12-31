//! # PQC Provider
//!
//! Provider boundary between PQC and vetted cryptographic implementations.
//!
//! Despite its name, this crate is **not PQC-only**. It is the current
//! provider boundary and catalog for all algorithm classes PQC intends to
//! integrate: classical symmetric and asymmetric algorithms, key derivation,
//! post-quantum algorithms, and approved hybrid constructions. Post-quantum
//! cryptography is a major capability within the project, not the whole
//! project.
//!
//! PQC does not implement cryptographic primitives. Cryptographic operations
//! are delegated to maintained, established libraries behind this adapter
//! boundary (or a provider-neutral successor accepted by ADR), subject to the
//! dependency policy in `docs/adr/0003-no-custom-cryptography.md` and the
//! ML-KEM provider decision in `docs/adr/0012-ml-kem-provider-integration.md`.
//!
//! ## Current scope
//!
//! The [`Provider`] trait exposes non-secret catalog metadata, declared
//! availability, and declared per-algorithm operation capabilities. The
//! [`ml_kem`] module adds a vetted ML-KEM-768 adapter backed by `RustCrypto`
//! `ml-kem`, including key-pair generation, public-key import/export,
//! encapsulation, ciphertext validation, decapsulation, and typed errors.
//! Key operation details remain isolated to the adapter; this crate contains
//! no protocol logic, session management, or custom cryptographic
//! constructions.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. Not audited, not production-ready, and
//! makes no claim of quantum resistance or security beyond the underlying
//! provider library.

pub mod ml_kem;
mod provider;

pub use provider::{
    AlgorithmOperationCapabilities, Provider, ProviderAvailability, ProviderDescriptor,
    ProviderOperation, ProviderOperations,
};
