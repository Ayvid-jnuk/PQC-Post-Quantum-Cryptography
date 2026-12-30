//! Demonstrates temporal adaptive orchestration through explicit epochs,
//! changing security conditions, policy changes, and catalog availability,
//! with a static baseline that has no temporal coordination.
//!
//! This example uses metadata fixtures only. It performs no cryptographic
//! operations, reads no clock, and makes no security claims.

use pqc_sdk::prelude::*;
use pqc_sim::{TemporalScenario, TemporalStep, run_temporal_scenario};
use pqc_testkit::{TestProvider, descriptor};

fn ts(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn context(classification: DataClassification, retention: RetentionHorizon) -> SecurityContext {
    SecurityContext::new(classification, retention)
}

fn full_catalog() -> Vec<AlgorithmDescriptor> {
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

fn pq_withdrawn_catalog() -> Vec<AlgorithmDescriptor> {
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
            AlgorithmStatus::Deprecated,
        ),
    ]
}

fn scenario() -> TemporalScenario {
    let schedule = EpochSchedule::new([
        Epoch::new(
            EpochId::new("classical-baseline").unwrap(),
            ValidityWindow::new(ts(0), Some(ts(300))).unwrap(),
        ),
        Epoch::new(
            EpochId::new("migration").unwrap(),
            ValidityWindow::new(ts(300), Some(ts(600))).unwrap(),
        ),
        Epoch::new(
            EpochId::new("pq-mandate").unwrap(),
            ValidityWindow::new(ts(600), None).unwrap(),
        ),
    ])
    .unwrap();

    let ephemeral = context(DataClassification::Internal, RetentionHorizon::Ephemeral);
    let archive = context(DataClassification::Restricted, RetentionHorizon::Archive);
    let family = AlgorithmFamily::KeyEncapsulation;

    TemporalScenario::new(
        "temporal adaptive orchestration",
        schedule,
        ClockPolicy::with_max_drift(Duration::from_secs(5)),
    )
    .with_step(
        TemporalStep::scheduled("legacy-ephemeral", ts(100), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("long-term-archive", ts(200), archive, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("migration-boundary", ts(300), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("migration-pq-withdrawn", ts(400), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(pq_withdrawn_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("mandate-boundary", ts(600), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("mandate-pq-unavailable", ts(700), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(pq_withdrawn_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("rollback-rejected", ts(650), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::new("missing-time-rejected", ts(900), None, ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::new(
            "drift-rejected",
            ts(1_000),
            Some(ts(1_008)),
            ephemeral,
            family,
        )
        .with_policy("epoch-adaptive")
        .with_catalog(full_catalog()),
    )
    .with_step(
        TemporalStep::scheduled("recovered", ts(1_100), ephemeral, family)
            .with_policy("epoch-adaptive")
            .with_catalog(full_catalog()),
    )
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn resolve(
    policy_id: &str,
    context: &SecurityContext,
    _family: AlgorithmFamily,
    temporal: &TemporalContext,
) -> PolicyPosture {
    assert_eq!(policy_id, "epoch-adaptive");
    let long_term = matches!(
        context.retention(),
        RetentionHorizon::LongTerm | RetentionHorizon::Archive
    );
    match temporal.epoch().as_str() {
        "classical-baseline" if long_term => PolicyPosture::HybridRequired,
        "classical-baseline" => PolicyPosture::ClassicalOnly,
        "migration" => PolicyPosture::HybridRequired,
        "pq-mandate" => PolicyPosture::PostQuantumRequired,
        other => panic!("unexpected epoch {other}"),
    }
}

fn print_baseline(scenario: &TemporalScenario) {
    println!("=== Baseline: static policy without temporal coordination ===");
    let baseline_policy = |_: &SecurityContext, _: AlgorithmFamily| PolicyPosture::ClassicalOnly;
    let mut baseline_selected = 0_usize;
    for step in scenario.steps() {
        let engine = Engine::new(
            TestProvider::new(step.catalog().iter().cloned()),
            MemoryStateStore::new(),
        );
        let outcome = engine.select_algorithm(step.family(), &step.context(), &baseline_policy);
        let observed = step
            .observed_at()
            .map_or_else(|| "missing".to_owned(), |value| value.to_string());
        match outcome {
            Ok(selection) => {
                baseline_selected += 1;
                println!(
                    "step={} observed={} selected={} posture={}",
                    step.label(),
                    observed,
                    selection.algorithm().id(),
                    selection.posture()
                );
            }
            Err(error) => {
                println!("step={} outcome=engine-error: {error}", step.label());
            }
        }
    }
    println!(
        "summary: selected={baseline_selected} failed={} (no epoch or clock validation)",
        scenario.steps().len() - baseline_selected
    );
}

fn main() {
    let scenario = scenario();
    let report = run_temporal_scenario(&scenario, resolve);
    println!("=== Temporal orchestration trace ===");
    print!("{report}");
    println!(
        "summary: selected={} failed={}",
        report.selected_count(),
        report.failure_count()
    );

    println!();
    print_baseline(&scenario);
    println!();
    println!(
        "comparison: temporal run adapted through epochs and failed closed on {} steps; \
         the static baseline never changed posture and accepted every observation.",
        report.failure_count()
    );
}
