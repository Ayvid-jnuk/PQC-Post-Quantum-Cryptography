//! Integration tests for the SDK facade and prelude.

use pqc_sdk::core::PolicyPosture as ModulePolicyPosture;
use pqc_sdk::prelude::*;
use pqc_testkit::{TestProvider, descriptor};

#[test]
fn facade_exposes_module_paths_and_prelude() {
    let posture: ModulePolicyPosture = PolicyPosture::HybridRequired;
    assert_eq!(posture, ModulePolicyPosture::HybridRequired);

    let id = AlgorithmId::new("ml-kem-768").unwrap();
    assert_eq!(id, AlgorithmId::new("ml-kem-768").unwrap());
    assert!(AlgorithmId::new("ML-KEM-768").is_err());
}

#[test]
fn sdk_plans_through_the_orchestration_pipeline() {
    let provider = TestProvider::with_id(
        "provider-a",
        [descriptor(
            "hybrid-x25519-ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        )],
    );
    let request = CryptographicRequest::new(
        AlgorithmFamily::KeyEncapsulation,
        SecurityContext::new(DataClassification::Confidential, RetentionHorizon::Archive),
        SecurityRequirements::new(
            PolicyPosture::HybridPreferred,
            Some(SecurityCategory::Category3),
        ),
        SupportedCapabilities::all(),
    );

    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&request)
        .unwrap();
    assert_eq!(plan.provider_id(), "provider-a");
    assert_eq!(
        plan.configuration().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert!(matches!(
        plan.policy_decision().posture(),
        PolicyPosture::HybridPreferred
    ));
    assert!(!plan.explanation().is_empty());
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
    assert!(selection.executable_operations().is_empty());
}

#[test]
fn sdk_exposes_real_ml_kem_provider_and_operation_capabilities() {
    let provider = MlKem768Provider::new();
    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), "rustcrypto-ml-kem-768");
    assert_eq!(
        descriptor.operations_for(&MlKem768Provider::algorithm_id()),
        ProviderOperations::none()
            .with(ProviderOperation::KeyGeneration)
            .with(ProviderOperation::EncapsulationKeyImport)
            .with(ProviderOperation::EncapsulationKeyExport)
            .with(ProviderOperation::Encapsulation)
            .with(ProviderOperation::Decapsulation)
    );
    assert!(ProviderOperations::all().contains(ProviderOperation::Encapsulation));
    assert!(ProviderOperations::all().contains(ProviderOperation::Signing));

    let keypair = provider.generate_keypair().unwrap();
    let encapsulation = provider.encapsulate(keypair.encapsulation_key()).unwrap();
    let recovered = provider
        .decapsulate(keypair.decapsulation_key(), encapsulation.ciphertext())
        .unwrap();
    assert_eq!(
        recovered.expose_secret(),
        encapsulation.shared_secret().expose_secret()
    );
    assert_eq!(format!("{recovered:?}"), "MlKem768SharedSecret(<redacted>)");
}

#[test]
fn sdk_exposes_real_ml_dsa_provider_and_signature_operations() {
    let provider = MlDsa65Provider::new();
    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), "rustcrypto-ml-dsa-65");
    let operations = descriptor.operations_for(&MlDsa65Provider::algorithm_id());
    assert!(operations.contains(ProviderOperation::Signing));
    assert!(operations.contains(ProviderOperation::Verification));
    assert!(operations.contains(ProviderOperation::VerifyingKeyImport));
    assert!(operations.contains(ProviderOperation::VerifyingKeyExport));
    assert!(operations.contains(ProviderOperation::KeyGeneration));
    assert!(!operations.contains(ProviderOperation::Encapsulation));

    let keypair = provider.generate_keypair().unwrap();
    let exported = provider
        .export_verifying_key(keypair.verifying_key())
        .unwrap();
    let imported = provider.import_verifying_key(&exported).unwrap();
    let signature = provider
        .sign(keypair.signing_key(), b"message", b"context")
        .unwrap();
    provider
        .verify(&imported, b"message", b"context", &signature)
        .unwrap();
    assert_eq!(
        format!("{:?}", keypair.signing_key()),
        "MlDsa65SigningKey(<redacted>)"
    );
}

#[test]
fn sdk_exposes_real_x25519_provider_and_key_agreement_operations() {
    let provider = X25519Provider::new();
    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), "dalek-x25519");
    let operations = descriptor.operations_for(&X25519Provider::algorithm_id());
    assert!(operations.contains(ProviderOperation::KeyGeneration));
    assert!(operations.contains(ProviderOperation::KeyAgreementPublicKeyImport));
    assert!(operations.contains(ProviderOperation::KeyAgreementPublicKeyExport));
    assert!(operations.contains(ProviderOperation::SharedSecretDerivation));
    assert!(!operations.contains(ProviderOperation::Encapsulation));
    assert!(!operations.contains(ProviderOperation::Signing));

    let alice = provider.generate_keypair().unwrap();
    let bob = provider.generate_keypair().unwrap();
    let exported = provider.export_public_key(alice.public_key()).unwrap();
    let imported = provider.import_public_key(&exported).unwrap();
    assert_eq!(&imported, alice.public_key());
    let shared = provider
        .derive_shared_secret(bob.secret_key(), &imported)
        .unwrap();
    assert_eq!(shared.expose_secret().len(), 32);
    assert_eq!(format!("{shared:?}"), "X25519SharedSecret(<redacted>)");
    assert_eq!(
        format!("{:?}", alice.secret_key()),
        "X25519SecretKey(<redacted>)"
    );
}

#[test]
fn sdk_exposes_real_ed25519_provider_and_signature_operations() {
    let provider = Ed25519Provider::new();
    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), "dalek-ed25519");
    let operations = descriptor.operations_for(&Ed25519Provider::algorithm_id());
    assert!(operations.contains(ProviderOperation::KeyGeneration));
    assert!(operations.contains(ProviderOperation::VerifyingKeyImport));
    assert!(operations.contains(ProviderOperation::VerifyingKeyExport));
    assert!(operations.contains(ProviderOperation::Signing));
    assert!(operations.contains(ProviderOperation::Verification));
    assert!(!operations.contains(ProviderOperation::SharedSecretDerivation));

    let keypair = provider.generate_keypair().unwrap();
    let exported = provider
        .export_verifying_key(keypair.verifying_key())
        .unwrap();
    let imported = provider.import_verifying_key(&exported).unwrap();
    let signature = provider.sign(keypair.signing_key(), b"message").unwrap();
    provider.verify(&imported, b"message", &signature).unwrap();
    assert_eq!(
        format!("{:?}", keypair.signing_key()),
        "Ed25519SigningKey(<redacted>)"
    );
}
