//! # ACE Engine
//!
//! Policy evaluation and orchestration planning boundary for ACE.
//!
//! ACE's scope is adaptive cryptographic orchestration across classical and
//! post-quantum cryptography. Today this crate maps a caller-supplied
//! [`SecurityContext`](ace_core::SecurityContext) and requested
//! [`AlgorithmFamily`](ace_core::AlgorithmFamily) to a
//! [`PolicyPosture`](ace_core::PolicyPosture) through a [`Policy`], then selects
//! one declared, `Active` algorithm from a [`Provider`](ace_pqc::Provider)
//! catalog.
//!
//! Deterministic multi-step orchestration planning over policy, context,
//! catalog capabilities, metadata state, explicit temporal inputs, and session
//! intent is proposed here for later phases (`docs/adr/0009`). It does not
//! exist yet.
//!
//! ## What this crate does not do
//!
//! - It does not implement cryptographic primitives or protocols.
//! - It does not execute key generation, encapsulation, signing, or encryption.
//! - It does not verify provider metadata or policy correctness.
//! - It does not negotiate algorithms with a peer, evaluate schedules, manage
//!   sessions, read clocks, or persist state on its own.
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
mod policy;

pub use engine::{Engine, Selection};
pub use error::EngineError;
pub use policy::Policy;
