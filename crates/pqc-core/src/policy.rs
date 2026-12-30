use std::fmt;

use crate::AlgorithmClass;

/// The algorithm-class posture a policy applies to a request.
///
/// A posture constrains which algorithm classes may be selected and how they
/// are ranked. It is a configuration choice, not a security guarantee: the
/// strength of a selection still depends on the provider's implementations,
/// parameter choices, and the protocol in which they are used.
///
/// The exact selection and tie-breaking rules are part of the engine contract
/// and are documented in `docs/architecture.md` and covered by tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum PolicyPosture {
    /// Only [`AlgorithmClass::Classical`] algorithms may be selected.
    ClassicalOnly,
    /// Any class may be selected. Declared `Hybrid` metadata is ranked ahead of
    /// `PostQuantum`, which is ranked ahead of `Classical`. No hybrid
    /// construction is invented if no provider declares one.
    HybridPreferred,
    /// Any class may be selected. `PostQuantum` is ranked ahead of `Hybrid`,
    /// which is ranked ahead of `Classical`.
    PostQuantumPreferred,
    /// Only [`AlgorithmClass::PostQuantum`] algorithms may be selected.
    PostQuantumRequired,
    /// Only [`AlgorithmClass::Hybrid`] constructions may be selected.
    HybridRequired,
}

impl PolicyPosture {
    /// Returns whether `class` is permitted under this posture.
    ///
    /// # Examples
    ///
    /// ```
    /// use pqc_core::{AlgorithmClass, PolicyPosture};
    ///
    /// assert!(PolicyPosture::PostQuantumRequired.allows(AlgorithmClass::PostQuantum));
    /// assert!(!PolicyPosture::PostQuantumRequired.allows(AlgorithmClass::Classical));
    /// assert!(PolicyPosture::PostQuantumPreferred.allows(AlgorithmClass::Hybrid));
    /// assert!(PolicyPosture::HybridPreferred.allows(AlgorithmClass::Classical));
    /// ```
    pub const fn allows(self, class: AlgorithmClass) -> bool {
        match self {
            Self::ClassicalOnly => matches!(class, AlgorithmClass::Classical),
            Self::HybridPreferred | Self::PostQuantumPreferred => true,
            Self::PostQuantumRequired => matches!(class, AlgorithmClass::PostQuantum),
            Self::HybridRequired => matches!(class, AlgorithmClass::Hybrid),
        }
    }
}

impl fmt::Display for PolicyPosture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::ClassicalOnly => "classical-only",
            Self::HybridPreferred => "hybrid-preferred",
            Self::PostQuantumPreferred => "post-quantum-preferred",
            Self::PostQuantumRequired => "post-quantum-required",
            Self::HybridRequired => "hybrid-required",
        };
        f.write_str(name)
    }
}
