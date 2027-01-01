//! Demonstrates the vetted X25519 and Ed25519 provider adapters together with
//! orchestration planning's distinction between metadata-only providers,
//! declared capabilities, availability, and executable operations.
//!
//! The adapters delegate classical key agreement and signatures to the pinned
//! `dalek` crates. This is a pre-alpha engineering example: it is not
//! independently audited, is not production-ready, and does not implement a
//! communication protocol, key derivation, hybrid combiner, or key storage.
//! Secret key material and shared-secret values are never printed.

use pqc_sdk::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x25519 = X25519Provider::new();
    let key_agreement_request = CryptographicRequest::new(
        AlgorithmFamily::KeyAgreement,
        SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm),
        SecurityRequirements::new(PolicyPosture::ClassicalOnly, None),
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let key_agreement_plan = Orchestrator::new()
        .with_provider(&x25519)
        .plan(&key_agreement_request)?;
    assert_eq!(key_agreement_plan.configuration().id().as_str(), "x25519");
    for operation in [
        ProviderOperation::KeyGeneration,
        ProviderOperation::KeyAgreementPublicKeyImport,
        ProviderOperation::KeyAgreementPublicKeyExport,
        ProviderOperation::SharedSecretDerivation,
    ] {
        assert!(
            key_agreement_plan
                .executable_operations()
                .contains(operation)
        );
    }
    println!(
        "x25519 plan: configuration={} executable-operations=[{}]",
        key_agreement_plan.configuration().id(),
        key_agreement_plan.executable_operations()
    );

    let alice = x25519.generate_keypair()?;
    let bob = x25519.generate_keypair()?;
    let alice_public_bytes = x25519.export_public_key(alice.public_key())?;
    let alice_public_imported = x25519.import_public_key(&alice_public_bytes)?;
    let alice_shared = x25519.derive_shared_secret(alice.secret_key(), bob.public_key())?;
    let bob_shared = x25519.derive_shared_secret(bob.secret_key(), &alice_public_imported)?;
    assert_eq!(alice_shared.expose_secret(), bob_shared.expose_secret());
    println!(
        "x25519 round trip succeeded: public-key={} bytes shared-secret={} bytes (value not printed)",
        alice_public_bytes.len(),
        alice_shared.expose_secret().len()
    );

    let ed25519 = Ed25519Provider::new();
    let signature_request = CryptographicRequest::new(
        AlgorithmFamily::Signature,
        SecurityContext::new(DataClassification::Internal, RetentionHorizon::LongTerm),
        SecurityRequirements::new(PolicyPosture::ClassicalOnly, None),
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let signature_plan = Orchestrator::new()
        .with_provider(&ed25519)
        .plan(&signature_request)?;
    assert_eq!(signature_plan.configuration().id().as_str(), "ed25519");
    for operation in [
        ProviderOperation::KeyGeneration,
        ProviderOperation::VerifyingKeyImport,
        ProviderOperation::VerifyingKeyExport,
        ProviderOperation::Signing,
        ProviderOperation::Verification,
    ] {
        assert!(signature_plan.executable_operations().contains(operation));
    }
    println!(
        "ed25519 plan: configuration={} executable-operations=[{}]",
        signature_plan.configuration().id(),
        signature_plan.executable_operations()
    );

    let keypair = ed25519.generate_keypair()?;
    let verifying_bytes = ed25519.export_verifying_key(keypair.verifying_key())?;
    let verifying_key = ed25519.import_verifying_key(&verifying_bytes)?;
    let message = b"PQC classical providers example";
    let signature = ed25519.sign(keypair.signing_key(), message)?;
    ed25519.verify(&verifying_key, message, &signature)?;
    println!(
        "ed25519 round trip succeeded: verifying-key={} bytes signature={} bytes message={} bytes",
        verifying_bytes.len(),
        signature.as_bytes().len(),
        message.len()
    );

    match ed25519.verify(&verifying_key, b"modified", &signature) {
        Ok(()) => return Err("a modified message must not verify".into()),
        Err(Ed25519Error::InvalidSignature) => {
            println!("modified message rejected with typed InvalidSignature");
        }
        Err(error) => return Err(error.into()),
    }

    let unavailable = X25519Provider::unavailable();
    match Orchestrator::new()
        .with_provider(&unavailable)
        .plan(&key_agreement_request)
    {
        Ok(_) => return Err("an unavailable provider must not be planned".into()),
        Err(error) => println!("unavailable provider plan rejected: {error}"),
    }

    println!(
        "note: this example performs real X25519 and Ed25519 provider operations but \
         remains pre-alpha, unaudited, not a protocol, and not a production-ready integration."
    );
    Ok(())
}
