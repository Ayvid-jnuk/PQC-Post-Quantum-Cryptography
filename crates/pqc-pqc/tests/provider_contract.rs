//! Integration tests for the provider catalog contract.

use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    SecurityCategory,
};
use pqc_pqc::Provider;

struct FakeCatalog {
    descriptors: Vec<AlgorithmDescriptor>,
}

impl Provider for FakeCatalog {
    fn provider_id(&self) -> &'static str {
        "fake-catalog"
    }

    fn descriptors(&self) -> &[AlgorithmDescriptor] {
        &self.descriptors
    }
}

fn catalog() -> FakeCatalog {
    FakeCatalog {
        descriptors: vec![
            AlgorithmDescriptor::new(
                AlgorithmId::new("ml-kem-768").unwrap(),
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
                AlgorithmStatus::Active,
            ),
            AlgorithmDescriptor::new(
                AlgorithmId::new("x25519").unwrap(),
                AlgorithmFamily::KeyAgreement,
                AlgorithmClass::Classical,
                None,
                AlgorithmStatus::Deprecated,
            ),
        ],
    }
}

#[test]
fn provider_reports_identity_and_catalog() {
    let provider = catalog();
    assert_eq!(provider.provider_id(), "fake-catalog");
    assert_eq!(provider.descriptors().len(), 2);
}

#[test]
fn default_descriptor_lookup_finds_declared_algorithms() {
    let provider = catalog();

    let ml_kem = AlgorithmId::new("ml-kem-768").unwrap();
    let descriptor = provider.descriptor(&ml_kem).unwrap();
    assert_eq!(descriptor.family(), AlgorithmFamily::KeyEncapsulation);
    assert_eq!(descriptor.status(), AlgorithmStatus::Active);

    let missing = AlgorithmId::new("ml-kem-1024").unwrap();
    assert!(provider.descriptor(&missing).is_none());
}
