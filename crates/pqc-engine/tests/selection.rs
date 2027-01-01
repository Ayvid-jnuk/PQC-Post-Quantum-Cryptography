//! Integration tests for deterministic policy-driven selection.

use pqc_core::{
    AlgorithmClass, AlgorithmFamily, AlgorithmId, AlgorithmStatus, DataClassification,
    PolicyPosture, RetentionHorizon, SecurityCategory, SecurityContext,
};
use pqc_engine::{Engine, EngineError, Policy};
use pqc_pqc::ml_dsa::MlDsa65Provider;
use pqc_pqc::ml_kem::MlKem768Provider;
use pqc_pqc::{Provider, ProviderOperation, ProviderOperations};
use pqc_state::{KeyId, KeyRecord, MemoryStateStore, StateStore};
use pqc_testkit::{TestProvider, descriptor};

const SHORT_LIVED: SecurityContext =
    SecurityContext::new(DataClassification::Internal, RetentionHorizon::Ephemeral);
const LONG_LIVED: SecurityContext =
    SecurityContext::new(DataClassification::Restricted, RetentionHorizon::Archive);

fn engine(provider: TestProvider) -> Engine<TestProvider, MemoryStateStore> {
    Engine::new(provider, MemoryStateStore::new())
}

fn constant(posture: PolicyPosture) -> impl Policy {
    move |_: &SecurityContext, _: AlgorithmFamily| posture
}

fn mixed_catalog() -> TestProvider {
    TestProvider::new([
        descriptor(
            "x25519",
            AlgorithmFamily::KeyAgreement,
            AlgorithmClass::Classical,
            None,
            AlgorithmStatus::Active,
        ),
        descriptor(
            "classical-kem",
            AlgorithmFamily::KeyEncapsulation,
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
    ])
}

#[test]
fn only_active_matching_family_entries_are_selectable() {
    let provider = TestProvider::new([
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "ml-kem-1024",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Candidate,
        ),
        descriptor(
            "legacy-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Deprecated,
        ),
        descriptor(
            "ml-dsa-65",
            AlgorithmFamily::Signature,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
    ]);
    let engine = engine(provider);
    let policy = constant(PolicyPosture::PostQuantumPreferred);

    let selection = engine
        .select_algorithm(AlgorithmFamily::KeyEncapsulation, &SHORT_LIVED, &policy)
        .unwrap();
    assert_eq!(selection.algorithm().id().as_str(), "ml-kem-768");
    assert_eq!(selection.posture(), PolicyPosture::PostQuantumPreferred);
    assert!(selection.executable_operations().is_empty());

    let signature = engine
        .select_algorithm(AlgorithmFamily::Signature, &SHORT_LIVED, &policy)
        .unwrap();
    assert_eq!(signature.algorithm().id().as_str(), "ml-dsa-65");

    let error = engine
        .select_algorithm(AlgorithmFamily::Hash, &SHORT_LIVED, &policy)
        .unwrap_err();
    assert_eq!(
        error,
        EngineError::NoEligibleAlgorithm {
            family: AlgorithmFamily::Hash,
            posture: PolicyPosture::PostQuantumPreferred,
        }
    );
}

#[test]
fn postures_filter_and_rank_classes_as_documented() {
    let engine = engine(mixed_catalog());
    let family = AlgorithmFamily::KeyEncapsulation;

    let classical = engine
        .select_algorithm(
            family,
            &SHORT_LIVED,
            &constant(PolicyPosture::ClassicalOnly),
        )
        .unwrap();
    assert_eq!(classical.algorithm().id().as_str(), "classical-kem");

    let pq_required = engine
        .select_algorithm(
            family,
            &LONG_LIVED,
            &constant(PolicyPosture::PostQuantumRequired),
        )
        .unwrap();
    assert_eq!(pq_required.algorithm().id().as_str(), "ml-kem-768");

    let hybrid_required = engine
        .select_algorithm(
            family,
            &LONG_LIVED,
            &constant(PolicyPosture::HybridRequired),
        )
        .unwrap();
    assert_eq!(
        hybrid_required.algorithm().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );

    let preferred = engine
        .select_algorithm(
            family,
            &SHORT_LIVED,
            &constant(PolicyPosture::PostQuantumPreferred),
        )
        .unwrap();
    assert_eq!(preferred.algorithm().id().as_str(), "ml-kem-768");

    let key_agreement = engine
        .select_algorithm(
            AlgorithmFamily::KeyAgreement,
            &SHORT_LIVED,
            &constant(PolicyPosture::ClassicalOnly),
        )
        .unwrap();
    assert_eq!(key_agreement.algorithm().id().as_str(), "x25519");

    let hybrid_preferred = engine
        .select_algorithm(
            family,
            &SHORT_LIVED,
            &constant(PolicyPosture::HybridPreferred),
        )
        .unwrap();
    assert_eq!(
        hybrid_preferred.algorithm().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(hybrid_preferred.posture(), PolicyPosture::HybridPreferred);
}

#[test]
fn required_postures_fail_when_no_matching_class_exists() {
    let engine = engine(TestProvider::new([descriptor(
        "ml-kem-768",
        AlgorithmFamily::KeyEncapsulation,
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
        AlgorithmStatus::Active,
    )]));

    for posture in [PolicyPosture::HybridRequired, PolicyPosture::ClassicalOnly] {
        let error = engine
            .select_algorithm(
                AlgorithmFamily::KeyEncapsulation,
                &SHORT_LIVED,
                &constant(posture),
            )
            .unwrap_err();
        assert_eq!(
            error,
            EngineError::NoEligibleAlgorithm {
                family: AlgorithmFamily::KeyEncapsulation,
                posture,
            }
        );
    }
}

#[test]
fn preferred_posture_ranks_class_then_category_then_identifier() {
    let provider = TestProvider::new([
        descriptor(
            "zz-hybrid-cat5",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "classical-cat5",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "pq-cat1",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category1),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "pq-cat3-b",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "pq-cat3-a",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "pq-no-category",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            None,
            AlgorithmStatus::Active,
        ),
    ]);
    let engine = engine(provider);

    let selection = engine
        .select_algorithm(
            AlgorithmFamily::KeyEncapsulation,
            &SHORT_LIVED,
            &constant(PolicyPosture::PostQuantumPreferred),
        )
        .unwrap();

    assert_eq!(selection.algorithm().id().as_str(), "pq-cat3-a");
}

#[test]
fn selection_is_deterministic_and_independent_of_catalog_order() {
    let forward = vec![
        descriptor(
            "pq-b",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "pq-a",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "hybrid-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Active,
        ),
    ];
    let reversed: Vec<_> = forward.iter().rev().cloned().collect();

    let forward_engine = engine(TestProvider::new(forward));
    let reversed_engine = engine(TestProvider::new(reversed));
    let policy = constant(PolicyPosture::PostQuantumPreferred);

    let first = forward_engine
        .select_algorithm(AlgorithmFamily::KeyEncapsulation, &SHORT_LIVED, &policy)
        .unwrap();
    let second = reversed_engine
        .select_algorithm(AlgorithmFamily::KeyEncapsulation, &SHORT_LIVED, &policy)
        .unwrap();

    assert_eq!(first, second);
    assert_eq!(first.algorithm().id().as_str(), "pq-a");

    for _ in 0..3 {
        let repeated = forward_engine
            .select_algorithm(AlgorithmFamily::KeyEncapsulation, &SHORT_LIVED, &policy)
            .unwrap();
        assert_eq!(first, repeated);
    }
}

#[test]
fn policy_can_adapt_posture_to_context_and_family() {
    let engine = engine(mixed_catalog());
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

    let long_term = engine
        .select_algorithm(AlgorithmFamily::KeyEncapsulation, &LONG_LIVED, &policy)
        .unwrap();
    assert_eq!(
        long_term.algorithm().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(long_term.posture(), PolicyPosture::HybridRequired);

    let short_lived = engine
        .select_algorithm(AlgorithmFamily::KeyEncapsulation, &SHORT_LIVED, &policy)
        .unwrap();
    assert_eq!(short_lived.algorithm().id().as_str(), "ml-kem-768");
    assert_eq!(short_lived.posture(), PolicyPosture::PostQuantumPreferred);

    let signature = engine
        .select_algorithm(AlgorithmFamily::Signature, &SHORT_LIVED, &policy)
        .unwrap();
    assert_eq!(signature.algorithm().id().as_str(), "ml-dsa-65");
    assert_eq!(signature.posture(), PolicyPosture::PostQuantumRequired);
}

#[test]
fn real_provider_selection_exposes_declared_operations() {
    let engine = Engine::new(MlKem768Provider::new(), MemoryStateStore::new());
    let selection = engine
        .select_algorithm(
            AlgorithmFamily::KeyEncapsulation,
            &LONG_LIVED,
            &constant(PolicyPosture::PostQuantumRequired),
        )
        .unwrap();
    assert_eq!(selection.algorithm().id().as_str(), "ml-kem-768");
    assert_eq!(
        selection.executable_operations(),
        ProviderOperations::none()
            .with(ProviderOperation::KeyGeneration)
            .with(ProviderOperation::EncapsulationKeyImport)
            .with(ProviderOperation::EncapsulationKeyExport)
            .with(ProviderOperation::Encapsulation)
            .with(ProviderOperation::Decapsulation)
    );
    assert!(
        selection
            .executable_operations()
            .contains(ProviderOperation::Encapsulation)
    );
    assert!(
        !selection
            .executable_operations()
            .contains(ProviderOperation::Signing)
    );
}

#[test]
fn real_ml_dsa_provider_selection_exposes_signature_operations() {
    let engine = Engine::new(MlDsa65Provider::new(), MemoryStateStore::new());
    let selection = engine
        .select_algorithm(
            AlgorithmFamily::Signature,
            &LONG_LIVED,
            &constant(PolicyPosture::PostQuantumRequired),
        )
        .unwrap();
    assert_eq!(selection.algorithm().id().as_str(), "ml-dsa-65");
    assert!(
        selection
            .executable_operations()
            .contains(ProviderOperation::Signing)
    );
    assert!(
        selection
            .executable_operations()
            .contains(ProviderOperation::Verification)
    );
    assert!(
        selection
            .executable_operations()
            .contains(ProviderOperation::VerifyingKeyImport)
    );
    assert!(
        selection
            .executable_operations()
            .contains(ProviderOperation::VerifyingKeyExport)
    );
    assert!(
        !selection
            .executable_operations()
            .contains(ProviderOperation::Encapsulation)
    );
}

#[test]
fn unavailable_provider_selection_fails_closed() {
    let engine = Engine::new(MlKem768Provider::unavailable(), MemoryStateStore::new());
    let error = engine
        .select_algorithm(
            AlgorithmFamily::KeyEncapsulation,
            &LONG_LIVED,
            &constant(PolicyPosture::PostQuantumRequired),
        )
        .unwrap_err();
    assert_eq!(
        error,
        EngineError::ProviderUnavailable {
            provider_id: "rustcrypto-ml-kem-768".to_owned(),
        }
    );
}

#[test]
fn engine_exposes_provider_and_metadata_state_store() {
    let mut engine = engine(mixed_catalog());
    assert!(engine.state().is_empty());
    assert_eq!(engine.provider().provider_id(), "pqc-testkit");

    let record = KeyRecord::new(
        KeyId::new("primary").unwrap(),
        AlgorithmId::new("ml-kem-768").unwrap(),
        1_000,
    );
    engine.state_mut().insert_key(record.clone()).unwrap();

    assert_eq!(engine.state().get_key(record.id()).unwrap(), Some(record));
}
