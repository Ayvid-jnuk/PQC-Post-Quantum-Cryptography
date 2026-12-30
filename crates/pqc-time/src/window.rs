use crate::{Duration, TemporalError, Timestamp};

/// The position of a timestamp relative to a [`ValidityWindow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WindowState {
    /// The timestamp precedes the window start.
    BeforeStart,
    /// The timestamp is at or after the start and before the end.
    Active,
    /// The timestamp is at or after the end but within an explicitly
    /// configured grace period.
    Grace,
    /// The timestamp is at or after the end (and outside any grace period).
    Expired,
}

/// A half-open validity window `[start, end)` with an optional end.
///
/// - The start is inclusive and acts as an effective date.
/// - The end is exclusive; `end` itself is already expired.
/// - An open-ended window (`end == None`) never expires.
///
/// A grace period is evaluated only when the caller explicitly supplies one to
/// [`ValidityWindow::state_with_grace`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ValidityWindow {
    start: Timestamp,
    end: Option<Timestamp>,
}

impl ValidityWindow {
    /// Creates a validity window.
    ///
    /// # Errors
    ///
    /// Returns [`TemporalError::InvalidWindow`] if `end` is not strictly later
    /// than `start`.
    pub fn new(start: Timestamp, end: Option<Timestamp>) -> Result<Self, TemporalError> {
        if let Some(end) = end
            && end <= start
        {
            return Err(TemporalError::InvalidWindow { start, end });
        }
        Ok(Self { start, end })
    }

    /// Returns the inclusive window start.
    pub const fn start(&self) -> Timestamp {
        self.start
    }

    /// Returns the exclusive window end, or `None` for an open-ended window.
    pub const fn end(&self) -> Option<Timestamp> {
        self.end
    }

    /// Returns `true` if `timestamp` falls inside `[start, end)`.
    pub fn contains(&self, timestamp: Timestamp) -> bool {
        matches!(self.state_at(timestamp), WindowState::Active)
    }

    /// Evaluates the window without a grace period.
    pub fn state_at(&self, timestamp: Timestamp) -> WindowState {
        if timestamp < self.start {
            WindowState::BeforeStart
        } else if self.end.is_some_and(|end| timestamp >= end) {
            WindowState::Expired
        } else {
            WindowState::Active
        }
    }

    /// Evaluates the window with an explicit post-expiry grace period.
    ///
    /// The grace interval is `[end, end + grace)`. An open-ended window has no
    /// expiry and therefore never enters [`WindowState::Grace`] or
    /// [`WindowState::Expired`]. A zero grace period is equivalent to
    /// [`Self::state_at`].
    pub fn state_with_grace(&self, timestamp: Timestamp, grace: Duration) -> WindowState {
        if timestamp < self.start {
            return WindowState::BeforeStart;
        }
        let Some(end) = self.end else {
            return WindowState::Active;
        };
        if timestamp < end {
            return WindowState::Active;
        }
        let grace_end = i128::from(end.unix_seconds()) + i128::from(grace.as_secs());
        if i128::from(timestamp.unix_seconds()) < grace_end {
            WindowState::Grace
        } else {
            WindowState::Expired
        }
    }
}
