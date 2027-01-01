//! # PQC SDK
//!
//! Public facade for PQC — Post-Quantum Cryptography.
//!
//! PQC's broader scope is adaptive cryptographic orchestration across
//! classical and post-quantum cryptography, including state and key evolution,
//! temporal coordination, algorithm agility and security policy, session
//! lifecycle and compromise recovery, and simulation, benchmarking, and
//! adversarial evaluation.
//!
//! This crate re-exports the stable-to-be surface of `pqc-core`, `pqc-pqc`,
//! `pqc-state`, `pqc-engine`, and `pqc-time`. It adds no behavior of its own.
//! The `pqc-pqc` facade includes the vetted ML-KEM-768, ML-DSA-65, X25519, and
//! Ed25519 provider adapters; the engine and simulator still perform metadata
//! planning only and never execute cryptographic operations themselves.
//! Proposed future components are not exposed yet.
//!
//! The API is pre-1.0 and may change between minor releases. It is provided as
//! an engineering foundation: it selects algorithm metadata according to a
//! caller-supplied policy and explicit temporal coordination inputs, and does
//! not implement communication protocols, authenticate peers, manage sessions,
//! or protect data by itself. Direct provider use is pre-alpha, unaudited, and
//! not production-ready.
//!
//! See the `adaptive_selection`, `temporal_orchestration`,
//! `orchestration_pipeline`, `orchestration_simulation`, `ml_kem_provider`,
//! `ml_dsa_provider`, and `classical_providers` examples in this crate for
//! runnable overviews.

pub use pqc_core as core;
pub use pqc_engine as engine;
pub use pqc_pqc as pqc;
pub use pqc_state as state;
pub use pqc_time as time;

pub use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus, CoreError,
    CryptographicRequest, DataClassification, PolicyPosture, RetentionHorizon, SecurityCategory,
    SecurityContext, SecurityRequirements, SupportedCapabilities,
};
pub use pqc_engine::{
    Engine, EngineError, ExecutionPlan, OrchestrationError, Orchestrator, Policy, PolicyDecision,
    RejectionReason, Selection, TemporalPolicy,
};
pub use pqc_pqc::ed25519::{
    self, Ed25519Error, Ed25519KeyPair, Ed25519Provider, Ed25519Signature, Ed25519SigningKey,
    Ed25519VerifyingKey,
};
pub use pqc_pqc::ml_dsa::{
    self, MlDsa65Error, MlDsa65KeyPair, MlDsa65Provider, MlDsa65Signature, MlDsa65SigningKey,
    MlDsa65VerifyingKey,
};
pub use pqc_pqc::ml_kem::{
    self, MlKem768Ciphertext, MlKem768DecapsulationKey, MlKem768Encapsulation,
    MlKem768EncapsulationKey, MlKem768Error, MlKem768KeyPair, MlKem768Provider,
    MlKem768SharedSecret,
};
pub use pqc_pqc::x25519::{
    self, X25519Error, X25519KeyPair, X25519Provider, X25519PublicKey, X25519SecretKey,
    X25519SharedSecret,
};
pub use pqc_pqc::{
    AlgorithmOperationCapabilities, Provider, ProviderAvailability, ProviderDescriptor,
    ProviderOperation, ProviderOperations,
};
pub use pqc_state::{KeyId, KeyRecord, KeyStatus, MemoryStateStore, StateError, StateStore};
pub use pqc_time::{
    ClockPolicy, Duration, Epoch, EpochId, EpochSchedule, TemporalContext, TemporalCoordinator,
    TemporalError, TemporalRequest, Timestamp, ValidityWindow, WindowState,
};

/// Common imports for applications using PQC.
///
/// ```
/// use pqc_sdk::prelude::*;
///
/// let context = SecurityContext::new(
///     DataClassification::Internal,
///     RetentionHorizon::LongTerm,
/// );
/// assert_eq!(context.retention(), RetentionHorizon::LongTerm);
/// assert!(PolicyPosture::HybridRequired.allows(AlgorithmClass::Hybrid));
/// ```
pub mod prelude {
    pub use crate::{
        AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId,
        AlgorithmOperationCapabilities, AlgorithmStatus, ClockPolicy, CryptographicRequest,
        DataClassification, Duration, Ed25519Error, Ed25519KeyPair, Ed25519Provider,
        Ed25519Signature, Ed25519SigningKey, Ed25519VerifyingKey, Engine, EngineError, Epoch,
        EpochId, EpochSchedule, ExecutionPlan, KeyId, KeyRecord, KeyStatus, MemoryStateStore,
        MlDsa65Error, MlDsa65KeyPair, MlDsa65Provider, MlDsa65Signature, MlDsa65SigningKey,
        MlDsa65VerifyingKey, MlKem768Ciphertext, MlKem768DecapsulationKey, MlKem768Encapsulation,
        MlKem768EncapsulationKey, MlKem768Error, MlKem768KeyPair, MlKem768Provider,
        MlKem768SharedSecret, OrchestrationError, Orchestrator, Policy, PolicyDecision,
        PolicyPosture, Provider, ProviderAvailability, ProviderDescriptor, ProviderOperation,
        ProviderOperations, RejectionReason, RetentionHorizon, SecurityCategory, SecurityContext,
        SecurityRequirements, Selection, StateError, StateStore, SupportedCapabilities,
        TemporalContext, TemporalCoordinator, TemporalError, TemporalPolicy, TemporalRequest,
        Timestamp, ValidityWindow, WindowState, X25519Error, X25519KeyPair, X25519Provider,
        X25519PublicKey, X25519SecretKey, X25519SharedSecret,
    };
}
