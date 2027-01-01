//! Integration tests for the Ed25519 provider adapter.

use pqc_core::{AlgorithmClass, AlgorithmFamily, AlgorithmId, AlgorithmStatus};
use pqc_pqc::ed25519::{
    ALGORITHM_ID, Ed25519Error, Ed25519Provider, Ed25519Signature, Ed25519VerifyingKey,
    PROVIDER_ID, SIGNATURE_LENGTH, VERIFYING_KEY_LENGTH,
};
use pqc_pqc::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

// Little-endian group order L for Ed25519.
const GROUP_ORDER: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
];

fn signature_operations() -> ProviderOperations {
    ProviderOperations::none()
        .with(ProviderOperation::KeyGeneration)
        .with(ProviderOperation::VerifyingKeyImport)
        .with(ProviderOperation::VerifyingKeyExport)
        .with(ProviderOperation::Signing)
        .with(ProviderOperation::Verification)
}

#[test]
fn provider_declares_metadata_and_signature_operations() {
    let provider = Ed25519Provider::new();
    assert_eq!(provider.provider_id(), PROVIDER_ID);
    assert_eq!(provider.availability(), ProviderAvailability::Available);

    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), PROVIDER_ID);
    assert_eq!(descriptor.availability(), ProviderAvailability::Available);
    assert_eq!(descriptor.descriptors().len(), 1);
    let algorithm = descriptor.descriptors()[0].clone();
    assert_eq!(algorithm.id().as_str(), ALGORITHM_ID);
    assert_eq!(algorithm.family(), AlgorithmFamily::Signature);
    assert_eq!(algorithm.class(), AlgorithmClass::Classical);
    assert_eq!(algorithm.category(), None);
    assert_eq!(algorithm.status(), AlgorithmStatus::Active);
    assert_eq!(descriptor.operation_capabilities().len(), 1);
    assert_eq!(
        descriptor.operations_for(algorithm.id()),
        signature_operations()
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::SharedSecretDerivation)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::Encapsulation)
    );

    let unavailable = Ed25519Provider::unavailable().provider_descriptor();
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
        provider.operation_capabilities(&AlgorithmId::new("not-ed25519").unwrap()),
        ProviderOperations::none()
    );
}

#[test]
fn round_trip_keygen_export_import_sign_and_verify() {
    let provider = Ed25519Provider::new();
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

    let message = b"PQC Ed25519 provider round trip";
    let signature = provider.sign(keypair.signing_key(), message).unwrap();
    assert_eq!(signature.as_bytes().len(), SIGNATURE_LENGTH);
    provider.verify(&imported, message, &signature).unwrap();
    provider
        .verify(keypair.verifying_key(), message, &signature)
        .unwrap();

    let imported_signature = provider.import_signature(signature.as_bytes()).unwrap();
    assert_eq!(&imported_signature, &signature);
    provider
        .verify(keypair.verifying_key(), message, &imported_signature)
        .unwrap();

    let empty_signature = provider.sign(keypair.signing_key(), b"").unwrap();
    provider
        .verify(keypair.verifying_key(), b"", &empty_signature)
        .unwrap();

    let (signing_key, verifying_key) = keypair.into_parts();
    let second = provider.sign(&signing_key, b"second").unwrap();
    assert_eq!(
        provider
            .export_verifying_key(&verifying_key)
            .unwrap()
            .as_slice(),
        exported.as_slice()
    );
    provider.verify(&verifying_key, b"second", &second).unwrap();
}

#[test]
fn modified_message_key_and_signature_are_rejected() {
    let provider = Ed25519Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let other_keypair = provider.generate_keypair().unwrap();
    let message = b"authentic message";
    let signature = provider.sign(keypair.signing_key(), message).unwrap();

    assert_eq!(
        provider
            .verify(keypair.verifying_key(), b"modified message", &signature)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );
    assert_eq!(
        provider
            .verify(other_keypair.verifying_key(), message, &signature)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );

    let other_signature = provider
        .sign(keypair.signing_key(), b"different message")
        .unwrap();
    assert_eq!(
        provider
            .verify(keypair.verifying_key(), message, &other_signature)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );

    let mut corrupted = *signature.as_bytes();
    corrupted[SIGNATURE_LENGTH - 1] ^= 1;
    let corrupted = Ed25519Signature::from_bytes(&corrupted).unwrap();
    assert_eq!(
        provider
            .verify(keypair.verifying_key(), message, &corrupted)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );
    assert!(
        provider
            .verify(keypair.verifying_key(), message, &signature)
            .is_ok()
    );
}

#[test]
fn malformed_verifying_keys_and_signatures_return_typed_errors() {
    let provider = Ed25519Provider::new();
    for length in [
        0usize,
        1,
        VERIFYING_KEY_LENGTH - 1,
        VERIFYING_KEY_LENGTH + 1,
    ] {
        let bytes = vec![0u8; length];
        let expected = Ed25519Error::InvalidVerifyingKeyLength {
            expected: VERIFYING_KEY_LENGTH,
            actual: length,
        };
        assert_eq!(provider.import_verifying_key(&bytes).unwrap_err(), expected);
        assert_eq!(
            Ed25519VerifyingKey::from_bytes(&bytes).unwrap_err(),
            expected
        );
    }

    let mut invalid_encoding = [0u8; VERIFYING_KEY_LENGTH];
    invalid_encoding[0] = 2;
    assert_eq!(
        provider
            .import_verifying_key(&invalid_encoding)
            .unwrap_err(),
        Ed25519Error::InvalidVerifyingKeyEncoding
    );
    assert_eq!(
        Ed25519VerifyingKey::from_bytes(&invalid_encoding).unwrap_err(),
        Ed25519Error::InvalidVerifyingKeyEncoding
    );

    for length in [0usize, 1, SIGNATURE_LENGTH - 1, SIGNATURE_LENGTH + 1] {
        let bytes = vec![0u8; length];
        let expected = Ed25519Error::InvalidSignatureLength {
            expected: SIGNATURE_LENGTH,
            actual: length,
        };
        assert_eq!(provider.import_signature(&bytes).unwrap_err(), expected);
        assert_eq!(Ed25519Signature::from_bytes(&bytes).unwrap_err(), expected);
    }
}

#[test]
fn weak_keys_small_order_r_and_non_canonical_s_are_rejected() {
    let provider = Ed25519Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let message = b"strict verification";
    let signature = provider.sign(keypair.signing_key(), message).unwrap();

    // Edwards identity (small-order point): encoded y=1, sign bit 0.
    let mut identity = [0u8; 32];
    identity[0] = 1;
    let weak_key = provider.import_verifying_key(&identity).unwrap();
    let mut weak_signature = [0u8; SIGNATURE_LENGTH];
    weak_signature[..32].copy_from_slice(&identity);

    let weak_signature = Ed25519Signature::from_bytes(&weak_signature).unwrap();
    assert_eq!(
        provider
            .verify(&weak_key, message, &weak_signature)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );
    assert_eq!(
        provider
            .verify(keypair.verifying_key(), message, &weak_signature)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );

    // Small-order R with an otherwise valid-length signature.
    let mut small_order_r = *signature.as_bytes();
    small_order_r[..32].copy_from_slice(&identity);
    let small_order_r = Ed25519Signature::from_bytes(&small_order_r).unwrap();
    assert_eq!(
        provider
            .verify(keypair.verifying_key(), message, &small_order_r)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );

    // Non-canonical S = S + L, which is congruent modulo the group order L.
    let mut malleated = *signature.as_bytes();
    let mut carry = 0u16;
    for index in 0..32 {
        let sum = u16::from(malleated[32 + index]) + u16::from(GROUP_ORDER[index]) + carry;
        malleated[32 + index] = sum.to_le_bytes()[0];
        carry = sum >> 8;
    }
    assert_eq!(carry, 0, "S + L must fit in 32 bytes");
    assert_ne!(malleated, *signature.as_bytes());
    let malleated = Ed25519Signature::from_bytes(&malleated).unwrap();
    assert_eq!(
        provider
            .verify(keypair.verifying_key(), message, &malleated)
            .unwrap_err(),
        Ed25519Error::InvalidSignature
    );
    assert!(
        provider
            .verify(keypair.verifying_key(), message, &signature)
            .is_ok()
    );
}

#[test]
fn unavailable_provider_fails_all_operations_closed() {
    let available = Ed25519Provider::new();
    let keypair = available.generate_keypair().unwrap();
    let signature = available.sign(keypair.signing_key(), b"message").unwrap();

    let unavailable = Ed25519Provider::unavailable();
    assert_eq!(
        unavailable.generate_keypair().unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .import_verifying_key(keypair.verifying_key().as_bytes())
            .unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .export_verifying_key(keypair.verifying_key())
            .unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .sign(keypair.signing_key(), b"message")
            .unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .import_signature(signature.as_bytes())
            .unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .verify(keypair.verifying_key(), b"message", &signature)
            .unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
}

#[cfg(feature = "test-vectors")]
fn decode_hex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "hex string must have even length");
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = match pair[0] {
                b'0'..=b'9' => pair[0] - b'0',
                b'a'..=b'f' => pair[0] - b'a' + 10,
                b'A'..=b'F' => pair[0] - b'A' + 10,
                other => panic!("invalid hex byte: {other}"),
            };
            let low = match pair[1] {
                b'0'..=b'9' => pair[1] - b'0',
                b'a'..=b'f' => pair[1] - b'a' + 10,
                b'A'..=b'F' => pair[1] - b'A' + 10,
                other => panic!("invalid hex byte: {other}"),
            };
            (high << 4) | low
        })
        .collect()
}

#[cfg(feature = "test-vectors")]
fn array_32(bytes: &[u8]) -> [u8; 32] {
    bytes.try_into().expect("expected 32 bytes")
}

#[cfg(feature = "test-vectors")]
#[test]
fn official_rfc8032_ed25519_vectors_match_adapter() {
    const VECTORS: &str = include_str!("vectors/rfc8032-ed25519.tsv");
    let provider = Ed25519Provider::new();
    let mut rows = 0;

    for line in VECTORS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let columns: Vec<&str> = line.split('\t').collect();
        assert_eq!(columns.len(), 5, "vector row shape");
        let id = columns[0];
        let secret_key = array_32(&decode_hex(columns[1]));
        let public_key = decode_hex(columns[2]);
        let message = decode_hex(columns[3]);
        let expected_signature = decode_hex(columns[4]);

        let keypair = provider
            .generate_keypair_from_seed(&secret_key)
            .expect("seed-based keygen must succeed");
        assert_eq!(
            keypair.verifying_key().as_bytes().as_slice(),
            public_key.as_slice(),
            "verifying key mismatch for {id}"
        );
        let signature = provider
            .sign(keypair.signing_key(), &message)
            .expect("signing must succeed");
        assert_eq!(
            signature.as_bytes().as_slice(),
            expected_signature.as_slice(),
            "signature mismatch for {id}"
        );

        let imported_key = provider.import_verifying_key(&public_key).unwrap();
        let imported_signature = provider.import_signature(&expected_signature).unwrap();
        provider
            .verify(&imported_key, &message, &imported_signature)
            .unwrap();
        rows += 1;
    }
    assert_eq!(rows, 5);
}

#[cfg(feature = "test-vectors")]
#[test]
fn unavailable_provider_rejects_deterministic_seed_helper() {
    let provider = Ed25519Provider::unavailable();
    assert_eq!(
        provider.generate_keypair_from_seed(&[7u8; 32]).unwrap_err(),
        Ed25519Error::ProviderUnavailable
    );
}
