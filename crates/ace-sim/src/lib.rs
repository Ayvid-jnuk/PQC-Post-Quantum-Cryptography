//! # ACE Sim
//!
//! Deterministic, in-memory scenario runner for policy and catalog experiments.
//!
//! The simulator is a thin harness around caller-supplied evaluation logic. It
//! performs no cryptography, no I/O, no network access, and no timing. It is
//! intended to make policy behavior easy to inspect and test; it is not a
//! security evaluation, a formal analysis, or evidence that a policy is safe.
//!
//! ## Status
//!
//! Pre-alpha engineering foundation.

use ace_core::{AlgorithmFamily, SecurityContext};
use ace_engine::{Engine, EngineError, Policy, Selection};
use ace_pqc::Provider;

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
