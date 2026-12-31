//! Integration tests for deterministic orchestration-pipeline simulation.

use pqc_core::{
    AlgorithmClass, AlgorithmFamily, CryptographicRequest, DataClassification, PolicyPosture,
    RetentionHorizon, SecurityCategory, SecurityContext, SecurityRequirements,
    SupportedCapabilities,
};
use pqc_engine::RejectionReason;
use pqc_pqc::ml_kem::MlKem768Provider;
use pqc_pqc::{Provider, ProviderAvailability, ProviderDescriptor};
use pqc_sim::{
    OrchestrationScenario, OrchestrationStep, OrchestrationStepOutcome, run_orchestration_scenario,
};
use pqc_testkit::descriptor;

fn kem(
    id: &str,
    class: AlgorithmClass,
    category: Option<SecurityCategory>,
    status: pqc_core::AlgorithmStatus,
) -> pqc_core::AlgorithmDescriptor {
    descriptor(
        id,
        AlgorithmFamily::KeyEncapsulation,
        class,
        category,
        status,
    )
}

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

fn provider(id: &str, availability: ProviderAvailability) -> ProviderDescriptor {
    ProviderDescriptor::new(
        id,
        availability,
        [
            kem(
                "classical-kem",
                AlgorithmClass::Classical,
                None,
                pqc_core::AlgorithmStatus::Active,
            ),
            kem(
                "ml-kem-768",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
                pqc_core::AlgorithmStatus::Active,
            ),
            kem(
                "hybrid-x25519-ml-kem-768",
                AlgorithmClass::Hybrid,
                Some(SecurityCategory::Category3),
                pqc_core::AlgorithmStatus::Active,
            ),
            kem(
                "legacy-kem",
                AlgorithmClass::Classical,
                Some(SecurityCategory::Category5),
                pqc_core::AlgorithmStatus::Deprecated,
            ),
        ],
    )
}

fn scenario() -> OrchestrationScenario {
    OrchestrationScenario::new("orchestration pipeline")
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
                "deprecated-only",
                request(
                    PolicyPosture::ClassicalOnly,
                    None,
                    SupportedCapabilities::all(),
                ),
            )
            .with_provider(ProviderDescriptor::new(
                "provider-legacy",
                ProviderAvailability::Available,
                [kem(
                    "legacy-kem",
                    AlgorithmClass::Classical,
                    None,
                    pqc_core::AlgorithmStatus::Deprecated,
                )],
            )),
        )
        .with_step(
            OrchestrationStep::new(
                "no-eligible",
                request(
                    PolicyPosture::HybridRequired,
                    Some(SecurityCategory::Category5),
                    SupportedCapabilities::only([AlgorithmClass::Classical]),
                ),
            )
            .with_provider(ProviderDescriptor::new(
                "provider-legacy",
                ProviderAvailability::Available,
                [kem(
                    "legacy-kem",
                    AlgorithmClass::Classical,
                    None,
                    pqc_core::AlgorithmStatus::Deprecated,
                )],
            )),
        )
}

#[test]
fn orchestration_scenario_produces_plans_and_explicit_rejections_in_order() {
    let report = run_orchestration_scenario(&scenario());
    assert_eq!(report.scenario_name(), "orchestration pipeline");
    assert_eq!(report.entries().len(), 6);
    assert_eq!(report.planned_count(), 3);
    assert_eq!(report.rejected_count(), 3);
    assert!(!report.is_empty());

    let labels: Vec<&str> = report
        .entries()
        .iter()
        .map(pqc_sim::OrchestrationTraceEntry::step)
        .collect();
    assert_eq!(
        labels,
        vec![
            "classical",
            "pq-preferred",
            "hybrid-preferred",
            "provider-unavailable",
            "deprecated-only",
            "no-eligible",
        ]
    );

    let planned = |index: usize| match report.entries()[index].outcome() {
        OrchestrationStepOutcome::Planned(plan) => plan,
        other => panic!("expected plan, got {other:?}"),
    };
    assert_eq!(planned(0).configuration().id().as_str(), "classical-kem");
    assert_eq!(planned(1).configuration().id().as_str(), "ml-kem-768");
    assert_eq!(
        planned(2).configuration().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(planned(0).provider_id(), "provider-a");

    match report.entries()[3].outcome() {
        OrchestrationStepOutcome::Rejected(error) => {
            assert_eq!(
                error.reasons(),
                &[RejectionReason::ProviderUnavailable {
                    provider_id: "provider-a".to_owned()
                }]
            );
        }
        other => panic!("expected rejection, got {other:?}"),
    }
    match report.entries()[4].outcome() {
        OrchestrationStepOutcome::Rejected(error) => {
            assert_eq!(
                error.reasons(),
                &[RejectionReason::AlgorithmDeprecated {
                    provider_id: "provider-legacy".to_owned(),
                    algorithm: pqc_core::AlgorithmId::new("legacy-kem").unwrap(),
                }]
            );
        }
        other => panic!("expected rejection, got {other:?}"),
    }
    match report.entries()[5].outcome() {
        OrchestrationStepOutcome::Rejected(error) => {
            assert!(
                error
                    .reasons()
                    .iter()
                    .any(|reason| matches!(reason, RejectionReason::AlgorithmDeprecated { .. }))
            );
        }
        other => panic!("expected rejection, got {other:?}"),
    }
}

#[test]
fn orchestration_simulation_is_reproducible_and_renderable() {
    let scenario = scenario();
    let first = run_orchestration_scenario(&scenario);
    let second = run_orchestration_scenario(&scenario);
    assert_eq!(first, second);
    assert_eq!(first.render_trace(), second.render_trace());

    let trace = first.render_trace();
    assert!(trace.starts_with("scenario: orchestration pipeline\n"));
    assert!(trace.contains("step=classical"));
    assert!(trace.contains("configuration=classical-kem"));
    assert!(trace.contains("step=provider-unavailable"));
    assert!(trace.contains("provider `provider-a` is unavailable"));
    assert!(trace.contains("step=deprecated-only"));
    assert!(trace.contains("`legacy-kem` is deprecated"));
    assert!(trace.contains("providers=[provider-a:available:"));
    assert!(trace.contains("providers=[provider-a:unavailable:"));
    assert!(trace.contains("executable-operations=[none]"));
    assert!(trace.contains("ops[none]"));
}

#[test]
fn orchestration_trace_distinguishes_declared_capabilities_availability_and_executable_operations()
{
    let request = request(
        PolicyPosture::PostQuantumPreferred,
        Some(SecurityCategory::Category3),
        SupportedCapabilities::all(),
    );
    let available = MlKem768Provider::new();
    let unavailable = MlKem768Provider::unavailable();

    let scenario = OrchestrationScenario::new("real provider distinction")
        .with_step(
            OrchestrationStep::new("available", request.clone())
                .with_provider(available.provider_descriptor()),
        )
        .with_step(
            OrchestrationStep::new("unavailable", request)
                .with_provider(unavailable.provider_descriptor()),
        );
    let report = run_orchestration_scenario(&scenario);
    assert_eq!(report.planned_count(), 1);
    assert_eq!(report.rejected_count(), 1);

    let available_entry = &report.entries()[0];
    let plan = match available_entry.outcome() {
        OrchestrationStepOutcome::Planned(plan) => plan,
        other => panic!("expected plan, got {other:?}"),
    };
    assert_eq!(
        plan.executable_operations().to_string(),
        "key-generation, encapsulation-key-import, encapsulation-key-export, encapsulation, decapsulation"
    );
    let trace = report.render_trace();
    assert!(trace.contains("step=available"));
    assert!(trace.contains("executable-operations=[key-generation, encapsulation-key-import, encapsulation-key-export, encapsulation, decapsulation]"));
    assert!(trace.contains("ml-kem-768:post-quantum:active:ops[key-generation"));
    assert!(trace.contains("step=unavailable"));
    assert!(trace.contains("provider `rustcrypto-ml-kem-768` is unavailable"));
    assert!(trace.contains(
        "rustcrypto-ml-kem-768:unavailable:[ml-kem-768:post-quantum:active:ops[key-generation"
    ));
    assert!(!trace.contains("shared-secret"));
}

#[test]
fn empty_orchestration_scenario_is_empty() {
    let report = run_orchestration_scenario(&OrchestrationScenario::new("empty"));
    assert!(report.is_empty());
    assert_eq!(report.planned_count(), 0);
    assert_eq!(report.rejected_count(), 0);
    assert_eq!(report.render_trace(), "scenario: empty\n");
}
