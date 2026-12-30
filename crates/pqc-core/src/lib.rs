//! # PQC Core
//!
//! Dependency-free domain vocabulary for PQC — Post-Quantum Cryptography.
//!
//! PQC's scope is adaptive cryptographic orchestration across classical and
//! post-quantum cryptography, with state and key evolution, temporal
//! coordination, algorithm agility and security policy, session lifecycle and
//! compromise recovery, and simulation/benchmarking/adversarial evaluation.
//! Post-quantum algorithms are represented alongside classical ones; they are
//! not the crate's organizing purpose.
//!
//! This crate currently defines identifiers, algorithm metadata, security
//! context, policy postures, and the caller-facing cryptographic request
//! vocabulary. Future additive vocabulary for time, sessions, multi-step
//! orchestration plans, and key evolution is proposed in `docs/adr/0009`.
//! The crate deliberately contains no cryptographic operations, no I/O, no
//! randomness, no clock access, no temporal evaluation, no secret material,
//! and no third-party dependencies. Time is public scheduling input, never a
//! source of secret entropy.
//!
//! ## Status
//!
//! PQC is an early engineering foundation. Nothing in this crate implements or
//! claims a secure cryptographic protocol, and metadata supplied by callers is
//! not independently verified.

mod algorithm;
mod context;
mod error;
mod policy;
mod request;

pub use algorithm::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    SecurityCategory,
};
pub use context::{DataClassification, RetentionHorizon, SecurityContext};
pub use error::CoreError;
pub use policy::PolicyPosture;
pub use request::{CryptographicRequest, SecurityRequirements, SupportedCapabilities};
