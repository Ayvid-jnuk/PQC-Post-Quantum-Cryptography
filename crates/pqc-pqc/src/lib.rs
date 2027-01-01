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
//! dependency policy in `docs/adr/0003-no-custom-cryptography.md`, the
//! ML-KEM provider decision in
//! `docs/adr/0012-ml-kem-provider-integration.md`, the ML-DSA provider
//! decision in `docs/adr/0014-ml-dsa-provider-integration.md`, and the
//! classical provider decision in
//! `docs/adr/0015-classical-provider-integration.md`.
//!
//! ## Current scope
//!
//! The [`Provider`] trait exposes non-secret catalog metadata, declared
//! availability, and declared per-algorithm operation capabilities. The
//! [`ml_kem`] module adds a vetted ML-KEM-768 adapter backed by `RustCrypto`
//! `ml-kem`, including key-pair generation, public-key import/export,
//! encapsulation, ciphertext validation, decapsulation, and typed errors. The
//! [`ml_dsa`] module adds a vetted ML-DSA-65 adapter backed by `RustCrypto`
//! `ml-dsa`, including signing-key generation, verifying-key import/export,
//! pure external signing and verification, and typed errors. The [`x25519`]
//! module adds a vetted X25519 adapter backed by `x25519-dalek`, including key
//! generation, public-key import/export, contributory shared-secret
//! derivation, and typed errors. The [`ed25519`] module adds a vetted Ed25519
//! adapter backed by `ed25519-dalek`, including key generation,
//! verifying-key import/export, pure signing, strict verification, and typed
//! errors. Key operation details remain isolated to their adapters; this crate
//! contains no protocol logic, session management, key combiners, or custom
//! cryptographic constructions.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. Not audited, not production-ready, and
//! makes no claim of quantum resistance or security beyond the underlying
//! provider library.

pub mod ed25519;
pub mod ml_dsa;
pub mod ml_kem;
mod provider;
pub mod x25519;

pub use provider::{
    AlgorithmOperationCapabilities, Provider, ProviderAvailability, ProviderDescriptor,
    ProviderOperation, ProviderOperations,
};
