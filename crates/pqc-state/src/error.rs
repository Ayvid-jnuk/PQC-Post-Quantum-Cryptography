use std::fmt;

use crate::{KeyId, KeyStatus};

/// Errors returned by PQC state operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StateError {
    /// A key identifier did not satisfy the canonical identifier rules.
    InvalidKeyId {
        /// The rejected input.
        value: String,
        /// A short description of the rule that was violated.
        reason: &'static str,
    },
    /// A record with this identifier is already present.
    KeyAlreadyExists(KeyId),
    /// No record exists for this identifier.
    KeyNotFound(KeyId),
    /// A lifecycle transition is not permitted by the state machine.
    InvalidTransition {
        /// Current status.
        from: KeyStatus,
        /// Requested status.
        to: KeyStatus,
    },
    /// An expiry timestamp is not later than the creation timestamp.
    InvalidExpiry {
        /// Creation timestamp in Unix epoch seconds.
        created_at_epoch_secs: u64,
        /// Requested expiry timestamp in Unix epoch seconds.
        expires_at_epoch_secs: u64,
    },
    /// An update attempted to change an immutable metadata field.
    ImmutableMetadata {
        /// Name of the field that cannot change after insertion.
        field: &'static str,
    },
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKeyId { value, reason } => {
                write!(f, "invalid key identifier {value:?}: {reason}")
            }
            Self::KeyAlreadyExists(id) => write!(f, "key record already exists: {id}"),
            Self::KeyNotFound(id) => write!(f, "key record not found: {id}"),
            Self::InvalidTransition { from, to } => {
                write!(f, "invalid key lifecycle transition: {from} -> {to}")
            }
            Self::InvalidExpiry {
                created_at_epoch_secs,
                expires_at_epoch_secs,
            } => write!(
                f,
                "expiry {expires_at_epoch_secs} must be later than creation {created_at_epoch_secs}"
            ),
            Self::ImmutableMetadata { field } => {
                write!(
                    f,
                    "key metadata field {field:?} is immutable after insertion"
                )
            }
        }
    }
}

impl std::error::Error for StateError {}
