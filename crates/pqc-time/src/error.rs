use std::fmt;

use crate::{EpochId, Timestamp};

/// Errors returned by temporal coordination.
///
/// Every variant is a fail-closed outcome: no default timestamp, previous
/// epoch, or implicit fallback is selected when an error is returned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TemporalError {
    /// No timestamp was supplied for a temporal evaluation.
    MissingTimestamp,
    /// The supplied timestamp moved backward relative to the last accepted
    /// timestamp.
    ClockRollback {
        /// Last timestamp accepted by the coordinator.
        last_accepted: Timestamp,
        /// Newly supplied timestamp.
        observed: Timestamp,
    },
    /// The supplied timestamp differed from the caller's expected time by more
    /// than the configured tolerance.
    ClockDriftExceeded {
        /// Supplied observed timestamp.
        observed: Timestamp,
        /// Caller-supplied expected or scheduled timestamp.
        expected: Timestamp,
        /// Maximum permitted absolute difference.
        max_drift: crate::Duration,
    },
    /// The supplied timestamp does not fall inside any epoch in the schedule.
    OutsideSchedule {
        /// Supplied timestamp.
        timestamp: Timestamp,
    },
    /// An epoch identifier did not satisfy the canonical identifier rules.
    InvalidEpochId {
        /// Rejected identifier.
        value: String,
        /// Short description of the violated rule.
        reason: &'static str,
    },
    /// A validity window ended at or before its start.
    InvalidWindow {
        /// Window start.
        start: Timestamp,
        /// Window end.
        end: Timestamp,
    },
    /// An epoch schedule was empty.
    EmptySchedule,
    /// An epoch schedule contained the same identifier more than once.
    DuplicateEpochId(EpochId),
    /// Epochs were not supplied in ascending start order.
    OutOfOrderEpochs {
        /// Earlier epoch in input order.
        previous: EpochId,
        /// Later epoch in input order that starts earlier.
        next: EpochId,
    },
    /// Two epochs overlap.
    OverlappingEpochs {
        /// Earlier epoch in the schedule.
        previous: EpochId,
        /// Later epoch that overlaps the previous one.
        next: EpochId,
    },
}

impl fmt::Display for TemporalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingTimestamp => {
                f.write_str("temporal evaluation requires an explicit timestamp")
            }
            Self::ClockRollback {
                last_accepted,
                observed,
            } => write!(
                f,
                "clock rollback: observed {observed} precedes last accepted {last_accepted}"
            ),
            Self::ClockDriftExceeded {
                observed,
                expected,
                max_drift,
            } => write!(
                f,
                "clock drift exceeded: observed {observed}, expected {expected}, max drift {}s",
                max_drift.as_secs()
            ),
            Self::OutsideSchedule { timestamp } => {
                write!(f, "timestamp {timestamp} is outside every scheduled epoch")
            }
            Self::InvalidEpochId { value, reason } => {
                write!(f, "invalid epoch identifier {value:?}: {reason}")
            }
            Self::InvalidWindow { start, end } => {
                write!(
                    f,
                    "invalid validity window: end {end} must be later than start {start}"
                )
            }
            Self::EmptySchedule => f.write_str("epoch schedule must contain at least one epoch"),
            Self::DuplicateEpochId(id) => write!(f, "duplicate epoch identifier: {id}"),
            Self::OutOfOrderEpochs { previous, next } => {
                write!(f, "epoch {next} starts before preceding epoch {previous}")
            }
            Self::OverlappingEpochs { previous, next } => {
                write!(f, "epoch {next} overlaps preceding epoch {previous}")
            }
        }
    }
}

impl std::error::Error for TemporalError {}
