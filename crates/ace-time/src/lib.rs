//! # ACE Time
//!
//! Deterministic temporal coordination for the Adaptive Cryptographic Engine
//! (ACE).
//!
//! This crate implements public scheduling inputs: explicit Unix-second
//! timestamps, durations, half-open validity windows (with optional
//! post-expiry grace), named epochs, and a monotonic [`TemporalCoordinator`]
//! that validates caller-supplied time observations against a schedule.
//!
//! ## Time rules
//!
//! - **No clock access.** No function in this crate reads the system clock,
//!   performs I/O, uses randomness, or depends on the host time zone or locale.
//!   Callers supply every timestamp explicitly.
//! - **Public input only.** Time is scheduling input. It is never used as a
//!   key, seed, nonce, IV, salt, password, or source of entropy, and this crate
//!   never derives secret material.
//! - **Fail closed.** Missing timestamps, drift beyond the configured
//!   tolerance, backward clock movement (rollback), and timestamps outside
//!   every epoch return a typed [`TemporalError`] and do not advance
//!   coordinator state. A rejected observation never falls back to a previous
//!   timestamp or a default epoch.
//! - **Deterministic.** The same schedule, policy, request sequence, and
//!   explicit timestamps produce the same results.
//!
//! ## Boundaries
//!
//! Windows are half-open: an epoch or validity window that starts at `start`
//! and ends at `end` contains `start` and does not contain `end`. Open-ended
//! windows have no expiry. Time zones and calendar conversion are caller
//! responsibilities.
//!
//! Clock validation is an assumption-management mechanism, not a security
//! proof: explicit time remains potentially wrong or attacker-influenced. See
//! `docs/adr/0008-temporal-coordination-as-public-input.md` and
//! `docs/adr/0010-deterministic-temporal-coordination-crate.md`.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. Not audited and not production-ready.
//!
//! ## Example
//!
//! ```
//! use ace_time::{
//!     ClockPolicy, Duration, Epoch, EpochId, EpochSchedule, TemporalCoordinator,
//!     TemporalRequest, Timestamp, ValidityWindow, WindowState,
//! };
//!
//! let schedule = EpochSchedule::new([
//!     Epoch::new(
//!         EpochId::new("legacy")?,
//!         ValidityWindow::new(Timestamp::from_unix_seconds(0), Some(Timestamp::from_unix_seconds(100)))?,
//!     ),
//!     Epoch::new(
//!         EpochId::new("pq-mandate")?,
//!         ValidityWindow::new(Timestamp::from_unix_seconds(100), None)?,
//!     ),
//! ])?;
//!
//! let mut coordinator = TemporalCoordinator::new(schedule, ClockPolicy::strict());
//! let before = coordinator.evaluate(&TemporalRequest::at(Timestamp::from_unix_seconds(99)))?;
//! assert_eq!(before.epoch().as_str(), "legacy");
//!
//! let boundary = coordinator.evaluate(&TemporalRequest::at(Timestamp::from_unix_seconds(100)))?;
//! assert_eq!(boundary.epoch().as_str(), "pq-mandate");
//!
//! let missing = coordinator.evaluate(&TemporalRequest::missing());
//! assert!(missing.is_err());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod clock;
mod epoch;
mod error;
mod timestamp;
mod window;

pub use clock::{ClockPolicy, TemporalContext, TemporalCoordinator, TemporalRequest};
pub use epoch::{Epoch, EpochId, EpochSchedule};
pub use error::TemporalError;
pub use timestamp::{Duration, Timestamp};
pub use window::{ValidityWindow, WindowState};
