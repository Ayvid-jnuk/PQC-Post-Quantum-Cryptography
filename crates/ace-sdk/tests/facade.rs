//! Integration tests for the SDK facade and prelude.

use ace_sdk::core::PolicyPosture as ModulePolicyPosture;
use ace_sdk::prelude::*;
use ace_testkit::{TestProvider, descriptor};

#[test]
fn facade_exposes_module_paths_and_prelude() {
    let posture: ModulePolicyPosture = PolicyPosture::HybridRequired;
    assert_eq!(posture, ModulePolicyPosture::HybridRequired);

    let id = AlgorithmId::new("ml-kem-768").unwrap();
    assert_eq!(id, AlgorithmId::new("ml-kem-768").unwrap());
    assert!(AlgorithmId::new("ML-KEM-768").is_err());
}

#[test]
fn sdk_selects_algorithms_through_the_engine() {
    let provider = TestProvider::new([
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
    ]);
    let engine = Engine::new(provider, MemoryStateStore::new());
    let context = SecurityContext::new(DataClassification::Confidential, RetentionHorizon::Archive);
    let policy =
        |_context: &SecurityContext, _family: AlgorithmFamily| PolicyPosture::HybridRequired;

    let selection = engine
        .select_algorithm(AlgorithmFamily::KeyEncapsulation, &context, &policy)
        .unwrap();

    assert_eq!(
        selection.algorithm().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(selection.posture(), PolicyPosture::HybridRequired);
}
