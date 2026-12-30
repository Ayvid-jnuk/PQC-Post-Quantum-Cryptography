//! Integration tests for temporal policy evaluation in the engine.

use std::cell::Cell;

use pqc_core::{
    AlgorithmClass, AlgorithmFamily, DataClassification, PolicyPosture, RetentionHorizon,
    SecurityCategory, SecurityContext,
};
use pqc_engine::{Engine, EngineError};
use pqc_state::MemoryStateStore;
use pqc_testkit::{TestProvider, descriptor};
use pqc_time::{
    ClockPolicy, Epoch, EpochId, EpochSchedule, TemporalContext, TemporalCoordinator,
    TemporalRequest, Timestamp, ValidityWindow,
};

fn ts(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn provider() -> TestProvider {
    TestProvider::new([
        descriptor(
            "classical-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            None,
            pqc_core::AlgorithmStatus::Active,
        ),
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            pqc_core::AlgorithmStatus::Active,
        ),
        descriptor(
            "hybrid-x25519-ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category3),
            pqc_core::AlgorithmStatus::Active,
        ),
    ])
}

fn coordinator() -> TemporalCoordinator {
    let schedule = EpochSchedule::new([
        Epoch::new(
            EpochId::new("legacy").unwrap(),
            ValidityWindow::new(ts(0), Some(ts(100))).unwrap(),
        ),
        Epoch::new(
            EpochId::new("transition").unwrap(),
            ValidityWindow::new(ts(100), Some(ts(200))).unwrap(),
        ),
        Epoch::new(
            EpochId::new("pq-mandate").unwrap(),
            ValidityWindow::new(ts(200), None).unwrap(),
        ),
    ])
    .unwrap();
    TemporalCoordinator::new(schedule, ClockPolicy::strict())
}

fn context() -> SecurityContext {
    SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm)
}

#[test]
fn temporal_policy_sees_validated_epoch_and_changes_posture() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let mut coordinator = coordinator();
    let policy = |_context: &SecurityContext,
                  _family: AlgorithmFamily,
                  temporal: &TemporalContext| match temporal.epoch().as_str() {
        "legacy" => PolicyPosture::ClassicalOnly,
        "transition" => PolicyPosture::HybridRequired,
        _ => PolicyPosture::PostQuantumRequired,
    };

    let legacy = coordinator.evaluate(&TemporalRequest::at(ts(50))).unwrap();
    let selected = engine
        .select_algorithm_at(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &legacy,
            &policy,
        )
        .unwrap();
    assert_eq!(selected.algorithm().id().as_str(), "classical-kem");
    assert_eq!(selected.posture(), PolicyPosture::ClassicalOnly);

    let transition = coordinator.evaluate(&TemporalRequest::at(ts(150))).unwrap();
    let selected = engine
        .select_algorithm_at(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &transition,
            &policy,
        )
        .unwrap();
    assert_eq!(
        selected.algorithm().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(selected.posture(), PolicyPosture::HybridRequired);

    let mandate = coordinator.evaluate(&TemporalRequest::at(ts(250))).unwrap();
    let selected = engine
        .select_algorithm_at(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &mandate,
            &policy,
        )
        .unwrap();
    assert_eq!(selected.algorithm().id().as_str(), "ml-kem-768");
    assert_eq!(selected.posture(), PolicyPosture::PostQuantumRequired);
}

#[test]
fn temporal_policy_is_invoked_with_the_supplied_context_and_timestamp() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let mut coordinator = coordinator();
    let temporal = coordinator.evaluate(&TemporalRequest::at(ts(175))).unwrap();

    let calls = Cell::new(0_u32);
    let policy =
        |context: &SecurityContext, family: AlgorithmFamily, temporal: &TemporalContext| {
            calls.set(calls.get() + 1);
            assert_eq!(family, AlgorithmFamily::KeyEncapsulation);
            assert_eq!(context.retention(), RetentionHorizon::LongTerm);
            assert_eq!(temporal.timestamp(), ts(175));
            assert_eq!(temporal.epoch().as_str(), "transition");
            PolicyPosture::PostQuantumPreferred
        };

    let selected = engine
        .select_algorithm_at(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &temporal,
            &policy,
        )
        .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(selected.algorithm().id().as_str(), "ml-kem-768");
    assert_eq!(selected.posture(), PolicyPosture::PostQuantumPreferred);
}

#[test]
fn temporal_selection_fails_closed_when_posture_has_no_candidate() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let mut coordinator = coordinator();
    let temporal = coordinator.evaluate(&TemporalRequest::at(ts(250))).unwrap();

    let policy = |_: &SecurityContext, _: AlgorithmFamily, _: &TemporalContext| {
        PolicyPosture::HybridRequired
    };
    let error = engine
        .select_algorithm_at(AlgorithmFamily::Signature, &context(), &temporal, &policy)
        .unwrap_err();
    assert_eq!(
        error,
        EngineError::NoEligibleAlgorithm {
            family: AlgorithmFamily::Signature,
            posture: PolicyPosture::HybridRequired,
        }
    );
}

#[test]
fn temporal_and_static_selection_agree_when_policy_ignores_time() {
    let engine = Engine::new(provider(), MemoryStateStore::new());
    let mut coordinator = coordinator();
    let temporal = coordinator.evaluate(&TemporalRequest::at(ts(50))).unwrap();

    let static_policy =
        |_: &SecurityContext, _: AlgorithmFamily| PolicyPosture::PostQuantumPreferred;
    let temporal_policy = |_: &SecurityContext, _: AlgorithmFamily, _: &TemporalContext| {
        PolicyPosture::PostQuantumPreferred
    };

    let static_selection = engine
        .select_algorithm(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &static_policy,
        )
        .unwrap();
    let temporal_selection = engine
        .select_algorithm_at(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &temporal,
            &temporal_policy,
        )
        .unwrap();
    assert_eq!(static_selection, temporal_selection);
}
