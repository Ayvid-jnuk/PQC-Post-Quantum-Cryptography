//! Unit tests for Ed25519 randomness-failure mapping and redaction.

use super::*;

#[test]
fn randomness_failure_maps_to_typed_error() {
    let result = Ed25519Provider::generate_keypair_with(|bytes| {
        bytes.fill(0xAA);
        Err(getrandom::Error::UNEXPECTED)
    });
    assert!(matches!(result, Err(Ed25519Error::RandomnessUnavailable)));
}

#[test]
fn generated_keypair_redacts_secret_material() {
    let provider = Ed25519Provider::new();
    let keypair = provider.generate_keypair().unwrap();
    let message = b"redaction test";
    let signature = provider.sign(keypair.signing_key(), message).unwrap();

    assert!(format!("{:?}", keypair.signing_key()).contains("redacted"));
    let pair_debug = format!("{keypair:?}");
    assert!(pair_debug.contains("Ed25519KeyPair"));
    assert!(pair_debug.contains("redacted"));
    assert!(!pair_debug.contains(&format!("{:?}", keypair.verifying_key().as_bytes())));
    assert!(!format!("{signature:?}").contains("redacted"));
    provider
        .verify(keypair.verifying_key(), message, &signature)
        .unwrap();
}
