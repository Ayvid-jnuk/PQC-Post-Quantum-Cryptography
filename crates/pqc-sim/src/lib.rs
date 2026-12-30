//! # PQC Sim
//!
//! Deterministic, in-memory scenario runner for policy and catalog experiments,
//! and the foundation for PQC's broader simulation capability.
//!
//! PQC's scope includes simulation, benchmarking, and adversarial evaluation.
//! This crate is the deterministic simulation component: it currently runs
//! selection scenarios and is intended to expand to temporal schedules, key
//! evolution, session lifecycles, compromise/recovery plans, and adversarial
//! what-if scenarios using explicit inputs. Real timing measurements belong to
//! the proposed non-production `pqc-bench` crate, not here.
//!
//! The simulator is a thin harness around caller-supplied evaluation logic. It
//! performs no cryptography, no I/O, no network access, no clock reads, and no
//! wall-clock timing. Time, when used, is an explicit scenario input and never
//! a source of entropy. It is not a security evaluation, a formal analysis, a
//! benchmark, or evidence that a policy or workflow is safe.
//!
//! Three simulation surfaces are available:
//!
//! - Static selection scenarios ([`Scenario`], [`run_scenarios`],
//!   [`run_with_engine`]).
//! - Temporal scenarios ([`TemporalScenario`], [`TemporalStep`],
//!   [`run_temporal_scenario`]) that progress through explicit epochs with
//!   changing contexts, policy identifiers, and algorithm catalogs, and
//!   produce structured, reproducible traces.
//! - Orchestration pipeline scenarios ([`OrchestrationScenario`],
//!   [`OrchestrationStep`], [`run_orchestration_scenario`]) that evaluate
//!   caller-facing requests against explicit provider descriptors and trace
//!   plans or explicit rejection reasons.
//!
//! Temporal scenarios validate each explicit time observation through
//! `pqc-time` before policy evaluation and selection. Missing timestamps, clock
//! rollback, excess drift, and out-of-schedule timestamps fail closed with a
//! recorded [`TemporalError`](pqc_time::TemporalError) and never fall back to a
//! previous time or algorithm.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation.

use pqc_core::{AlgorithmFamily, SecurityContext};
use pqc_engine::{Engine, EngineError, Policy, Selection};
use pqc_pqc::Provider;

mod orchestration;
mod temporal;

pub use orchestration::{
    OrchestrationScenario, OrchestrationSimulationReport, OrchestrationStep,
    OrchestrationStepOutcome, OrchestrationTraceEntry, run_orchestration_scenario,
};
pub use temporal::{
    EpochTransition, TemporalScenario, TemporalSimulationReport, TemporalStep, TemporalStepOutcome,
    TemporalTraceEntry, run_temporal_scenario,
};

/// One named policy-selection scenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    name: String,
    context: SecurityContext,
    family: AlgorithmFamily,
}

impl Scenario {
    /// Creates a scenario with a display name, context, and requested family.
    pub fn new(name: impl Into<String>, context: SecurityContext, family: AlgorithmFamily) -> Self {
        Self {
            name: name.into(),
            context,
            family,
        }
    }

    /// Returns the scenario label.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the caller-supplied security context.
    pub const fn context(&self) -> &SecurityContext {
        &self.context
    }

    /// Returns the requested algorithm family.
    pub const fn family(&self) -> AlgorithmFamily {
        self.family
    }
}

/// The scenario and the selection result produced for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioOutcome {
    scenario: Scenario,
    result: Result<Selection, EngineError>,
}

impl ScenarioOutcome {
    /// Returns the scenario that was evaluated.
    pub const fn scenario(&self) -> &Scenario {
        &self.scenario
    }

    /// Returns the selection result.
    pub const fn result(&self) -> &Result<Selection, EngineError> {
        &self.result
    }
}

/// Ordered, deterministic results for a batch of scenarios.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SimulationReport {
    outcomes: Vec<ScenarioOutcome>,
}

impl SimulationReport {
    /// Returns outcomes in input order.
    pub fn outcomes(&self) -> &[ScenarioOutcome] {
        &self.outcomes
    }

    /// Returns the number of scenarios that produced a selection.
    pub fn success_count(&self) -> usize {
        self.outcomes
            .iter()
            .filter(|outcome| outcome.result.is_ok())
            .count()
    }

    /// Returns the number of scenarios that ended with an engine error.
    pub fn failure_count(&self) -> usize {
        self.outcomes
            .iter()
            .filter(|outcome| outcome.result.is_err())
            .count()
    }

    /// Returns `true` if there are no outcomes.
    pub fn is_empty(&self) -> bool {
        self.outcomes.is_empty()
    }
}

/// Evaluates each scenario with `evaluate`, preserving input order.
pub fn run_scenarios<F>(
    scenarios: impl IntoIterator<Item = Scenario>,
    mut evaluate: F,
) -> SimulationReport
where
    F: FnMut(&Scenario) -> Result<Selection, EngineError>,
{
    let outcomes = scenarios
        .into_iter()
        .map(|scenario| {
            let result = evaluate(&scenario);
            ScenarioOutcome { scenario, result }
        })
        .collect();
    SimulationReport { outcomes }
}

/// Evaluates each scenario using an [`Engine`] and a [`Policy`].
///
/// This is a convenience wrapper around [`run_scenarios`]. It performs only
/// metadata selection; it never invokes cryptographic operations.
pub fn run_with_engine<P, S>(
    engine: &Engine<P, S>,
    policy: &dyn Policy,
    scenarios: impl IntoIterator<Item = Scenario>,
) -> SimulationReport
where
    P: Provider,
{
    run_scenarios(scenarios, |scenario| {
        engine.select_algorithm(scenario.family(), scenario.context(), policy)
    })
}
