//! Demonstrates the deterministic cryptographic orchestration pipeline:
//! classical, post-quantum-preferred, hybrid-preferred, unavailable provider,
//! deprecated algorithm rejection, no eligible configuration, and changing
//! security requirements between requests.
//!
//! This example uses explicit metadata fixtures only. It performs no
//! cryptographic operations and makes no claim that metadata selection proves
//! cryptographic security.

use pqc_sdk::prelude::*;
use pqc_testkit::{TestProvider, descriptor};

fn context() -> SecurityContext {
    SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm)
}

fn request(
    posture: PolicyPosture,
    minimum_category: Option<SecurityCategory>,
    capabilities: SupportedCapabilities,
) -> CryptographicRequest {
    CryptographicRequest::new(
        AlgorithmFamily::KeyEncapsulation,
        context(),
        SecurityRequirements::new(posture, minimum_category),
        capabilities,
    )
}

fn catalog() -> Vec<AlgorithmDescriptor> {
    vec![
        descriptor(
            "classical-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            None,
            AlgorithmStatus::Active,
        ),
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "hybrid-x25519-ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "legacy-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Deprecated,
        ),
    ]
}

fn print_result(label: &str, result: &Result<ExecutionPlan, OrchestrationError>) {
    match result {
        Ok(plan) => println!(
            "{label}: planned provider={} configuration={} class={} posture={} executable-operations=[{}] explanation={}",
            plan.provider_id(),
            plan.configuration().id(),
            plan.configuration().class(),
            plan.policy_decision().posture(),
            plan.executable_operations(),
            plan.explanation()
        ),
        Err(error) => {
            println!("{label}: rejected {error}");
            for reason in error.reasons() {
                println!("  - {reason}");
            }
        }
    }
}

fn run_changing_requests(orchestrator: &Orchestrator) {
    println!();
    println!("=== Security requirements changing between requests ===");
    let changing_requests = [
        (
            "request-1 classical-only",
            request(
                PolicyPosture::ClassicalOnly,
                None,
                SupportedCapabilities::all(),
            ),
        ),
        (
            "request-2 pq-preferred",
            request(
                PolicyPosture::PostQuantumPreferred,
                None,
                SupportedCapabilities::all(),
            ),
        ),
        (
            "request-3 hybrid-required",
            request(
                PolicyPosture::HybridRequired,
                Some(SecurityCategory::Category3),
                SupportedCapabilities::all(),
            ),
        ),
        (
            "request-4 hybrid-preferred but caller supports classical only",
            request(
                PolicyPosture::HybridPreferred,
                None,
                SupportedCapabilities::only([AlgorithmClass::Classical]),
            ),
        ),
    ];
    for (label, request) in changing_requests {
        print_result(label, &orchestrator.plan(&request));
    }
}

fn main() {
    let available = TestProvider::with_id("provider-a", catalog());
    let orchestrator = Orchestrator::new().with_provider(&available);

    println!("=== Deterministic orchestration pipeline ===");

    let classical = request(
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::all(),
    );
    print_result("classical", &orchestrator.plan(&classical));

    let pq_preferred = request(
        PolicyPosture::PostQuantumPreferred,
        None,
        SupportedCapabilities::all(),
    );
    print_result("pq-preferred", &orchestrator.plan(&pq_preferred));

    let hybrid_preferred = request(
        PolicyPosture::HybridPreferred,
        Some(SecurityCategory::Category3),
        SupportedCapabilities::all(),
    );
    print_result("hybrid-preferred", &orchestrator.plan(&hybrid_preferred));

    let unavailable = Orchestrator::new().with_provider(&TestProvider::with_id_and_availability(
        "provider-offline",
        ProviderAvailability::Unavailable,
        catalog(),
    ));
    print_result(
        "provider-unavailable",
        &unavailable.plan(&request(
            PolicyPosture::PostQuantumPreferred,
            None,
            SupportedCapabilities::all(),
        )),
    );

    let deprecated_only = Orchestrator::new().with_provider(&TestProvider::with_id(
        "provider-legacy",
        [descriptor(
            "legacy-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            Some(SecurityCategory::Category5),
            AlgorithmStatus::Deprecated,
        )],
    ));
    print_result(
        "deprecated-rejected",
        &deprecated_only.plan(&request(
            PolicyPosture::ClassicalOnly,
            None,
            SupportedCapabilities::all(),
        )),
    );

    let no_eligible = request(
        PolicyPosture::HybridRequired,
        Some(SecurityCategory::Category5),
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    print_result(
        "no-eligible-configuration",
        &orchestrator.plan(&no_eligible),
    );

    run_changing_requests(&orchestrator);

    println!();
    println!(
        "note: these metadata-only fixtures declare no executable operations. Every outcome \
         above is a deterministic metadata decision; no cryptographic operation was performed \
         and no security guarantee is implied. See the ml_kem_provider example for a real \
         provider adapter."
    );
}
