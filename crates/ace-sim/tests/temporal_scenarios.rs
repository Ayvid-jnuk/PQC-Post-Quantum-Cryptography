//! Integration tests for deterministic temporal simulation and traces.

use ace_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmStatus, DataClassification,
    PolicyPosture, RetentionHorizon, SecurityCategory, SecurityContext,
};
use ace_engine::{Engine, EngineError, Policy};
use ace_sim::{TemporalScenario, TemporalStep, TemporalStepOutcome, run_temporal_scenario};
use ace_state::MemoryStateStore;
use ace_testkit::{TestProvider, descriptor};
use ace_time::{
    ClockPolicy, Duration, Epoch, EpochId, EpochSchedule, TemporalContext, TemporalError,
    Timestamp, ValidityWindow,
};

fn ts(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn context() -> SecurityContext {
    SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm)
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
            "hybrid-x25519-ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Active,
        ),
    ]
}

fn schedule() -> EpochSchedule {
    EpochSchedule::new([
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
    .unwrap()
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn epoch_resolver(
    _policy_id: &str,
    _context: &SecurityContext,
    _family: AlgorithmFamily,
    temporal: &TemporalContext,
) -> PolicyPosture {
    match temporal.epoch().as_str() {
        "legacy" => PolicyPosture::ClassicalOnly,
        "transition" => PolicyPosture::HybridRequired,
        "pq-mandate" => PolicyPosture::PostQuantumRequired,
        other => panic!("unexpected epoch {other}"),
    }
}

fn epoch_scenario() -> TemporalScenario {
    let catalog = catalog();
    TemporalScenario::new("epoch progression", schedule(), ClockPolicy::strict())
        .with_step(
            TemporalStep::scheduled(
                "legacy",
                ts(50),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog.clone()),
        )
        .with_step(
            TemporalStep::scheduled(
                "legacy-end",
                ts(99),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog.clone()),
        )
        .with_step(
            TemporalStep::scheduled(
                "transition-start",
                ts(100),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog.clone()),
        )
        .with_step(
            TemporalStep::scheduled(
                "transition-end",
                ts(199),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog.clone()),
        )
        .with_step(
            TemporalStep::scheduled(
                "mandate-start",
                ts(200),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog),
        )
}

fn selected_id(entry: &ace_sim::TemporalTraceEntry) -> &str {
    match entry.outcome() {
        TemporalStepOutcome::Selected(selection) => selection.algorithm().id().as_str(),
        other => panic!("expected selection, got {other:?}"),
    }
}

#[test]
fn temporal_scenario_adapts_across_epoch_boundaries() {
    let report = run_temporal_scenario(&epoch_scenario(), epoch_resolver);
    assert_eq!(report.scenario_name(), "epoch progression");
    assert_eq!(report.entries().len(), 5);
    assert_eq!(report.selected_count(), 5);
    assert_eq!(report.failure_count(), 0);

    let outcomes: Vec<&str> = report.entries().iter().map(selected_id).collect();
    assert_eq!(
        outcomes,
        vec![
            "classical-kem",
            "classical-kem",
            "hybrid-x25519-ml-kem-768",
            "hybrid-x25519-ml-kem-768",
            "ml-kem-768",
        ]
    );

    assert_eq!(report.entries()[0].epoch().unwrap().as_str(), "legacy");
    assert_eq!(report.entries()[1].epoch().unwrap().as_str(), "legacy");
    assert_eq!(report.entries()[2].epoch().unwrap().as_str(), "transition");
    assert_eq!(report.entries()[4].epoch().unwrap().as_str(), "pq-mandate");

    let transitions: Vec<Option<(Option<&str>, &str)>> = report
        .entries()
        .iter()
        .map(|entry| {
            entry.transition().map(|transition| {
                (
                    transition.from().map(EpochId::as_str),
                    transition.to().as_str(),
                )
            })
        })
        .collect();
    assert_eq!(
        transitions,
        vec![
            Some((None, "legacy")),
            None,
            Some((Some("legacy"), "transition")),
            None,
            Some((Some("transition"), "pq-mandate")),
        ]
    );
}

#[test]
fn explicit_policy_changes_are_recorded_in_the_trace() {
    let scenario = TemporalScenario::new("policy change", schedule(), ClockPolicy::strict())
        .with_step(
            TemporalStep::scheduled("v1", ts(50), context(), AlgorithmFamily::KeyEncapsulation)
                .with_policy("v1")
                .with_catalog(catalog()),
        )
        .with_step(
            TemporalStep::scheduled("v2", ts(60), context(), AlgorithmFamily::KeyEncapsulation)
                .with_policy("v2")
                .with_catalog(catalog()),
        )
        .with_step(
            TemporalStep::scheduled("v3", ts(210), context(), AlgorithmFamily::KeyEncapsulation)
                .with_policy("v3")
                .with_catalog(catalog()),
        );

    let report = run_temporal_scenario(&scenario, |policy_id, _, _, _| match policy_id {
        "v1" => PolicyPosture::ClassicalOnly,
        "v2" => PolicyPosture::HybridRequired,
        "v3" => PolicyPosture::PostQuantumRequired,
        other => panic!("unexpected policy {other}"),
    });

    assert_eq!(report.entries()[0].policy_id(), "v1");
    assert_eq!(report.entries()[1].policy_id(), "v2");
    assert_eq!(report.entries()[2].policy_id(), "v3");
    assert_eq!(selected_id(&report.entries()[0]), "classical-kem");
    assert_eq!(
        selected_id(&report.entries()[1]),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(selected_id(&report.entries()[2]), "ml-kem-768");
}

#[test]
fn trace_is_deterministic_and_catalog_order_independent() {
    let first = run_temporal_scenario(&epoch_scenario(), epoch_resolver);
    let second = run_temporal_scenario(&epoch_scenario(), epoch_resolver);
    assert_eq!(first, second);
    assert_eq!(first.render_trace(), second.render_trace());

    let mut reversed_catalog = catalog();
    reversed_catalog.reverse();
    let reversed = TemporalScenario::new("epoch progression", schedule(), ClockPolicy::strict())
        .with_steps(epoch_scenario().steps().iter().map(|step| {
            let mut cloned = step.clone();
            cloned = cloned.with_catalog(reversed_catalog.clone());
            cloned
        }));
    let reversed_report = run_temporal_scenario(&reversed, epoch_resolver);

    // Trace availability is canonicalized by identifier, so only the
    // canonical catalog appears regardless of input order.
    for entry in reversed_report.entries() {
        let ids: Vec<&str> = entry
            .available()
            .iter()
            .map(|descriptor| descriptor.id().as_str())
            .collect();
        assert_eq!(
            ids,
            vec!["classical-kem", "hybrid-x25519-ml-kem-768", "ml-kem-768"]
        );
    }
    assert_eq!(
        reversed_report.entries()[4].epoch().unwrap().as_str(),
        "pq-mandate"
    );
    assert_eq!(selected_id(&reversed_report.entries()[4]), "ml-kem-768");

    let rendered = first.render_trace();
    assert!(rendered.contains("scenario: epoch progression"));
    assert!(rendered.contains("step=transition-start"));
    assert!(rendered.contains("transition=legacy->transition"));
    assert!(
        rendered.contains("selected algorithm=hybrid-x25519-ml-kem-768 posture=hybrid-required")
    );
}

#[test]
fn clock_rollback_fails_closed_and_preserves_last_accepted_time() {
    let scenario = TemporalScenario::new("rollback", schedule(), ClockPolicy::strict())
        .with_step(
            TemporalStep::scheduled(
                "before",
                ts(150),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog()),
        )
        .with_step(
            TemporalStep::scheduled(
                "rollback",
                ts(140),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog()),
        )
        .with_step(
            TemporalStep::scheduled(
                "after",
                ts(160),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog()),
        );

    let report = run_temporal_scenario(&scenario, epoch_resolver);
    assert_eq!(report.selected_count(), 2);
    assert_eq!(report.failure_count(), 1);

    assert_eq!(
        selected_id(&report.entries()[0]),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(
        report.entries()[1].outcome(),
        &TemporalStepOutcome::TemporalError(TemporalError::ClockRollback {
            last_accepted: ts(150),
            observed: ts(140),
        })
    );
    // Fail closed: no epoch or transition is recorded for the rejected step.
    assert_eq!(report.entries()[1].epoch(), None);
    assert_eq!(report.entries()[1].transition(), None);
    assert_eq!(report.entries()[2].epoch().unwrap().as_str(), "transition");
    assert_eq!(report.entries()[2].transition(), None);
}

#[test]
fn missing_timestamp_fails_closed() {
    let scenario = TemporalScenario::new("missing time", schedule(), ClockPolicy::strict())
        .with_step(
            TemporalStep::new(
                "missing",
                ts(50),
                None,
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog()),
        )
        .with_step(
            TemporalStep::scheduled(
                "present",
                ts(60),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog()),
        );

    let report = run_temporal_scenario(&scenario, epoch_resolver);
    assert_eq!(report.entries()[0].observed_at(), None);
    assert_eq!(
        report.entries()[0].outcome(),
        &TemporalStepOutcome::TemporalError(TemporalError::MissingTimestamp)
    );
    assert_eq!(report.entries()[0].epoch(), None);
    assert_eq!(selected_id(&report.entries()[1]), "classical-kem");
}

#[test]
fn clock_drift_beyond_tolerance_fails_closed_but_within_tolerance_succeeds() {
    let scenario = TemporalScenario::new(
        "drift",
        schedule(),
        ClockPolicy::with_max_drift(Duration::from_secs(5)),
    )
    .with_step(
        TemporalStep::new(
            "within",
            ts(50),
            Some(ts(55)),
            context(),
            AlgorithmFamily::KeyEncapsulation,
        )
        .with_catalog(catalog()),
    )
    .with_step(
        TemporalStep::new(
            "exceeded",
            ts(100),
            Some(ts(106)),
            context(),
            AlgorithmFamily::KeyEncapsulation,
        )
        .with_catalog(catalog()),
    )
    .with_step(
        TemporalStep::scheduled(
            "recovered",
            ts(200),
            context(),
            AlgorithmFamily::KeyEncapsulation,
        )
        .with_catalog(catalog()),
    );

    let report = run_temporal_scenario(&scenario, epoch_resolver);
    assert_eq!(report.entries()[0].epoch().unwrap().as_str(), "legacy");
    assert_eq!(
        report.entries()[1].outcome(),
        &TemporalStepOutcome::TemporalError(TemporalError::ClockDriftExceeded {
            observed: ts(106),
            expected: ts(100),
            max_drift: Duration::from_secs(5),
        })
    );
    assert_eq!(report.entries()[1].epoch(), None);
    assert_eq!(report.entries()[2].epoch().unwrap().as_str(), "pq-mandate");
    assert_eq!(selected_id(&report.entries()[2]), "ml-kem-768");
}

#[test]
fn unavailable_algorithms_fail_closed_without_fallback() {
    let unavailable = vec![
        descriptor(
            "classical-kem",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::Classical,
            None,
            AlgorithmStatus::Deprecated,
        ),
        descriptor(
            "ml-kem-768",
            AlgorithmFamily::KeyEncapsulation,
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
            AlgorithmStatus::Candidate,
        ),
    ];
    let scenario = TemporalScenario::new("availability", schedule(), ClockPolicy::strict())
        .with_step(
            TemporalStep::scheduled(
                "unavailable",
                ts(250),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(unavailable),
        )
        .with_step(
            TemporalStep::scheduled(
                "available",
                ts(260),
                context(),
                AlgorithmFamily::KeyEncapsulation,
            )
            .with_catalog(catalog()),
        );

    let report = run_temporal_scenario(&scenario, epoch_resolver);
    assert_eq!(
        report.entries()[0].outcome(),
        &TemporalStepOutcome::EngineError(EngineError::NoEligibleAlgorithm {
            family: AlgorithmFamily::KeyEncapsulation,
            posture: PolicyPosture::PostQuantumRequired,
        })
    );
    assert_eq!(report.entries()[0].epoch().unwrap().as_str(), "pq-mandate");
    assert_eq!(selected_id(&report.entries()[1]), "ml-kem-768");
}

#[test]
fn out_of_schedule_time_fails_closed() {
    let scenario = TemporalScenario::new("gap", schedule(), ClockPolicy::strict()).with_step(
        TemporalStep::scheduled(
            "before-schedule",
            ts(-1),
            context(),
            AlgorithmFamily::KeyEncapsulation,
        )
        .with_catalog(catalog()),
    );

    let report = run_temporal_scenario(&scenario, epoch_resolver);
    assert_eq!(
        report.entries()[0].outcome(),
        &TemporalStepOutcome::TemporalError(TemporalError::OutsideSchedule { timestamp: ts(-1) })
    );
}

fn baseline_selection(posture: PolicyPosture) -> String {
    let engine = Engine::new(TestProvider::new(catalog()), MemoryStateStore::new());
    let policy = move |_: &SecurityContext, _: AlgorithmFamily| posture;
    let selection = engine
        .select_algorithm(
            AlgorithmFamily::KeyEncapsulation,
            &context(),
            &policy as &dyn Policy,
        )
        .unwrap();
    selection.algorithm().id().to_string()
}

#[test]
fn baseline_without_temporal_coordination_does_not_adapt() {
    let report = run_temporal_scenario(&epoch_scenario(), epoch_resolver);
    let temporal: Vec<&str> = report.entries().iter().map(selected_id).collect();
    assert_eq!(temporal[0], "classical-kem");
    assert_eq!(temporal[4], "ml-kem-768");

    // A static policy without temporal coordination keeps one selection for
    // the whole timeline, demonstrating why temporal coordination matters.
    let baseline = baseline_selection(PolicyPosture::ClassicalOnly);
    assert_eq!(baseline, "classical-kem");
    assert_ne!(baseline, temporal[4]);
}

#[test]
fn invalid_epoch_schedules_are_rejected_before_simulation() {
    let overlap = EpochSchedule::new([
        Epoch::new(
            EpochId::new("first").unwrap(),
            ValidityWindow::new(ts(0), Some(ts(100))).unwrap(),
        ),
        Epoch::new(
            EpochId::new("second").unwrap(),
            ValidityWindow::new(ts(99), Some(ts(200))).unwrap(),
        ),
    ]);
    assert!(matches!(
        overlap,
        Err(TemporalError::OverlappingEpochs { .. })
    ));
}
