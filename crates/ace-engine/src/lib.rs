//! # ACE Engine
//!
//! Deterministic policy evaluation and orchestration boundary for ACE.
//!
//! The engine maps a caller-supplied [`SecurityContext`](ace_core::SecurityContext)
//! and requested [`AlgorithmFamily`](ace_core::AlgorithmFamily) to a
//! [`PolicyPosture`](ace_core::PolicyPosture) through a [`Policy`], then selects
//! one declared, `Active` algorithm from a [`Provider`](ace_pqc::Provider)
//! catalog.
//!
//! ## What this crate does not do
//!
//! - It does not implement cryptographic primitives or protocols.
//! - It does not execute key generation, encapsulation, signing, or encryption.
//! - It does not verify provider metadata or policy correctness.
//! - It does not negotiate algorithms with a peer or persist state on its own.
//!
//! Selection is metadata planning only. See `docs/architecture.md` for the
//! selection contract and `docs/threat-model.md` for the limits of this layer.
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
