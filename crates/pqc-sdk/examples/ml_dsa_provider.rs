//! Demonstrates the vetted ML-DSA-65 provider adapter together with
//! orchestration planning's distinction between metadata-only providers,
//! declared capabilities, availability, and executable operations.
//!
//! The adapter delegates pure external ML-DSA to the pinned `RustCrypto`
//! `ml-dsa` crate. This is a pre-alpha engineering example: it is not
//! independently audited, is not production-ready, and does not implement a
//! communication protocol, peer authentication, pre-hash signing, or key
//! storage. Secret key material is never printed.

use pqc_sdk::prelude::*;
use pqc_testkit::{TestProvider, descriptor};

fn request() -> CryptographicRequest {
    CryptographicRequest::new(
        AlgorithmFamily::Signature,
        SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm),
        SecurityRequirements::new(
            PolicyPosture::PostQuantumPreferred,
            Some(SecurityCategory::Category3),
        ),
        SupportedCapabilities::all(),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request = request();
    let provider = MlDsa65Provider::new();

    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&request)?;
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::KeyGeneration)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::VerifyingKeyImport)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::VerifyingKeyExport)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Signing)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Verification)
    );
    assert!(
        !plan
            .executable_operations()
            .contains(ProviderOperation::Encapsulation)
    );
    println!(
        "real provider plan: configuration={} executable-operations=[{}]",
        plan.configuration().id(),
        plan.executable_operations()
    );

    let metadata_only = TestProvider::with_id(
        "metadata-fixture",
        [descriptor(
            "ml-dsa-65",
            AlgorithmFamily::Signature,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        )],
    );
    let metadata_plan = Orchestrator::new()
        .with_provider(&metadata_only)
        .plan(&request)?;
    assert!(metadata_plan.executable_operations().is_empty());
    println!(
        "metadata-only fixture plan: configuration={} executable-operations=[{}]",
        metadata_plan.configuration().id(),
        metadata_plan.executable_operations()
    );

    let keypair = provider.generate_keypair()?;
    let exported = provider.export_verifying_key(keypair.verifying_key())?;
    let imported = provider.import_verifying_key(&exported)?;
    let message = b"PQC ML-DSA-65 provider example message";
    let context = b"example context";
    let signature = provider.sign(keypair.signing_key(), message, context)?;
    provider.verify(&imported, message, context, &signature)?;
    println!(
        "ml-dsa-65 round trip succeeded: verifying-key={} bytes signature={} bytes message={} bytes",
        exported.len(),
        signature.as_bytes().len(),
        message.len()
    );

    match provider.verify(&imported, b"different message", context, &signature) {
        Ok(()) => return Err("a modified message must not verify".into()),
        Err(MlDsa65Error::InvalidSignature) => {
            println!("modified message rejected with typed InvalidSignature");
        }
        Err(error) => return Err(error.into()),
    }

    let unavailable = MlDsa65Provider::unavailable();
    match Orchestrator::new()
        .with_provider(&unavailable)
        .plan(&request)
    {
        Ok(_) => return Err("an unavailable provider must not be planned".into()),
        Err(error) => {
            println!("unavailable provider plan rejected: {error}");
        }
    }
    match unavailable.generate_keypair() {
        Ok(_) => return Err("an unavailable provider must not generate keys".into()),
        Err(error) => {
            println!("unavailable provider operation failed closed: {error}");
        }
    }

    println!(
        "note: this example performs real ML-DSA-65 provider operations but remains \
         pre-alpha, unaudited, and not a protocol or production-ready integration."
    );
    Ok(())
}
