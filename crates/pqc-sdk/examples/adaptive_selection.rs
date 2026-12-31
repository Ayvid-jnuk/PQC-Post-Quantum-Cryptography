//! Demonstrates policy-driven algorithm selection through the PQC SDK.
//!
//! This example uses test fixtures, not a cryptographic provider, and performs
//! no cryptographic operations.

use pqc_sdk::prelude::*;
use pqc_testkit::{TestProvider, descriptor};

fn main() -> Result<(), EngineError> {
    let provider = TestProvider::new([
        descriptor(
            "x25519",
            AlgorithmFamily::KeyAgreement,
            AlgorithmClass::Classical,
            None,
            AlgorithmStatus::Active,
        ),
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "hybrid-x25519-ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "ml-dsa-65",
            AlgorithmFamily::Signature,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
    ]);

    let engine = Engine::new(provider, MemoryStateStore::new());
    let policy = |context: &SecurityContext, family: AlgorithmFamily| {
        if family != AlgorithmFamily::KeyEncapsulation {
            return PolicyPosture::PostQuantumRequired;
        }
        if matches!(
            context.retention(),
            RetentionHorizon::LongTerm | RetentionHorizon::Archive
        ) {
            PolicyPosture::HybridRequired
        } else {
            PolicyPosture::PostQuantumPreferred
        }
    };

    let scenarios = [
        (
            "long-term key encapsulation",
            AlgorithmFamily::KeyEncapsulation,
            SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm),
        ),
        (
            "ephemeral key encapsulation",
            AlgorithmFamily::KeyEncapsulation,
            SecurityContext::new(DataClassification::Internal, RetentionHorizon::Ephemeral),
        ),
        (
            "signature",
            AlgorithmFamily::Signature,
            SecurityContext::new(
                DataClassification::Confidential,
                RetentionHorizon::ShortTerm,
            ),
        ),
    ];

    for (label, family, context) in scenarios {
        let selection = engine.select_algorithm(family, &context, &policy)?;
        println!(
            "{label}: algorithm={} posture={} executable-operations=[{}]",
            selection.algorithm().id(),
            selection.posture(),
            selection.executable_operations()
        );
    }

    Ok(())
}
