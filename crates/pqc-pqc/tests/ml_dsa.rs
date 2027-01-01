//! Integration tests for the ML-DSA-65 provider adapter.

use pqc_core::{AlgorithmClass, AlgorithmFamily, AlgorithmId, AlgorithmStatus, SecurityCategory};
#[cfg(feature = "test-vectors")]
use pqc_pqc::ml_dsa::SIGNING_KEY_SEED_LENGTH;
use pqc_pqc::ml_dsa::{
    ALGORITHM_ID, MAX_CONTEXT_LENGTH, MlDsa65Error, MlDsa65Provider, MlDsa65Signature,
    MlDsa65VerifyingKey, PROVIDER_ID, SIGNATURE_LENGTH, VERIFYING_KEY_LENGTH,
};
use pqc_pqc::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

fn signature_operations() -> ProviderOperations {
    ProviderOperations::none()
        .with(ProviderOperation::KeyGeneration)
        .with(ProviderOperation::VerifyingKeyImport)
        .with(ProviderOperation::VerifyingKeyExport)
        .with(ProviderOperation::Signing)
        .with(ProviderOperation::Verification)
}

#[test]
fn provider_declares_metadata_and_all_signature_operations() {
    let provider = MlDsa65Provider::new();
    assert_eq!(provider.provider_id(), PROVIDER_ID);
    assert_eq!(provider.availability(), ProviderAvailability::Available);

    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), PROVIDER_ID);
    assert_eq!(descriptor.availability(), ProviderAvailability::Available);
    assert_eq!(descriptor.descriptors().len(), 1);
    let algorithm = descriptor.descriptors()[0].clone();
    assert_eq!(algorithm.id().as_str(), ALGORITHM_ID);
    assert_eq!(algorithm.family(), AlgorithmFamily::Signature);
    assert_eq!(algorithm.class(), AlgorithmClass::PostQuantum);
    assert_eq!(algorithm.category(), Some(SecurityCategory::Category3));
    assert_eq!(algorithm.status(), AlgorithmStatus::Active);
    assert_eq!(descriptor.operation_capabilities().len(), 1);
    assert_eq!(
        descriptor.operations_for(algorithm.id()),
        signature_operations()
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::Encapsulation)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::Decapsulation)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::SharedSecretDerivation)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::KeyAgreementPublicKeyImport)
    );

    let unavailable = MlDsa65Provider::unavailable().provider_descriptor();
    assert_eq!(
        unavailable.availability(),
        ProviderAvailability::Unavailable
    );
    assert_eq!(
        unavailable.operations_for(algorithm.id()),
        signature_operations(),
        "declared capabilities remain visible even when the provider is unavailable"
    );
    assert_eq!(
        provider.operation_capabilities(&AlgorithmId::new("not-ml-dsa").unwrap()),
        ProviderOperations::none()
    );
}

#[test]
fn ml_kem_provider_does_not_claim_signature_operations() {
    let provider = pqc_pqc::ml_kem::MlKem768Provider::new();
    let capabilities =
        provider.operation_capabilities(&pqc_pqc::ml_kem::MlKem768Provider::algorithm_id());
    assert!(capabilities.contains(ProviderOperation::Encapsulation));
    assert!(!capabilities.contains(ProviderOperation::Signing));
    assert!(!capabilities.contains(ProviderOperation::Verification));
    assert!(!capabilities.contains(ProviderOperation::VerifyingKeyImport));
    assert!(!capabilities.contains(ProviderOperation::VerifyingKeyExport));
}

#[test]
fn round_trip_keygen_export_import_sign_and_verify() {
    let provider = MlDsa65Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    assert_eq!(
        keypair.verifying_key().as_bytes().len(),
        VERIFYING_KEY_LENGTH
    );

    let exported = provider
        .export_verifying_key(keypair.verifying_key())
        .unwrap();
    assert_eq!(&exported, keypair.verifying_key().as_bytes());
    let imported = provider.import_verifying_key(&exported).unwrap();
    assert_eq!(&imported, keypair.verifying_key());

    let message = b"PQC ML-DSA-65 provider round trip";
    let signature = provider
        .sign(keypair.signing_key(), message, b"context")
        .unwrap();
    assert_eq!(signature.as_bytes().len(), SIGNATURE_LENGTH);
    provider
        .verify(&imported, message, b"context", &signature)
        .unwrap();
    provider
        .verify(keypair.verifying_key(), message, b"context", &signature)
        .unwrap();

    let empty_signature = provider.sign(keypair.signing_key(), message, b"").unwrap();
    provider
        .verify(keypair.verifying_key(), message, b"", &empty_signature)
        .unwrap();

    let max_context = vec![0x5Au8; MAX_CONTEXT_LENGTH];
    let max_signature = provider
        .sign(keypair.signing_key(), message, &max_context)
        .unwrap();
    provider
        .verify(
            keypair.verifying_key(),
            message,
            &max_context,
            &max_signature,
        )
        .unwrap();

    let (signing_key, verifying_key) = keypair.into_parts();
    let second = provider.sign(&signing_key, b"second", b"ctx").unwrap();
    assert_eq!(
        provider
            .export_verifying_key(&verifying_key)
            .unwrap()
            .as_slice(),
        exported.as_slice()
    );
    provider
        .verify(&verifying_key, b"second", b"ctx", &second)
        .unwrap();
}

#[test]
fn modified_message_context_key_and_signature_are_rejected() {
    let provider = MlDsa65Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let other_keypair = provider.generate_keypair().unwrap();
    let message = b"authentic message";
    let context = b"authentic context";
    let signature = provider
        .sign(keypair.signing_key(), message, context)
        .unwrap();

    assert_eq!(
        provider
            .verify(
                keypair.verifying_key(),
                b"modified message",
                context,
                &signature
            )
            .unwrap_err(),
        MlDsa65Error::InvalidSignature
    );
    assert_eq!(
        provider
            .verify(
                keypair.verifying_key(),
                message,
                b"modified context",
                &signature,
            )
            .unwrap_err(),
        MlDsa65Error::InvalidSignature
    );
    assert_eq!(
        provider
            .verify(other_keypair.verifying_key(), message, context, &signature)
            .unwrap_err(),
        MlDsa65Error::InvalidSignature
    );

    let other_signature = provider
        .sign(keypair.signing_key(), b"different message", context)
        .unwrap();
    assert_eq!(
        provider
            .verify(keypair.verifying_key(), message, context, &other_signature)
            .unwrap_err(),
        MlDsa65Error::InvalidSignature
    );

    let mut corrupted = *signature.as_bytes();
    corrupted[SIGNATURE_LENGTH - 1] ^= 1;
    match MlDsa65Signature::from_bytes(&corrupted) {
        Ok(corrupted) => assert_eq!(
            provider
                .verify(keypair.verifying_key(), message, context, &corrupted)
                .unwrap_err(),
            MlDsa65Error::InvalidSignature
        ),
        Err(error) => assert_eq!(error, MlDsa65Error::InvalidSignatureEncoding),
    }
    assert!(
        provider
            .verify(keypair.verifying_key(), message, context, &signature)
            .is_ok()
    );
}

#[test]
fn malformed_verifying_keys_and_signatures_return_typed_errors() {
    let provider = MlDsa65Provider::new();
    for length in [
        0usize,
        1,
        VERIFYING_KEY_LENGTH - 1,
        VERIFYING_KEY_LENGTH + 1,
    ] {
        let bytes = vec![0u8; length];
        let expected = MlDsa65Error::InvalidVerifyingKeyLength {
            expected: VERIFYING_KEY_LENGTH,
            actual: length,
        };
        assert_eq!(provider.import_verifying_key(&bytes).unwrap_err(), expected);
        assert_eq!(
            MlDsa65VerifyingKey::from_bytes(&bytes).unwrap_err(),
            expected
        );
    }

    let keypair = provider.generate_keypair().unwrap();
    let signature = provider
        .sign(keypair.signing_key(), b"message", b"")
        .unwrap();
    for length in [0usize, 1, SIGNATURE_LENGTH - 1, SIGNATURE_LENGTH + 1] {
        let bytes = vec![0u8; length];
        let expected = MlDsa65Error::InvalidSignatureLength {
            expected: SIGNATURE_LENGTH,
            actual: length,
        };
        assert_eq!(provider.import_signature(&bytes).unwrap_err(), expected);
        assert_eq!(MlDsa65Signature::from_bytes(&bytes).unwrap_err(), expected);
    }

    let invalid_encoding = vec![0xFFu8; SIGNATURE_LENGTH];
    assert_eq!(
        MlDsa65Signature::from_bytes(&invalid_encoding).unwrap_err(),
        MlDsa65Error::InvalidSignatureEncoding
    );
    assert_eq!(
        provider.import_signature(&invalid_encoding).unwrap_err(),
        MlDsa65Error::InvalidSignatureEncoding
    );

    let zero_key = MlDsa65VerifyingKey::from_bytes(&[0u8; VERIFYING_KEY_LENGTH]).unwrap();
    assert_eq!(
        provider
            .verify(&zero_key, b"message", b"", &signature)
            .unwrap_err(),
        MlDsa65Error::InvalidSignature
    );
}

#[test]
fn context_length_boundary_and_provider_unavailable_fail_closed() {
    let available = MlDsa65Provider::new();
    let keypair = available.generate_keypair().unwrap();
    let signature = available
        .sign(keypair.signing_key(), b"message", b"")
        .unwrap();
    let long_context = vec![0u8; MAX_CONTEXT_LENGTH + 1];
    let expected_context_error = MlDsa65Error::InvalidContextLength {
        maximum: MAX_CONTEXT_LENGTH,
        actual: MAX_CONTEXT_LENGTH + 1,
    };
    assert_eq!(
        available
            .sign(keypair.signing_key(), b"message", &long_context)
            .unwrap_err(),
        expected_context_error
    );
    assert_eq!(
        available
            .verify(
                keypair.verifying_key(),
                b"message",
                &long_context,
                &signature
            )
            .unwrap_err(),
        expected_context_error
    );

    let unavailable = MlDsa65Provider::unavailable();
    assert_eq!(
        unavailable.generate_keypair().unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .import_verifying_key(keypair.verifying_key().as_bytes())
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .export_verifying_key(keypair.verifying_key())
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .sign(keypair.signing_key(), b"message", b"")
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .import_signature(signature.as_bytes())
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .verify(keypair.verifying_key(), b"message", b"", &signature)
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
}

#[test]
fn secret_types_redact_debug_and_errors() {
    let provider = MlDsa65Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let signature = provider
        .sign(keypair.signing_key(), b"message", b"")
        .unwrap();

    let signing_debug = format!("{:?}", keypair.signing_key());
    assert_eq!(signing_debug, "MlDsa65SigningKey(<redacted>)");
    let keypair_debug = format!("{keypair:?}");
    assert!(keypair_debug.contains("MlDsa65SigningKey(<redacted>)"));
    assert!(!keypair_debug.contains("seed"));

    let verifying_debug = format!("{:?}", keypair.verifying_key());
    assert_eq!(
        verifying_debug,
        format!("MlDsa65VerifyingKey({VERIFYING_KEY_LENGTH} public bytes)")
    );
    let signature_debug = format!("{signature:?}");
    assert_eq!(
        signature_debug,
        format!("MlDsa65Signature({SIGNATURE_LENGTH} public bytes)")
    );

    let error = MlDsa65Error::InvalidContextLength {
        maximum: MAX_CONTEXT_LENGTH,
        actual: MAX_CONTEXT_LENGTH + 1,
    };
    let error_text = format!("{error} {error:?}");
    assert!(error_text.contains("context"));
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
    assert!(all.contains(ProviderOperation::Signing));
    assert!(all.contains(ProviderOperation::Verification));
    assert!(all.contains(ProviderOperation::VerifyingKeyImport));
    assert!(all.contains(ProviderOperation::VerifyingKeyExport));
    assert_eq!(
        ProviderOperations::from_operation(ProviderOperation::Signing)
            .union(ProviderOperations::from_operation(
                ProviderOperation::Verification
            ))
            .iter()
            .collect::<Vec<_>>(),
        vec![ProviderOperation::Signing, ProviderOperation::Verification]
    );
    assert_eq!(ProviderOperations::none().to_string(), "none");
}

#[cfg(feature = "test-vectors")]
#[test]
fn deterministic_helpers_reproduce_round_trip_with_fixed_inputs() {
    let provider = MlDsa65Provider::new();
    let seed = [0x42u8; SIGNING_KEY_SEED_LENGTH];
    let randomness = [0x24u8; 32];

    let first = provider.generate_keypair_from_seed(&seed).unwrap();
    let second = provider.generate_keypair_from_seed(&seed).unwrap();
    assert_eq!(first.verifying_key(), second.verifying_key());

    let message = b"fixed-input message";
    let context = b"fixed context";
    let deterministic = provider
        .sign_deterministic(first.signing_key(), message, context)
        .unwrap();
    let repeated_deterministic = provider
        .sign_deterministic(second.signing_key(), message, context)
        .unwrap();
    assert_eq!(deterministic, repeated_deterministic);
    provider
        .verify(first.verifying_key(), message, context, &deterministic)
        .unwrap();

    let randomized = provider
        .sign_with_fixed_randomness(first.signing_key(), message, context, &randomness)
        .unwrap();
    let repeated_randomized = provider
        .sign_with_fixed_randomness(second.signing_key(), message, context, &randomness)
        .unwrap();
    assert_eq!(randomized, repeated_randomized);
    assert_ne!(randomized, deterministic);
    provider
        .verify(first.verifying_key(), message, context, &randomized)
        .unwrap();

    let unavailable = MlDsa65Provider::unavailable();
    assert_eq!(
        unavailable.generate_keypair_from_seed(&seed).unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .sign_deterministic(first.signing_key(), message, context)
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .sign_with_fixed_randomness(first.signing_key(), message, context, &randomness)
            .unwrap_err(),
        MlDsa65Error::ProviderUnavailable
    );
}
