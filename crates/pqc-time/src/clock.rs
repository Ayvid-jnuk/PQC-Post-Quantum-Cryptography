use crate::{Duration, EpochId, EpochSchedule, TemporalError, Timestamp};

/// Validation policy applied to explicitly supplied time observations.
///
/// Drift is checked only when the caller also supplies an expected timestamp
/// in the [`TemporalRequest`]. Without an expected timestamp the coordinator
/// enforces only monotonicity against the last accepted observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClockPolicy {
    max_drift: Duration,
}

impl ClockPolicy {
    /// Requires the observed timestamp to equal the expected timestamp exactly
    /// when an expectation is supplied, and never allows rollback.
    pub const fn strict() -> Self {
        Self {
            max_drift: Duration::ZERO,
        }
    }

    /// Creates a policy permitting an absolute difference of up to `max_drift`
    /// seconds between observed and expected timestamps.
    pub const fn with_max_drift(max_drift: Duration) -> Self {
        Self { max_drift }
    }

    /// Returns the configured maximum absolute drift.
    pub const fn max_drift(&self) -> Duration {
        self.max_drift
    }
}

impl Default for ClockPolicy {
    fn default() -> Self {
        Self::strict()
    }
}

/// One caller-supplied time observation for temporal evaluation.
///
/// `observed_at` is the timestamp presented for evaluation and may be `None`
/// to represent missing time. `expected_at` is an optional reference timestamp
/// (for example a scheduled tick or deadline) used for drift checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TemporalRequest {
    observed_at: Option<Timestamp>,
    expected_at: Option<Timestamp>,
}

impl TemporalRequest {
    /// Creates a request from optional observed and expected timestamps.
    pub const fn new(observed_at: Option<Timestamp>, expected_at: Option<Timestamp>) -> Self {
        Self {
            observed_at,
            expected_at,
        }
    }

    /// Creates a request with an observed timestamp and no expected timestamp.
    pub const fn at(observed_at: Timestamp) -> Self {
        Self::new(Some(observed_at), None)
    }

    /// Creates a request with a missing timestamp.
    pub const fn missing() -> Self {
        Self::new(None, None)
    }

    /// Returns a copy of this request with an expected reference timestamp.
    #[must_use]
    pub const fn with_expected(mut self, expected_at: Timestamp) -> Self {
        self.expected_at = Some(expected_at);
        self
    }

    /// Returns the supplied observed timestamp, if any.
    pub const fn observed_at(&self) -> Option<Timestamp> {
        self.observed_at
    }

    /// Returns the supplied expected reference timestamp, if any.
    pub const fn expected_at(&self) -> Option<Timestamp> {
        self.expected_at
    }
}

/// Validated temporal context produced by a [`TemporalCoordinator`].
///
/// Instances can only be obtained from successful coordinator evaluation, so
/// downstream policy code receives a timestamp that passed missing-time,
/// drift, rollback, and schedule checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalContext {
    timestamp: Timestamp,
    epoch: EpochId,
}

impl TemporalContext {
    const fn new(timestamp: Timestamp, epoch: EpochId) -> Self {
        Self { timestamp, epoch }
    }

    /// Returns the accepted timestamp.
    pub const fn timestamp(&self) -> Timestamp {
        self.timestamp
    }

    /// Returns the epoch containing the accepted timestamp.
    pub const fn epoch(&self) -> &EpochId {
        &self.epoch
    }
}

/// Deterministic temporal coordinator over an explicit epoch schedule.
///
/// The coordinator owns no clock and performs no I/O. It compares each
/// explicitly supplied observation against the configured [`ClockPolicy`], the
/// last accepted timestamp, and the epoch schedule. Every failure is
/// fail-closed and leaves coordinator state unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalCoordinator {
    schedule: EpochSchedule,
    clock_policy: ClockPolicy,
    last_accepted: Option<Timestamp>,
}

impl TemporalCoordinator {
    /// Creates a coordinator for a validated schedule and clock policy.
    pub const fn new(schedule: EpochSchedule, clock_policy: ClockPolicy) -> Self {
        Self {
            schedule,
            clock_policy,
            last_accepted: None,
        }
    }

    /// Returns the configured epoch schedule.
    pub const fn schedule(&self) -> &EpochSchedule {
        &self.schedule
    }

    /// Returns the configured clock policy.
    pub const fn clock_policy(&self) -> &ClockPolicy {
        &self.clock_policy
    }

    /// Returns the last accepted timestamp, if any.
    pub const fn last_accepted(&self) -> Option<Timestamp> {
        self.last_accepted
    }

    /// Evaluates one time observation.
    ///
    /// Checks run in this order:
    ///
    /// 1. Missing timestamp.
    /// 2. Drift beyond [`ClockPolicy::max_drift`], when an expected timestamp
    ///    is supplied.
    /// 3. Rollback relative to the last accepted timestamp.
    /// 4. Membership in the epoch schedule.
    ///
    /// On success the accepted timestamp is recorded and a
    /// [`TemporalContext`] is returned. On error no state changes.
    ///
    /// # Errors
    ///
    /// Returns [`TemporalError::MissingTimestamp`],
    /// [`TemporalError::ClockDriftExceeded`],
    /// [`TemporalError::ClockRollback`], or
    /// [`TemporalError::OutsideSchedule`].
    pub fn evaluate(
        &mut self,
        request: &TemporalRequest,
    ) -> Result<TemporalContext, TemporalError> {
        let observed = request
            .observed_at()
            .ok_or(TemporalError::MissingTimestamp)?;

        if let Some(expected) = request.expected_at() {
            let difference =
                i128::from(observed.unix_seconds()) - i128::from(expected.unix_seconds());
            let difference = difference.abs();
            if difference > i128::from(self.clock_policy.max_drift().as_secs()) {
                return Err(TemporalError::ClockDriftExceeded {
                    observed,
                    expected,
                    max_drift: self.clock_policy.max_drift(),
                });
            }
        }

        if let Some(last_accepted) = self
            .last_accepted
            .filter(|last_accepted| observed < *last_accepted)
        {
            return Err(TemporalError::ClockRollback {
                last_accepted,
                observed,
            });
        }

        let epoch = self
            .schedule
            .epoch_at(observed)
            .ok_or(TemporalError::OutsideSchedule {
                timestamp: observed,
            })?;

        self.last_accepted = Some(observed);
        Ok(TemporalContext::new(observed, epoch.id().clone()))
    }
}
