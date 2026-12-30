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
        }
    }
}

impl std::error::Error for EngineError {}
