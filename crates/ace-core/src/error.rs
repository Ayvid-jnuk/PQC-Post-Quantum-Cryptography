use std::fmt;

/// Errors returned by ACE core value-object constructors and conversions.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoreError {
    /// An algorithm identifier did not satisfy the canonical identifier rules.
    InvalidAlgorithmId {
        /// The rejected input.
        value: String,
        /// A short description of the rule that was violated.
        reason: &'static str,
    },
    /// A numeric value does not map to a defined NIST post-quantum security category.
    InvalidSecurityCategory(u8),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAlgorithmId { value, reason } => {
                write!(f, "invalid algorithm identifier {value:?}: {reason}")
            }
            Self::InvalidSecurityCategory(level) => {
                write!(
                    f,
                    "invalid security category {level}: expected an integer from 1 to 5"
                )
            }
        }
    }
}

impl std::error::Error for CoreError {}
