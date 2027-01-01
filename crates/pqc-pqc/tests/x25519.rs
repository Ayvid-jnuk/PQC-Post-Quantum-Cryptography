//! Integration tests for the X25519 provider adapter.

use pqc_core::{AlgorithmClass, AlgorithmFamily, AlgorithmId, AlgorithmStatus};
use pqc_pqc::x25519::{
    ALGORITHM_ID, PROVIDER_ID, PUBLIC_KEY_LENGTH, SECRET_KEY_LENGTH, SHARED_SECRET_LENGTH,
    X25519Error, X25519Provider, X25519PublicKey,
};
use pqc_pqc::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

fn key_agreement_operations() -> ProviderOperations {
    ProviderOperations::none()
        .with(ProviderOperation::KeyGeneration)
        .with(ProviderOperation::KeyAgreementPublicKeyImport)
        .with(ProviderOperation::KeyAgreementPublicKeyExport)
        .with(ProviderOperation::SharedSecretDerivation)
}

#[test]
fn provider_declares_metadata_and_key_agreement_operations() {
    let provider = X25519Provider::new();
    assert_eq!(provider.provider_id(), PROVIDER_ID);
    assert_eq!(provider.availability(), ProviderAvailability::Available);

    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), PROVIDER_ID);
    assert_eq!(descriptor.availability(), ProviderAvailability::Available);
    assert_eq!(descriptor.descriptors().len(), 1);
    let algorithm = descriptor.descriptors()[0].clone();
    assert_eq!(algorithm.id().as_str(), ALGORITHM_ID);
    assert_eq!(algorithm.family(), AlgorithmFamily::KeyAgreement);
    assert_eq!(algorithm.class(), AlgorithmClass::Classical);
    assert_eq!(algorithm.category(), None);
    assert_eq!(algorithm.status(), AlgorithmStatus::Active);
    assert_eq!(descriptor.operation_capabilities().len(), 1);
    assert_eq!(
        descriptor.operations_for(algorithm.id()),
        key_agreement_operations()
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::Encapsulation)
    );
    assert!(
        !descriptor
            .operations_for(algorithm.id())
            .contains(ProviderOperation::Signing)
    );

    let unavailable = X25519Provider::unavailable().provider_descriptor();
    assert_eq!(
        unavailable.availability(),
        ProviderAvailability::Unavailable
    );
    assert_eq!(
        unavailable.operations_for(algorithm.id()),
        key_agreement_operations(),
        "declared capabilities remain visible even when the provider is unavailable"
    );
    assert_eq!(
        provider.operation_capabilities(&AlgorithmId::new("not-x25519").unwrap()),
        ProviderOperations::none()
    );
}

#[test]
fn round_trip_keygen_export_import_and_shared_secret_derivation() {
    let provider = X25519Provider::new();
    let alice = provider.generate_keypair().unwrap();
    let bob = provider.generate_keypair().unwrap();
    assert_eq!(alice.public_key().as_bytes().len(), PUBLIC_KEY_LENGTH);

    let exported = provider.export_public_key(alice.public_key()).unwrap();
    assert_eq!(&exported, alice.public_key().as_bytes());
    let imported = provider.import_public_key(&exported).unwrap();
    assert_eq!(&imported, alice.public_key());

    let alice_shared = provider
        .derive_shared_secret(alice.secret_key(), bob.public_key())
        .unwrap();
    let bob_shared = provider
        .derive_shared_secret(bob.secret_key(), alice.public_key())
        .unwrap();
    assert_eq!(alice_shared.expose_secret(), bob_shared.expose_secret());
    assert_eq!(alice_shared.expose_secret().len(), SHARED_SECRET_LENGTH);

    let other = provider.generate_keypair().unwrap();
    let other_shared = provider
        .derive_shared_secret(alice.secret_key(), other.public_key())
        .unwrap();
    assert_ne!(alice_shared.expose_secret(), other_shared.expose_secret());

    let (alice_secret, alice_public) = alice.into_parts();
    assert_eq!(&alice_public, &imported);
    let repeated = provider
        .derive_shared_secret(&alice_secret, bob.public_key())
        .unwrap();
    assert_eq!(repeated.expose_secret(), alice_shared.expose_secret());
}

#[test]
fn malformed_public_keys_return_typed_length_errors() {
    let provider = X25519Provider::new();
    for length in [
        0usize,
        1,
        PUBLIC_KEY_LENGTH - 1,
        PUBLIC_KEY_LENGTH + 1,
        SECRET_KEY_LENGTH + 16,
    ] {
        let bytes = vec![0u8; length];
        assert_eq!(
            provider.import_public_key(&bytes).unwrap_err(),
            X25519Error::InvalidPublicKeyLength {
                expected: PUBLIC_KEY_LENGTH,
                actual: length,
            }
        );
        assert_eq!(
            X25519PublicKey::from_bytes(&bytes).unwrap_err(),
            X25519Error::InvalidPublicKeyLength {
                expected: PUBLIC_KEY_LENGTH,
                actual: length,
            }
        );
    }
}

#[test]
fn non_contributory_low_order_peer_keys_fail_closed() {
    let provider = X25519Provider::new();
    let local = provider.generate_keypair().unwrap();
    let low_order_points: [[u8; PUBLIC_KEY_LENGTH]; 7] = [
        [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ],
        [
            0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ],
        [
            0xe0, 0xeb, 0x7a, 0x7c, 0x3b, 0x41, 0xb8, 0xae, 0x16, 0x56, 0xe3, 0xfa, 0xf1, 0x9f,
            0xc4, 0x6a, 0xda, 0x09, 0x8d, 0xeb, 0x9c, 0x32, 0xb1, 0xfd, 0x86, 0x62, 0x05, 0x16,
            0x5f, 0x49, 0xb8, 0x00,
        ],
        [
            0x5f, 0x9c, 0x95, 0xbc, 0xa3, 0x50, 0x8c, 0x24, 0xb1, 0xd0, 0xb1, 0x55, 0x9c, 0x83,
            0xef, 0x5b, 0x04, 0x44, 0x5c, 0xc4, 0x58, 0x1c, 0x8e, 0x86, 0xd8, 0x22, 0x4e, 0xdd,
            0xd0, 0x9f, 0x11, 0x57,
        ],
        [
            0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0x7f,
        ],
        [
            0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0x7f,
        ],
        [
            0xee, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0x7f,
        ],
    ];

    for point in low_order_points {
        let peer = provider.import_public_key(&point).unwrap();
        assert_eq!(
            provider
                .derive_shared_secret(local.secret_key(), &peer)
                .unwrap_err(),
            X25519Error::NonContributorySharedSecret
        );
    }
}

#[test]
fn unavailable_provider_fails_all_operations_closed() {
    let available = X25519Provider::new();
    let alice = available.generate_keypair().unwrap();
    let bob = available.generate_keypair().unwrap();

    let unavailable = X25519Provider::unavailable();
    assert_eq!(
        unavailable.generate_keypair().unwrap_err(),
        X25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .import_public_key(bob.public_key().as_bytes())
            .unwrap_err(),
        X25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .export_public_key(alice.public_key())
            .unwrap_err(),
        X25519Error::ProviderUnavailable
    );
    assert_eq!(
        unavailable
            .derive_shared_secret(alice.secret_key(), bob.public_key())
            .unwrap_err(),
        X25519Error::ProviderUnavailable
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
fn official_rfc7748_scalar_mult_vectors_match_adapter() {
    const VECTORS: &str = include_str!("vectors/rfc7748-x25519.tsv");
    let provider = X25519Provider::new();
    let mut rows = 0;

    for line in VECTORS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let columns: Vec<&str> = line.split('\t').collect();
        assert_eq!(columns.len(), 5, "vector row shape");
        let id = columns[0];
        let iterations: usize = columns[1].parse().expect("iteration count");
        let scalar = array_32(&decode_hex(columns[2]));
        let u = array_32(&decode_hex(columns[3]));
        let expected = array_32(&decode_hex(columns[4]));

        let mut k = scalar;
        let mut current_u = u;
        for _ in 0..iterations {
            let keypair = provider.keypair_from_secret_bytes(&k).unwrap();
            let peer = provider.import_public_key(&current_u).unwrap();
            let next = provider
                .derive_shared_secret(keypair.secret_key(), &peer)
                .unwrap();
            let next = *next.expose_secret();
            current_u = k;
            k = next;
        }
        assert_eq!(k, expected, "output mismatch for {id}");
        rows += 1;
    }
    assert_eq!(rows, 4);
}

#[cfg(feature = "test-vectors")]
#[test]
fn official_rfc7748_diffie_hellman_vector_matches_adapter() {
    const VECTORS: &str = include_str!("vectors/rfc7748-x25519-dh.tsv");
    let provider = X25519Provider::new();
    let mut rows = 0;

    for line in VECTORS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let columns: Vec<&str> = line.split('\t').collect();
        assert_eq!(columns.len(), 6, "vector row shape");
        let id = columns[0];
        let alice_private = array_32(&decode_hex(columns[1]));
        let alice_public_expected = array_32(&decode_hex(columns[2]));
        let bob_private = array_32(&decode_hex(columns[3]));
        let bob_public_expected = array_32(&decode_hex(columns[4]));
        let shared_expected = array_32(&decode_hex(columns[5]));

        let alice = provider.keypair_from_secret_bytes(&alice_private).unwrap();
        let bob = provider.keypair_from_secret_bytes(&bob_private).unwrap();
        assert_eq!(
            provider.export_public_key(alice.public_key()).unwrap(),
            alice_public_expected,
            "Alice public key mismatch for {id}"
        );
        assert_eq!(
            provider.export_public_key(bob.public_key()).unwrap(),
            bob_public_expected,
            "Bob public key mismatch for {id}"
        );

        let alice_shared = provider
            .derive_shared_secret(alice.secret_key(), bob.public_key())
            .unwrap();
        let bob_shared = provider
            .derive_shared_secret(bob.secret_key(), alice.public_key())
            .unwrap();
        assert_eq!(*alice_shared.expose_secret(), shared_expected);
        assert_eq!(*bob_shared.expose_secret(), shared_expected);
        rows += 1;
    }
    assert_eq!(rows, 1);
}

#[cfg(feature = "test-vectors")]
#[test]
fn unavailable_provider_rejects_deterministic_keypair_helper() {
    let provider = X25519Provider::unavailable();
    assert_eq!(
        provider
            .keypair_from_secret_bytes(&[7u8; SECRET_KEY_LENGTH])
            .unwrap_err(),
        X25519Error::ProviderUnavailable
    );
}
