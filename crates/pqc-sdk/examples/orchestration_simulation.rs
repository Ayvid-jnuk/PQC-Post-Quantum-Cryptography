//! Demonstrates deterministic orchestration simulation with reproducible
//! traces of plans and explicit rejection reasons.
//!
//! This example uses explicit provider descriptors and caller requests only. It
//! performs no cryptographic operations and reads no clock.

use pqc_sdk::prelude::*;
use pqc_sim::{OrchestrationScenario, OrchestrationStep, run_orchestration_scenario};

fn request(
    posture: PolicyPosture,
    minimum_category: Option<SecurityCategory>,
    capabilities: SupportedCapabilities,
) -> CryptographicRequest {
    CryptographicRequest::new(
        AlgorithmFamily::KeyEncapsulation,
        SecurityContext::new(DataClassification::Restricted, RetentionHorizon::Archive),
        SecurityRequirements::new(posture, minimum_category),
        capabilities,
    )
}

fn catalog() -> Vec<AlgorithmDescriptor> {
    vec![
        AlgorithmDescriptor::new(
            AlgorithmId::new("classical-kem").unwrap(),
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            None,
            AlgorithmStatus::Active,
        ),
        AlgorithmDescriptor::new(
            AlgorithmId::new("ml-kem-768").unwrap(),
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        AlgorithmDescriptor::new(
            AlgorithmId::new("hybrid-x25519-ml-kem-768").unwrap(),
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        AlgorithmDescriptor::new(
            AlgorithmId::new("legacy-kem").unwrap(),
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Deprecated,
        ),
    ]
}

fn provider(id: &str, availability: ProviderAvailability) -> ProviderDescriptor {
    ProviderDescriptor::new(id, availability, catalog())
}

fn scenario() -> OrchestrationScenario {
    OrchestrationScenario::new("orchestration pipeline simulation")
        .with_step(
            OrchestrationStep::new(
                "classical",
                request(
                    PolicyPosture::ClassicalOnly,
                    None,
                    SupportedCapabilities::all(),
                ),
            )
            .with_provider(provider("provider-a", ProviderAvailability::Available)),
        )
        .with_step(
            OrchestrationStep::new(
                "pq-preferred",
                request(
                    PolicyPosture::PostQuantumPreferred,
                    Some(SecurityCategory::Category3),
                    SupportedCapabilities::all(),
                ),
            )
            .with_provider(provider("provider-a", ProviderAvailability::Available)),
        )
        .with_step(
            OrchestrationStep::new(
                "hybrid-preferred",
                request(
                    PolicyPosture::HybridPreferred,
                    Some(SecurityCategory::Category3),
                    SupportedCapabilities::all(),
                ),
            )
            .with_provider(provider("provider-a", ProviderAvailability::Available)),
        )
        .with_step(
            OrchestrationStep::new(
                "provider-unavailable",
                request(
                    PolicyPosture::PostQuantumRequired,
                    None,
                    SupportedCapabilities::all(),
                ),
            )
            .with_provider(provider("provider-a", ProviderAvailability::Unavailable)),
        )
        .with_step(
            OrchestrationStep::new(
                "no-eligible",
                request(
                    PolicyPosture::PostQuantumRequired,
                    Some(SecurityCategory::Category5),
                    SupportedCapabilities::only([AlgorithmClass::Classical]),
                ),
            )
            .with_provider(provider("provider-a", ProviderAvailability::Available)),
        )
}

fn main() {
    let scenario = scenario();
    let first = run_orchestration_scenario(&scenario);
    let second = run_orchestration_scenario(&scenario);
    println!("{}", first.render_trace());
    println!(
        "summary: planned={} rejected={} reproducible={}",
        first.planned_count(),
        first.rejected_count(),
        first == second
    );
    println!(
        "note: simulation evaluates declared metadata (including per-algorithm declared \
         capabilities, availability, and planned executable operations) only. These fixtures \
         declare no operations. It is not a security evaluation and performs no cryptographic \
         operations."
    );
}
