//! Integration tests for the deterministic test fixtures.

use pqc_core::{AlgorithmClass, AlgorithmFamily, AlgorithmId, AlgorithmStatus, SecurityCategory};
use pqc_pqc::Provider;
use pqc_testkit::{DEFAULT_PROVIDER_ID, ProviderAvailability, TestProvider, descriptor};

#[test]
fn descriptor_fixture_preserves_all_fields() {
    let fixture = descriptor(
        "ml-kem-768",
        AlgorithmFamily::KeyEncapsulation,
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
        AlgorithmStatus::Active,
    );

    assert_eq!(fixture.id().as_str(), "ml-kem-768");
    assert_eq!(fixture.family(), AlgorithmFamily::KeyEncapsulation);
    assert_eq!(fixture.class(), AlgorithmClass::PostQuantum);
    assert_eq!(fixture.category(), Some(SecurityCategory::Category3));
    assert_eq!(fixture.status(), AlgorithmStatus::Active);
}

#[test]
fn test_provider_exposes_fixtures_and_default_lookup() {
    let provider = TestProvider::new([
        descriptor(
            "x25519",
            AlgorithmFamily::KeyAgreement,
            AlgorithmClass::Classical,
            None,
            AlgorithmStatus::Deprecated,
        ),
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
    ]);

    assert_eq!(provider.provider_id(), DEFAULT_PROVIDER_ID);
    assert_eq!(provider.descriptors().len(), 2);

    let id = AlgorithmId::new("ml-kem-768").unwrap();
    assert_eq!(
        provider.descriptor(&id).unwrap().class(),
        AlgorithmClass::PostQuantum
    );
}

#[test]
fn test_provider_accepts_an_explicit_identifier() {
    let provider = TestProvider::with_id("simulation-catalog", []);
    assert_eq!(provider.provider_id(), "simulation-catalog");
    assert!(provider.descriptors().is_empty());
    assert_eq!(provider.availability(), ProviderAvailability::Available);
}

#[test]
fn test_provider_can_declare_unavailability() {
    let provider = TestProvider::unavailable([]);
    assert_eq!(provider.availability(), ProviderAvailability::Unavailable);
    assert!(!provider.availability().is_available());

    let explicit =
        TestProvider::with_id_and_availability("explicit", ProviderAvailability::Unavailable, []);
    assert_eq!(explicit.provider_id(), "explicit");
    assert_eq!(explicit.availability(), ProviderAvailability::Unavailable);
}

#[test]
#[should_panic(expected = "fixture algorithm identifier")]
fn descriptor_fixture_rejects_invalid_identifiers() {
    let _ = descriptor(
        "ML-KEM-768",
        AlgorithmFamily::KeyEncapsulation,
        AlgorithmClass::PostQuantum,
        None,
        AlgorithmStatus::Active,
    );
}
