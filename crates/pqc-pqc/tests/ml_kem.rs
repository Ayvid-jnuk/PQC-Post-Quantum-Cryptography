//! Integration tests for the ML-KEM-768 provider adapter.

use pqc_core::{AlgorithmClass, AlgorithmFamily, AlgorithmId, AlgorithmStatus, SecurityCategory};
use pqc_pqc::ml_kem::{
    ALGORITHM_ID, CIPHERTEXT_LENGTH, ENCAPSULATION_KEY_LENGTH, MlKem768Ciphertext,
    MlKem768EncapsulationKey, MlKem768Error, MlKem768Provider, PROVIDER_ID, SHARED_SECRET_LENGTH,
};
use pqc_pqc::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

fn kem_operations() -> ProviderOperations {
    ProviderOperations::none()
        .with(ProviderOperation::KeyGeneration)
        .with(ProviderOperation::EncapsulationKeyImport)
        .with(ProviderOperation::EncapsulationKeyExport)
        .with(ProviderOperation::Encapsulation)
        .with(ProviderOperation::Decapsulation)
}

#[test]
fn provider_declares_metadata_and_all_kem_operations() {
    let provider = MlKem768Provider::new();
    assert_eq!(provider.provider_id(), PROVIDER_ID);
    assert_eq!(provider.availability(), ProviderAvailability::Available);

    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), PROVIDER_ID);
    assert_eq!(descriptor.availability(), ProviderAvailability::Available);
    assert_eq!(descriptor.descriptors().len(), 1);
    let algorithm = descriptor.descriptors()[0].clone();
    assert_eq!(algorithm.id().as_str(), ALGORITHM_ID);
    assert_eq!(algorithm.family(), AlgorithmFamily::KeyEncapsulation);
    assert_eq!(algorithm.class(), AlgorithmClass::PostQuantum);
    assert_eq!(algorithm.category(), Some(SecurityCategory::Category3));
    assert_eq!(algorithm.status(), AlgorithmStatus::Active);
    assert_eq!(descriptor.operation_capabilities().len(), 1);
    assert_eq!(descriptor.operations_for(algorithm.id()), kem_operations());
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::SharedSecretDerivation)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::Signing)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::KeyAgreementPublicKeyExport)
    );

    let unavailable = MlKem768Provider::unavailable().provider_descriptor();
    assert_eq!(
        unavailable.availability(),
        ProviderAvailability::Unavailable
    );
    assert_eq!(
        unavailable.operations_for(algorithm.id()),
        kem_operations(),
        "declared capabilities remain visible even when the provider is unavailable"
    );
    assert_eq!(
        provider.operation_capabilities(&AlgorithmId::new("not-ml-kem").unwrap()),
        ProviderOperations::none()
    );
}

#[test]
fn round_trip_keygen_export_import_encapsulation_and_decapsulation() {
    let provider = MlKem768Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    assert_eq!(
        keypair.encapsulation_key().as_bytes().len(),
        ENCAPSULATION_KEY_LENGTH
    );

    let exported = provider
        .export_encapsulation_key(keypair.encapsulation_key())
        .unwrap();
    assert_eq!(&exported, keypair.encapsulation_key().as_bytes());
    let imported = provider.import_encapsulation_key(&exported).unwrap();
    assert_eq!(&imported, keypair.encapsulation_key());

    let encapsulation = provider.encapsulate(&imported).unwrap();
    assert_eq!(
        encapsulation.ciphertext().as_bytes().len(),
        CIPHERTEXT_LENGTH
    );
    assert_eq!(
        encapsulation.shared_secret().expose_secret().len(),
        SHARED_SECRET_LENGTH
    );

    let recovered = provider
        .decapsulate(keypair.decapsulation_key(), encapsulation.ciphertext())
        .unwrap();
    assert_eq!(
        recovered.expose_secret(),
        encapsulation.shared_secret().expose_secret()
    );

    let (decapsulation_key, encapsulation_key) = keypair.into_parts();
    let second = provider.encapsulate(&encapsulation_key).unwrap();
    let second_recovered = provider
        .decapsulate(&decapsulation_key, second.ciphertext())
        .unwrap();
    assert_eq!(
        second_recovered.expose_secret(),
        second.shared_secret().expose_secret()
    );
}

#[test]
fn malformed_encapsulation_keys_return_typed_errors() {
    let provider = MlKem768Provider::new();
    for length in [
        0usize,
        1,
        ENCAPSULATION_KEY_LENGTH - 1,
        ENCAPSULATION_KEY_LENGTH + 1,
    ] {
        let bytes = vec![0u8; length];
        assert_eq!(
            provider.import_encapsulation_key(&bytes).unwrap_err(),
            MlKem768Error::InvalidEncapsulationKeyLength {
                expected: ENCAPSULATION_KEY_LENGTH,
                actual: length,
            }
        );
        assert_eq!(
            MlKem768EncapsulationKey::from_bytes(&bytes).unwrap_err(),
            MlKem768Error::InvalidEncapsulationKeyLength {
                expected: ENCAPSULATION_KEY_LENGTH,
                actual: length,
            }
        );
    }

    let invalid_encoding = vec![0xffu8; ENCAPSULATION_KEY_LENGTH];
    assert_eq!(
        provider
            .import_encapsulation_key(&invalid_encoding)
            .unwrap_err(),
        MlKem768Error::InvalidEncapsulationKeyEncoding
    );
    assert_eq!(
        MlKem768EncapsulationKey::from_bytes(&invalid_encoding).unwrap_err(),
        MlKem768Error::InvalidEncapsulationKeyEncoding
    );
}

#[test]
fn malformed_ciphertexts_return_typed_length_errors() {
    for length in [0usize, 1, CIPHERTEXT_LENGTH - 1, CIPHERTEXT_LENGTH + 1] {
        let bytes = vec![0u8; length];
        assert_eq!(
            MlKem768Ciphertext::from_bytes(&bytes).unwrap_err(),
            MlKem768Error::InvalidCiphertextLength {
                expected: CIPHERTEXT_LENGTH,
                actual: length,
            }
        );
    }
}

#[test]
fn valid_length_corrupted_ciphertext_uses_implicit_rejection() {
    let provider = MlKem768Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let encapsulation = provider.encapsulate(keypair.encapsulation_key()).unwrap();
    let mut ciphertext_bytes = *encapsulation.ciphertext().as_bytes();
    ciphertext_bytes[CIPHERTEXT_LENGTH - 1] ^= 1;
    let modified = MlKem768Ciphertext::from_bytes(&ciphertext_bytes).unwrap();

    let first = provider
        .decapsulate(keypair.decapsulation_key(), &modified)
        .unwrap();
    let second = provider
        .decapsulate(keypair.decapsulation_key(), &modified)
        .unwrap();
    assert_eq!(first.expose_secret(), second.expose_secret());
    assert_ne!(
        first.expose_secret(),
        encapsulation.shared_secret().expose_secret()
    );
}

#[test]
fn unavailable_provider_fails_all_operations_closed() {
    let available = MlKem768Provider::new();
    let keypair = available.generate_keypair().unwrap();
    let encapsulation = available.encapsulate(keypair.encapsulation_key()).unwrap();

    let unavailable = MlKem768Provider::unavailable();
    assert_eq!(
        unavailable.generate_keypair().unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .import_encapsulation_key(keypair.encapsulation_key().as_bytes())
            .unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .export_encapsulation_key(keypair.encapsulation_key())
            .unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .encapsulate(keypair.encapsulation_key())
            .unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .decapsulate(keypair.decapsulation_key(), encapsulation.ciphertext())
            .unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
}

#[test]
fn secret_types_redact_debug_and_errors() {
    let provider = MlKem768Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let encapsulation = provider.encapsulate(keypair.encapsulation_key()).unwrap();

    let mut secret_hex = String::new();
    for byte in encapsulation.shared_secret().expose_secret() {
        use std::fmt::Write as _;
        write!(&mut secret_hex, "{byte:02x}").unwrap();
    }
    let secret_debug_array = format!("{:?}", encapsulation.shared_secret().expose_secret());

    let decapsulation_debug = format!("{:?}", keypair.decapsulation_key());
    assert_eq!(decapsulation_debug, "MlKem768DecapsulationKey(<redacted>)");
    let shared_debug = format!("{:?}", encapsulation.shared_secret());
    assert_eq!(shared_debug, "MlKem768SharedSecret(<redacted>)");
    let keypair_debug = format!("{keypair:?}");
    let encapsulation_debug = format!("{encapsulation:?}");
    for rendered in [&keypair_debug, &encapsulation_debug] {
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains(&secret_hex));
        assert!(!rendered.contains(&secret_debug_array));
    }
    let ciphertext_debug = format!("{:?}", encapsulation.ciphertext());
    assert_eq!(
        ciphertext_debug,
        format!("MlKem768Ciphertext({CIPHERTEXT_LENGTH} public bytes)")
    );
    let key_debug = format!("{:?}", keypair.encapsulation_key());
    assert_eq!(
        key_debug,
        format!("MlKem768EncapsulationKey({ENCAPSULATION_KEY_LENGTH} public bytes)")
    );

    let error = MlKem768Error::InvalidCiphertextLength {
        expected: CIPHERTEXT_LENGTH,
        actual: 1,
    };
    let error_text = format!("{error} {error:?}");
    assert!(!error_text.contains(&secret_hex));
    assert!(!error_text.contains(&secret_debug_array));
}

#[test]
fn operation_set_preserves_declaration_order_and_membership() {
    let all = ProviderOperations::all();
    assert!(!all.is_empty());
    assert_eq!(
        all.iter().collect::<Vec<_>>(),
        ProviderOperation::ALL.to_vec()
    );
    assert_eq!(
        all.to_string(),
        "key-generation, encapsulation-key-import, encapsulation-key-export, encapsulation, decapsulation, verifying-key-import, verifying-key-export, signing, verification, key-agreement-public-key-import, key-agreement-public-key-export, shared-secret-derivation"
    );
    assert_eq!(
        ProviderOperations::from_operation(ProviderOperation::Encapsulation)
            .union(ProviderOperations::from_operation(
                ProviderOperation::Decapsulation
            ))
            .iter()
            .collect::<Vec<_>>(),
        vec![
            ProviderOperation::Encapsulation,
            ProviderOperation::Decapsulation
        ]
    );
    assert_eq!(ProviderOperations::none().to_string(), "none");
    assert!(
        ProviderOperations::none()
            .with(ProviderOperation::KeyGeneration)
            .contains(ProviderOperation::KeyGeneration)
    );
}

#[cfg(feature = "test-vectors")]
#[test]
fn deterministic_helpers_reproduce_round_trip_with_fixed_inputs() {
    let provider = MlKem768Provider::new();
    let seed = [0x42u8; 64];
    let m = [0x24u8; 32];

    let first = provider.generate_keypair_from_seed(&seed).unwrap();
    let second = provider.generate_keypair_from_seed(&seed).unwrap();
    assert_eq!(first.encapsulation_key(), second.encapsulation_key());

    let encapsulation = provider
        .encapsulate_deterministic(first.encapsulation_key(), &m)
        .unwrap();
    let repeated = provider
        .encapsulate_deterministic(first.encapsulation_key(), &m)
        .unwrap();
    assert_eq!(encapsulation.ciphertext(), repeated.ciphertext());
    assert_eq!(
        encapsulation.shared_secret().expose_secret(),
        repeated.shared_secret().expose_secret()
    );

    let recovered = provider
        .decapsulate(first.decapsulation_key(), encapsulation.ciphertext())
        .unwrap();
    assert_eq!(
        recovered.expose_secret(),
        encapsulation.shared_secret().expose_secret()
    );

    let unavailable = MlKem768Provider::unavailable();
    assert_eq!(
        unavailable.generate_keypair_from_seed(&seed).unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .encapsulate_deterministic(first.encapsulation_key(), &m)
            .unwrap_err(),
        MlKem768Error::ProviderUnavailable
    );
}
