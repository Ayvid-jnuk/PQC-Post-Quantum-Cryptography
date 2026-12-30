/// Sensitivity of the data or operation being protected.
///
/// The classification is supplied by the caller. PQC does not infer it and does
/// not enforce data-handling policy outside its own selection logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum DataClassification {
    /// Public data with no confidentiality requirement.
    Public,
    /// Internal data not intended for public release.
    Internal,
    /// Confidential data whose disclosure would be damaging.
    Confidential,
    /// Restricted data whose disclosure would be severely damaging.
    Restricted,
}

/// How long protected data or keying material must remain protected.
///
/// Retention is a caller-provided planning input. It is not derived from a
/// clock, and PQC does not enforce retention or deletion schedules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum RetentionHorizon {
    /// Data is short-lived (for example, a single session).
    Ephemeral,
    /// Data is retained for a limited operational period.
    ShortTerm,
    /// Data must remain protected for multiple years.
    LongTerm,
    /// Data must remain protected for decades or indefinitely.
    Archive,
}

/// Caller-supplied context used when evaluating a cryptographic policy.
///
/// This is intentionally a small, explicit value object. More context (for
/// example peer capabilities or regulatory regime) should be added only with a
/// corresponding policy design and ADR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SecurityContext {
    classification: DataClassification,
    retention: RetentionHorizon,
}

impl SecurityContext {
    /// Creates a security context from the caller's classification and retention.
    pub const fn new(classification: DataClassification, retention: RetentionHorizon) -> Self {
        Self {
            classification,
            retention,
        }
    }

    /// Returns the declared data classification.
    pub const fn classification(&self) -> DataClassification {
        self.classification
    }

    /// Returns the declared retention horizon.
    pub const fn retention(&self) -> RetentionHorizon {
        self.retention
    }
}
