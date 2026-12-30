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
//! This crate currently re-exports the stable-to-be surface of `pqc-core`,
//! `pqc-pqc`, `pqc-state`, `pqc-engine`, and `pqc-time`. It contains no
//! cryptographic operations and adds no behavior of its own. Proposed future
//! components are not exposed yet.
//!
//! The API is pre-1.0 and may change between minor releases. It is provided as
//! an engineering foundation: it selects algorithm metadata according to a
//! caller-supplied policy and explicit temporal coordination inputs, and does
//! not encrypt, sign, negotiate, manage sessions, or protect data.
//!
//! See the `adaptive_selection`, `temporal_orchestration`,
//! `orchestration_pipeline`, and `orchestration_simulation` examples in this
//! crate for runnable overviews.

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
pub use pqc_pqc::{Provider, ProviderAvailability, ProviderDescriptor};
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
        AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
        ClockPolicy, CryptographicRequest, DataClassification, Duration, Engine, EngineError,
        Epoch, EpochId, EpochSchedule, ExecutionPlan, KeyId, KeyRecord, KeyStatus,
        MemoryStateStore, OrchestrationError, Orchestrator, Policy, PolicyDecision, PolicyPosture,
        Provider, ProviderAvailability, ProviderDescriptor, RejectionReason, RetentionHorizon,
        SecurityCategory, SecurityContext, SecurityRequirements, Selection, StateError, StateStore,
        SupportedCapabilities, TemporalContext, TemporalCoordinator, TemporalError, TemporalPolicy,
        TemporalRequest, Timestamp, ValidityWindow, WindowState,
    };
}
