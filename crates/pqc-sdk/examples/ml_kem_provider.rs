//! Demonstrates the vetted ML-KEM-768 provider adapter together with
//! orchestration planning's distinction between metadata-only providers,
//! declared capabilities, availability, and executable operations.
//!
//! The adapter delegates ML-KEM to the pinned `RustCrypto` `ml-kem` crate.
//! This is a pre-alpha engineering example: it is not independently audited,
//! is not production-ready, and does not implement a communication protocol or
//! peer authentication. Shared-secret values are never printed.

use pqc_sdk::prelude::*;
use pqc_testkit::{TestProvider, descriptor};

fn request() -> CryptographicRequest {
    CryptographicRequest::new(
        AlgorithmFamily::KeyEncapsulation,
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
    let provider = MlKem768Provider::new();

    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&request)?;
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::KeyGeneration)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Encapsulation)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Decapsulation)
    );
    println!(
        "real provider plan: configuration={} executable-operations=[{}]",
        plan.configuration().id(),
        plan.executable_operations()
    );

    let metadata_only = TestProvider::with_id(
        "metadata-fixture",
        [descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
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
    let exported = provider.export_encapsulation_key(keypair.encapsulation_key())?;
    let imported = provider.import_encapsulation_key(&exported)?;
    let encapsulation = provider.encapsulate(&imported)?;
    let recovered =
        provider.decapsulate(keypair.decapsulation_key(), encapsulation.ciphertext())?;
    assert_eq!(
        recovered.expose_secret(),
        encapsulation.shared_secret().expose_secret()
    );
    println!(
        "ml-kem-768 round trip succeeded: encapsulation-key={} bytes ciphertext={} bytes shared-secret=32 bytes (value not printed)",
        exported.len(),
        encapsulation.ciphertext().as_bytes().len()
    );

    let unavailable = MlKem768Provider::unavailable();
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
        "note: this example performs real ML-KEM-768 provider operations but remains \
         pre-alpha, unaudited, and not a protocol or production-ready integration."
    );
    Ok(())
}
