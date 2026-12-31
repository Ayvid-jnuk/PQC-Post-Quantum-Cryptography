use std::fmt;

use pqc_core::{AlgorithmFamily, PolicyPosture};

/// Errors returned by engine operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EngineError {
    /// No declared, `Active` algorithm in the provider catalog matched the
    /// requested family and the policy posture.
    NoEligibleAlgorithm {
        /// The requested algorithm family.
        family: AlgorithmFamily,
        /// The posture produced by the policy.
        posture: PolicyPosture,
    },
    /// The provider declared itself unavailable; no algorithm from its catalog
    /// may be selected.
    ProviderUnavailable {
        /// The unavailable provider identifier.
        provider_id: String,
    },
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoEligibleAlgorithm { family, posture } => {
                write!(
                    f,
                    "no active {family} algorithm satisfies posture {posture}"
                )
            }
            Self::ProviderUnavailable { provider_id } => {
                write!(f, "provider `{provider_id}` is unavailable")
            }
        }
    }
}

impl std::error::Error for EngineError {}
