//! Unit tests for X25519 randomness-failure mapping and redaction.

use super::*;

#[test]
fn randomness_failure_maps_to_typed_error() {
    let result = X25519Provider::generate_keypair_with(|bytes| {
        bytes.fill(0xAA);
        Err(getrandom::Error::UNEXPECTED)
    });
    assert!(matches!(result, Err(X25519Error::RandomnessUnavailable)));
}

#[test]
fn generated_keypair_and_shared_secret_redact_secret_material() {
    let provider = X25519Provider::new();
    let alice = provider.generate_keypair().unwrap();
    let bob = provider.generate_keypair().unwrap();
    let shared = provider
        .derive_shared_secret(alice.secret_key(), bob.public_key())
        .unwrap();

    assert!(format!("{:?}", alice.secret_key()).contains("redacted"));
    assert!(format!("{shared:?}").contains("redacted"));
    let pair_debug = format!("{alice:?}");
    assert!(pair_debug.contains("X25519KeyPair"));
    assert!(pair_debug.contains("redacted"));
    assert!(!pair_debug.contains(&format!("{:02x?}", alice.public_key().as_bytes())));
    assert!(!format!("{shared:?}").contains(&format!("{:02x?}", shared.expose_secret())));
}

#[test]
fn generated_public_key_matches_rfc7748_base_point_derivation_shape() {
    let provider = X25519Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    assert_eq!(keypair.public_key().as_bytes().len(), PUBLIC_KEY_LENGTH);
    assert_eq!(
        provider.export_public_key(keypair.public_key()).unwrap(),
        *keypair.public_key().as_bytes()
    );
}
