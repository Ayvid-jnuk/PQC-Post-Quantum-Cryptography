//! # PQC Engine
//!
//! Policy evaluation and orchestration planning boundary for PQC.
//!
//! PQC's scope is adaptive cryptographic orchestration across classical and
//! post-quantum cryptography. Today this crate maps a caller-supplied
//! [`SecurityContext`](pqc_core::SecurityContext) and requested
//! [`AlgorithmFamily`](pqc_core::AlgorithmFamily) to a
//! [`PolicyPosture`](pqc_core::PolicyPosture) through a [`Policy`], then selects
//! one declared, `Active` algorithm from a [`Provider`](pqc_pqc::Provider)
//! catalog.
//!
//! Temporal policy evaluation is also available through [`TemporalPolicy`] and
//! [`Engine::select_algorithm_at`]: callers supply a validated
//! [`TemporalContext`](pqc_time::TemporalContext) produced by the pure,
//! clock-free `pqc-time` coordinator. Missing timestamps, clock rollback,
//! excess drift, and timestamps outside the epoch schedule fail closed in
//! `pqc-time` before any policy evaluation or selection occurs.
//!
//! The Sprint 1 [`Orchestrator`] evaluates a caller-facing
//! [`CryptographicRequest`](pqc_core::CryptographicRequest) against explicit
//! provider descriptors and produces a deterministic [`ExecutionPlan`] or an
//! [`OrchestrationError`] with explicit [`RejectionReason`]s
//! (`docs/adr/0011`). Deterministic multi-step orchestration planning over
//! metadata state, explicit temporal inputs, lifecycle, and session intent is
//! proposed for later phases (`docs/adr/0009`). It does not exist yet.
//!
//! ## What this crate does not do
//!
//! - It does not implement cryptographic primitives or protocols.
//! - It does not execute key generation, encapsulation, signing, or encryption.
//! - It does not verify provider metadata or policy correctness.
//! - It does not negotiate algorithms with a peer, manage sessions, read
//!   clocks, or persist state on its own. Temporal schedules are evaluated by
//!   `pqc-time`, not inside the engine.
//! - It does not derive secrets or entropy from time.
//!
//! Selection is metadata planning for one step only. See `docs/architecture.md`
//! for the selection contract and target architecture, and
//! `docs/threat-model.md` for the limits of this layer.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation. Not audited and not production-ready.

mod engine;
mod error;
mod orchestration;
mod policy;

pub use engine::{Engine, Selection};
pub use error::EngineError;
pub use orchestration::{
    ExecutionPlan, OrchestrationError, Orchestrator, PolicyDecision, RejectionReason,
};
pub use policy::{Policy, TemporalPolicy};
