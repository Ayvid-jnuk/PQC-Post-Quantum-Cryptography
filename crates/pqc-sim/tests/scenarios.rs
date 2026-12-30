//! Integration tests for deterministic policy scenario simulation.

use pqc_core::{
    AlgorithmClass, AlgorithmFamily, AlgorithmStatus, DataClassification, PolicyPosture,
    RetentionHorizon, SecurityCategory, SecurityContext,
};
use pqc_engine::{Engine, EngineError};
use pqc_sim::{Scenario, run_scenarios, run_with_engine};
use pqc_state::MemoryStateStore;
use pqc_testkit::{TestProvider, descriptor};

fn provider() -> TestProvider {
    TestProvider::new([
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
            "ml-dsa-65",
            AlgorithmFamily::Signature,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
    ])
}

fn scenarios() -> Vec<Scenario> {
    vec![
        Scenario::new(
            "archive-kem",
            SecurityContext::new(DataClassification::Restricted, RetentionHorizon::Archive),
            AlgorithmFamily::KeyEncapsulation,
        ),
        Scenario::new(
            "ephemeral-kem",
            SecurityContext::new(DataClassification::Internal, RetentionHorizon::Ephemeral),
            AlgorithmFamily::KeyEncapsulation,
        ),
        Scenario::new(
            "signature",
            SecurityContext::new(
                DataClassification::Confidential,
                RetentionHorizon::ShortTerm,
            ),
            AlgorithmFamily::Signature,
        ),
        Scenario::new(
            "unsupported-hash",
            SecurityContext::new(DataClassification::Public, RetentionHorizon::Ephemeral),
            AlgorithmFamily::Hash,
        ),
    ]
}

#[test]
fn run_with_engine_preserves_order_and_reports_outcomes() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let policy = |context: &SecurityContext, family: AlgorithmFamily| {
        if family == AlgorithmFamily::KeyEncapsulation
            && matches!(
                context.retention(),
                RetentionHorizon::LongTerm | RetentionHorizon::Archive
            )
        {
            PolicyPosture::HybridRequired
        } else {
            PolicyPosture::PostQuantumRequired
        }
    };

    let report = run_with_engine(&engine, &policy, scenarios());
    assert_eq!(report.outcomes().len(), 4);
    assert_eq!(report.success_count(), 3);
    assert_eq!(report.failure_count(), 1);
    assert!(!report.is_empty());

    let names: Vec<&str> = report
        .outcomes()
        .iter()
        .map(|outcome| outcome.scenario().name())
        .collect();
    assert_eq!(
        names,
        vec![
            "archive-kem",
            "ephemeral-kem",
            "signature",
            "unsupported-hash"
        ]
    );

    let first = report.outcomes()[0].result().as_ref().unwrap();
    assert_eq!(first.algorithm().id().as_str(), "hybrid-x25519-ml-kem-768");

    let second = report.outcomes()[1].result().as_ref().unwrap();
    assert_eq!(second.algorithm().id().as_str(), "ml-kem-768");

    let third = report.outcomes()[2].result().as_ref().unwrap();
    assert_eq!(third.algorithm().id().as_str(), "ml-dsa-65");

    assert_eq!(
        report.outcomes()[3].result(),
        &Err(EngineError::NoEligibleAlgorithm {
            family: AlgorithmFamily::Hash,
            posture: PolicyPosture::PostQuantumRequired,
        })
    );
}

#[test]
fn simulation_is_deterministic() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let policy = |_: &SecurityContext, _: AlgorithmFamily| PolicyPosture::PostQuantumPreferred;

    let first = run_with_engine(&engine, &policy, scenarios());
    let second = run_with_engine(&engine, &policy, scenarios());
    assert_eq!(first, second);
}

#[test]
fn run_scenarios_accepts_custom_evaluation() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let input = vec![
        Scenario::new(
            "ok",
            SecurityContext::new(DataClassification::Public, RetentionHorizon::Ephemeral),
            AlgorithmFamily::KeyEncapsulation,
        ),
        Scenario::new(
            "forced-error",
            SecurityContext::new(DataClassification::Public, RetentionHorizon::Ephemeral),
            AlgorithmFamily::KeyEncapsulation,
        ),
    ];

    let report = run_scenarios(input, |scenario| {
        if scenario.name() == "forced-error" {
            return Err(EngineError::NoEligibleAlgorithm {
                family: scenario.family(),
                posture: PolicyPosture::HybridRequired,
            });
        }
        engine.select_algorithm(
            scenario.family(),
            scenario.context(),
            &|_: &SecurityContext, _: AlgorithmFamily| PolicyPosture::PostQuantumPreferred,
        )
    });

    assert_eq!(report.success_count(), 1);
    assert_eq!(report.failure_count(), 1);
    assert_eq!(
        report.outcomes()[0]
            .result()
            .as_ref()
            .unwrap()
            .algorithm()
            .id()
            .as_str(),
        "ml-kem-768"
    );
}

#[test]
fn empty_simulation_is_empty() {
    let report = run_scenarios(std::iter::empty(), |_| {
        unreachable!("evaluator must not be called without scenarios")
    });
    assert!(report.is_empty());
    assert_eq!(report.success_count(), 0);
    assert_eq!(report.failure_count(), 0);
}
