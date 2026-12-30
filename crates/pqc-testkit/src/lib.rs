//! # PQC Testkit
//!
//! Test utilities and deterministic fixtures for PQC crates.
//!
//! This crate is intended for tests, examples, and simulations only. It is not
//! a production provider and performs no cryptography. In the broader adaptive
//! orchestration scope it is the expected home for temporal, evolution,
//! session, recovery, and adversarial fixtures as those components are
//! accepted.
//!
//! ```
//! use pqc_core::{AlgorithmClass, AlgorithmFamily, AlgorithmStatus};
//! use pqc_pqc::Provider;
//! use pqc_testkit::{descriptor, TestProvider};
//!
//! let provider = TestProvider::new([descriptor(
//!     "ml-kem-768",
//!     AlgorithmFamily::KeyEncapsulation,
//!     AlgorithmClass::PostQuantum,
//!     None,
//!     AlgorithmStatus::Active,
//! )]);
//! assert_eq!(provider.provider_id(), "pqc-testkit");
//! assert_eq!(provider.descriptors().len(), 1);
//! ```

mod provider;

pub use pqc_pqc::{ProviderAvailability, ProviderDescriptor};
pub use provider::{DEFAULT_PROVIDER_ID, TestProvider, descriptor};
