//! # ACE SDK
//!
//! Public facade for the Adaptive Cryptographic Engine (ACE).
//!
//! ACE's broader scope is adaptive cryptographic orchestration across
//! classical and post-quantum cryptography, including state and key evolution,
//! temporal coordination, algorithm agility and security policy, session
//! lifecycle and compromise recovery, and simulation, benchmarking, and
//! adversarial evaluation.
//!
//! This crate currently re-exports the stable-to-be surface of `ace-core`,
//! `ace-pqc`, `ace-state`, `ace-engine`, and `ace-time`. It contains no
//! cryptographic operations and adds no behavior of its own. Proposed future
//! components are not exposed yet.
//!
//! The API is pre-1.0 and may change between minor releases. It is provided as
//! an engineering foundation: it selects algorithm metadata according to a
//! caller-supplied policy and explicit temporal coordination inputs, and does
//! not encrypt, sign, negotiate, manage sessions, or protect data.
//!
//! See the `adaptive_selection` and `temporal_orchestration` examples in this
//! crate for runnable overviews.

pub use ace_core as core;
pub use ace_engine as engine;
pub use ace_pqc as pqc;
pub use ace_state as state;
pub use ace_time as time;

pub use ace_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus, CoreError,
    DataClassification, PolicyPosture, RetentionHorizon, SecurityCategory, SecurityContext,
};
pub use ace_engine::{Engine, EngineError, Policy, Selection, TemporalPolicy};
pub use ace_pqc::Provider;
pub use ace_state::{KeyId, KeyRecord, KeyStatus, MemoryStateStore, StateError, StateStore};
pub use ace_time::{
    ClockPolicy, Duration, Epoch, EpochId, EpochSchedule, TemporalContext, TemporalCoordinator,
    TemporalError, TemporalRequest, Timestamp, ValidityWindow, WindowState,
};

/// Common imports for applications using ACE.
///
/// ```
/// use ace_sdk::prelude::*;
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
        ClockPolicy, DataClassification, Duration, Engine, EngineError, Epoch, EpochId,
        EpochSchedule, KeyId, KeyRecord, KeyStatus, MemoryStateStore, Policy, PolicyPosture,
        Provider, RetentionHorizon, SecurityCategory, SecurityContext, Selection, StateError,
        StateStore, TemporalContext, TemporalCoordinator, TemporalError, TemporalPolicy,
        TemporalRequest, Timestamp, ValidityWindow, WindowState,
    };
}
