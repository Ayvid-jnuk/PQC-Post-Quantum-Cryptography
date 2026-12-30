use std::fmt;
use std::str::FromStr;

use pqc_core::AlgorithmId;

use crate::StateError;

/// A stable identifier for a key metadata record.
///
/// Identifiers are opaque strings of 1 to 128 ASCII characters using letters,
/// digits, `-`, `_`, `.`, and `:`. They reference metadata records only; they
/// are not key material and must not be derived from secret values.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyId(String);

impl KeyId {
    /// Maximum accepted identifier length in bytes.
    pub const MAX_LEN: usize = 128;

    /// Creates a validated key identifier.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::InvalidKeyId`] if `value` is empty, longer than
    /// [`Self::MAX_LEN`] bytes, or contains disallowed characters.
    pub fn new(value: impl Into<String>) -> Result<Self, StateError> {
        let value = value.into();
        let reason = if value.is_empty() {
            Some("must not be empty")
        } else if value.len() > Self::MAX_LEN {
            Some("must be at most 128 bytes")
        } else if !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
        {
            Some("must contain only ASCII letters, digits, '-', '_', '.', and ':'")
        } else {
            None
        };

        if let Some(reason) = reason {
            return Err(StateError::InvalidKeyId { value, reason });
        }
        Ok(Self(value))
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KeyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for KeyId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for KeyId {
    type Err = StateError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl TryFrom<&str> for KeyId {
    type Error = StateError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// Lifecycle status of a key metadata record.
///
/// Allowed transitions:
///
/// - `Pending` -> `Active`, `Compromised`, `Destroyed`
/// - `Active` -> `Retired`, `Compromised`, `Destroyed`
/// - `Retired` -> `Compromised`, `Destroyed`
/// - `Compromised` -> `Destroyed`
/// - `Destroyed` -> none (terminal)
///
/// Status describes metadata only. A status change does not perform any
/// cryptographic operation or erase any key material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum KeyStatus {
    /// Record exists but is not yet usable.
    Pending,
    /// Record is marked usable, subject to policy and protocol checks.
    Active,
    /// Record is no longer used for new operations but may be retained for
    /// verification or decryption of existing data.
    Retired,
    /// The key associated with this record is suspected or known to be
    /// compromised.
    Compromised,
    /// Record is terminal. This status does not prove key material was erased.
    Destroyed,
}

impl KeyStatus {
    /// Returns whether a transition from `self` to `next` is permitted.
    ///
    /// A status may not transition to itself; use an update without changing
    /// status for idempotent metadata writes.
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (
                Self::Pending,
                Self::Active | Self::Compromised | Self::Destroyed
            ) | (
                Self::Active,
                Self::Retired | Self::Compromised | Self::Destroyed
            ) | (Self::Retired, Self::Compromised | Self::Destroyed)
                | (Self::Compromised, Self::Destroyed)
        )
    }

    /// Returns `true` only for [`Self::Destroyed`].
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Destroyed)
    }

    /// Returns `true` only for [`Self::Active`].
    pub const fn is_usable(self) -> bool {
        matches!(self, Self::Active)
    }
}

impl fmt::Display for KeyStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Retired => "retired",
            Self::Compromised => "compromised",
            Self::Destroyed => "destroyed",
        };
        f.write_str(name)
    }
}

/// Non-secret metadata describing a key record.
///
/// This type deliberately has no field for private keys, seeds, shared secrets,
/// or other key material. Timestamps are Unix epoch seconds supplied by the
/// caller; `pqc-state` never reads a clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRecord {
    id: KeyId,
    algorithm: AlgorithmId,
    status: KeyStatus,
    created_at_epoch_secs: u64,
    expires_at_epoch_secs: Option<u64>,
}

impl KeyRecord {
    /// Creates a `Pending` record with no expiry.
    pub const fn new(id: KeyId, algorithm: AlgorithmId, created_at_epoch_secs: u64) -> Self {
        Self {
            id,
            algorithm,
            status: KeyStatus::Pending,
            created_at_epoch_secs,
            expires_at_epoch_secs: None,
        }
    }

    /// Returns a copy of the record with an expiry timestamp.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::InvalidExpiry`] unless `expires_at_epoch_secs` is
    /// strictly later than `created_at_epoch_secs`.
    pub fn with_expiry(mut self, expires_at_epoch_secs: u64) -> Result<Self, StateError> {
        if expires_at_epoch_secs <= self.created_at_epoch_secs {
            return Err(StateError::InvalidExpiry {
                created_at_epoch_secs: self.created_at_epoch_secs,
                expires_at_epoch_secs,
            });
        }
        self.expires_at_epoch_secs = Some(expires_at_epoch_secs);
        Ok(self)
    }

    /// Returns a copy of the record after applying a lifecycle transition.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::InvalidTransition`] if
    /// [`KeyStatus::can_transition_to`] rejects the transition.
    pub fn with_status(mut self, status: KeyStatus) -> Result<Self, StateError> {
        if !self.status.can_transition_to(status) {
            return Err(StateError::InvalidTransition {
                from: self.status,
                to: status,
            });
        }
        self.status = status;
        Ok(self)
    }

    /// Returns the metadata record identifier.
    pub const fn id(&self) -> &KeyId {
        &self.id
    }

    /// Returns the declared algorithm identifier.
    pub const fn algorithm(&self) -> &AlgorithmId {
        &self.algorithm
    }

    /// Returns the lifecycle status.
    pub const fn status(&self) -> KeyStatus {
        self.status
    }

    /// Returns the creation timestamp in Unix epoch seconds.
    pub const fn created_at_epoch_secs(&self) -> u64 {
        self.created_at_epoch_secs
    }

    /// Returns the optional expiry timestamp in Unix epoch seconds.
    pub const fn expires_at_epoch_secs(&self) -> Option<u64> {
        self.expires_at_epoch_secs
    }
}
