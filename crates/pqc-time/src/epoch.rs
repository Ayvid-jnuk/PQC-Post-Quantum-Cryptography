use std::fmt;
use std::str::FromStr;

use crate::{TemporalError, ValidityWindow};

/// A validated identifier for a named temporal epoch.
///
/// Epoch identifiers are lowercase ASCII slugs of at most 64 bytes using
/// letters, digits, and hyphens, for example `pq-mandate`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EpochId(String);

impl EpochId {
    /// Maximum accepted identifier length in bytes.
    pub const MAX_LEN: usize = 64;

    /// Creates a canonical epoch identifier.
    ///
    /// # Errors
    ///
    /// Returns [`TemporalError::InvalidEpochId`] if `value` is empty, longer
    /// than [`Self::MAX_LEN`] bytes, or contains anything other than lowercase
    /// ASCII letters, digits, and hyphens.
    pub fn new(value: impl Into<String>) -> Result<Self, TemporalError> {
        let value = value.into();
        let reason = if value.is_empty() {
            Some("must not be empty")
        } else if value.len() > Self::MAX_LEN {
            Some("must be at most 64 bytes")
        } else if !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            Some("must contain only ASCII lowercase letters, digits, and hyphens")
        } else {
            None
        };

        if let Some(reason) = reason {
            return Err(TemporalError::InvalidEpochId { value, reason });
        }
        Ok(Self(value))
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EpochId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for EpochId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for EpochId {
    type Err = TemporalError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl TryFrom<&str> for EpochId {
    type Error = TemporalError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// A named epoch with a validity window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Epoch {
    id: EpochId,
    window: ValidityWindow,
}

impl Epoch {
    /// Creates an epoch from an identifier and a validity window.
    pub const fn new(id: EpochId, window: ValidityWindow) -> Self {
        Self { id, window }
    }

    /// Returns the epoch identifier.
    pub const fn id(&self) -> &EpochId {
        &self.id
    }

    /// Returns the epoch validity window.
    pub const fn window(&self) -> &ValidityWindow {
        &self.window
    }
}

/// An ordered, non-overlapping schedule of named epochs.
///
/// Epochs must be provided in ascending start order and their half-open
/// windows must not overlap. Gaps are permitted; timestamps in a gap fail
/// closed with [`TemporalError::OutsideSchedule`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpochSchedule {
    epochs: Vec<Epoch>,
}

impl EpochSchedule {
    /// Creates and validates an epoch schedule.
    ///
    /// # Errors
    ///
    /// Returns [`TemporalError::EmptySchedule`],
    /// [`TemporalError::DuplicateEpochId`],
    /// [`TemporalError::OutOfOrderEpochs`], or
    /// [`TemporalError::OverlappingEpochs`] when the schedule is invalid.
    pub fn new(epochs: impl IntoIterator<Item = Epoch>) -> Result<Self, TemporalError> {
        let epochs: Vec<Epoch> = epochs.into_iter().collect();
        if epochs.is_empty() {
            return Err(TemporalError::EmptySchedule);
        }

        for (index, epoch) in epochs.iter().enumerate() {
            if epochs[..index].iter().any(|seen| seen.id() == epoch.id()) {
                return Err(TemporalError::DuplicateEpochId(epoch.id().clone()));
            }
            if let Some(previous) = index.checked_sub(1).map(|i| &epochs[i]) {
                if epoch.window().start() < previous.window().start() {
                    return Err(TemporalError::OutOfOrderEpochs {
                        previous: previous.id().clone(),
                        next: epoch.id().clone(),
                    });
                }
                let overlaps = match previous.window().end() {
                    Some(previous_end) => epoch.window().start() < previous_end,
                    // An open-ended previous epoch extends indefinitely, so any
                    // later epoch overlaps it.
                    None => true,
                };
                if overlaps {
                    return Err(TemporalError::OverlappingEpochs {
                        previous: previous.id().clone(),
                        next: epoch.id().clone(),
                    });
                }
            }
        }

        Ok(Self { epochs })
    }

    /// Returns all epochs in schedule order.
    pub fn epochs(&self) -> &[Epoch] {
        &self.epochs
    }

    /// Returns the epoch containing `timestamp`, if any.
    pub fn epoch_at(&self, timestamp: crate::Timestamp) -> Option<&Epoch> {
        self.epochs
            .iter()
            .find(|epoch| epoch.window().contains(timestamp))
    }
}
