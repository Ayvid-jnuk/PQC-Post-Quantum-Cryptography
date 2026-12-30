//! # ACE Core
//!
//! Dependency-free domain vocabulary for the Adaptive Cryptographic Engine (ACE).
//!
//! This crate defines identifiers, algorithm metadata, security context, and
//! policy postures. It deliberately contains no cryptographic operations, no
//! I/O, no randomness, no clock access, and no third-party dependencies.
//!
//! ## Status
//!
//! ACE is an early engineering foundation. Nothing in this crate implements or
//! claims a secure cryptographic protocol, and metadata supplied by callers is
//! not independently verified.

mod algorithm;
mod context;
mod error;
mod policy;

pub use algorithm::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    SecurityCategory,
};
pub use context::{DataClassification, RetentionHorizon, SecurityContext};
pub use error::CoreError;
pub use policy::PolicyPosture;
