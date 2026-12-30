//! Deterministic temporal simulation over explicit schedule and time inputs.

use std::fmt;

use ace_core::{AlgorithmDescriptor, AlgorithmFamily, PolicyPosture, SecurityContext};
use ace_engine::{Engine, EngineError, Selection, TemporalPolicy};
use ace_pqc::Provider;
use ace_time::{
    ClockPolicy, EpochId, EpochSchedule, TemporalContext, TemporalCoordinator, TemporalError,
    TemporalRequest, Timestamp,
};

const STEP_CATALOG_PROVIDER_ID: &str = "ace-sim-step-catalog";
const DEFAULT_POLICY_ID: &str = "default";

/// One step in a temporal simulation scenario.
///
/// Each step is evaluated at an explicit scheduled timestamp with an explicit
/// observed timestamp (or `None` to simulate missing time). It carries its own
/// security context, algorithm family, policy identifier, and available
/// algorithm catalog so scenarios can express changing conditions, policy
/// changes, and catalog availability changes deterministically.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalStep {
    label: String,
    scheduled_at: Timestamp,
    observed_at: Option<Timestamp>,
    context: SecurityContext,
    family: AlgorithmFamily,
    policy_id: String,
    catalog: Vec<AlgorithmDescriptor>,
}

impl TemporalStep {
    /// Creates a step with an explicit observed timestamp and no algorithms.
    pub fn new(
        label: impl Into<String>,
        scheduled_at: Timestamp,
        observed_at: Option<Timestamp>,
        context: SecurityContext,
        family: AlgorithmFamily,
    ) -> Self {
        Self {
            label: label.into(),
            scheduled_at,
            observed_at,
            context,
            family,
            policy_id: DEFAULT_POLICY_ID.to_owned(),
            catalog: Vec::new(),
        }
    }

    /// Creates a step whose observed timestamp equals its scheduled timestamp.
    pub fn scheduled(
        label: impl Into<String>,
        scheduled_at: Timestamp,
        context: SecurityContext,
        family: AlgorithmFamily,
    ) -> Self {
        Self::new(label, scheduled_at, Some(scheduled_at), context, family)
    }

    /// Sets the policy identifier used to resolve this step's posture.
    #[must_use]
    pub fn with_policy(mut self, policy_id: impl Into<String>) -> Self {
        self.policy_id = policy_id.into();
        self
    }

    /// Sets the algorithms available in the provider catalog for this step.
    #[must_use]
    pub fn with_catalog(mut self, catalog: impl IntoIterator<Item = AlgorithmDescriptor>) -> Self {
        self.catalog = catalog.into_iter().collect();
        self
    }

    /// Returns the step label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the scheduled timestamp used for drift checks.
    pub const fn scheduled_at(&self) -> Timestamp {
        self.scheduled_at
    }

    /// Returns the explicitly supplied observed timestamp, if any.
    pub const fn observed_at(&self) -> Option<Timestamp> {
        self.observed_at
    }

    /// Returns the security context for this step.
    pub const fn context(&self) -> SecurityContext {
        self.context
    }

    /// Returns the requested algorithm family.
    pub const fn family(&self) -> AlgorithmFamily {
        self.family
    }

    /// Returns the policy identifier for this step.
    pub fn policy_id(&self) -> &str {
        &self.policy_id
    }

    /// Returns the algorithm catalog supplied for this step.
    pub fn catalog(&self) -> &[AlgorithmDescriptor] {
        &self.catalog
    }

    fn request(&self) -> TemporalRequest {
        TemporalRequest::new(self.observed_at, Some(self.scheduled_at))
    }
}

/// A named temporal scenario: an epoch schedule, clock policy, and steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalScenario {
    name: String,
    schedule: EpochSchedule,
    clock_policy: ClockPolicy,
    steps: Vec<TemporalStep>,
}

impl TemporalScenario {
    /// Creates an empty temporal scenario for a validated schedule and clock
    /// policy.
    pub fn new(
        name: impl Into<String>,
        schedule: EpochSchedule,
        clock_policy: ClockPolicy,
    ) -> Self {
        Self {
            name: name.into(),
            schedule,
            clock_policy,
            steps: Vec::new(),
        }
    }

    /// Appends one step to the scenario.
    #[must_use]
    pub fn with_step(mut self, step: TemporalStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Appends several steps to the scenario.
    #[must_use]
    pub fn with_steps(mut self, steps: impl IntoIterator<Item = TemporalStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    /// Returns the scenario label.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the epoch schedule.
    pub const fn schedule(&self) -> &EpochSchedule {
        &self.schedule
    }

    /// Returns the clock validation policy.
    pub const fn clock_policy(&self) -> &ClockPolicy {
        &self.clock_policy
    }

    /// Returns the scenario steps in order.
    pub fn steps(&self) -> &[TemporalStep] {
        &self.steps
    }
}

/// An observed transition between temporal epochs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpochTransition {
    from: Option<EpochId>,
    to: EpochId,
}

impl EpochTransition {
    /// Creates a transition record.
    pub const fn new(from: Option<EpochId>, to: EpochId) -> Self {
        Self { from, to }
    }

    /// Returns the previous epoch, or `None` when entering the first epoch.
    pub const fn from(&self) -> Option<&EpochId> {
        self.from.as_ref()
    }

    /// Returns the epoch entered by this transition.
    pub const fn to(&self) -> &EpochId {
        &self.to
    }
}

/// The outcome of one simulated temporal step.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TemporalStepOutcome {
    /// Temporal validation succeeded, policy evaluation produced a posture,
    /// and the engine selected an algorithm.
    Selected(Selection),
    /// Temporal validation succeeded, but no catalog algorithm satisfied the
    /// requested family and policy posture.
    EngineError(EngineError),
    /// Temporal validation failed; policy evaluation and selection did not
    /// run (fail closed).
    TemporalError(TemporalError),
}

/// One structured, reproducible trace entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalTraceEntry {
    step: String,
    scheduled_at: Timestamp,
    observed_at: Option<Timestamp>,
    epoch: Option<EpochId>,
    transition: Option<EpochTransition>,
    policy_id: String,
    context: SecurityContext,
    family: AlgorithmFamily,
    available: Vec<AlgorithmDescriptor>,
    outcome: TemporalStepOutcome,
}

impl TemporalTraceEntry {
    /// Returns the step label.
    pub fn step(&self) -> &str {
        &self.step
    }

    /// Returns the scheduled timestamp.
    pub const fn scheduled_at(&self) -> Timestamp {
        self.scheduled_at
    }

    /// Returns the supplied observed timestamp, if any.
    pub const fn observed_at(&self) -> Option<Timestamp> {
        self.observed_at
    }

    /// Returns the accepted epoch, or `None` if temporal validation failed.
    pub const fn epoch(&self) -> Option<&EpochId> {
        self.epoch.as_ref()
    }

    /// Returns the epoch transition recorded for this step, if any.
    pub const fn transition(&self) -> Option<&EpochTransition> {
        self.transition.as_ref()
    }

    /// Returns the policy identifier supplied by the step.
    pub fn policy_id(&self) -> &str {
        &self.policy_id
    }

    /// Returns the step's security context.
    pub const fn context(&self) -> SecurityContext {
        self.context
    }

    /// Returns the requested algorithm family.
    pub const fn family(&self) -> AlgorithmFamily {
        self.family
    }

    /// Returns the catalog available for this step in canonical identifier
    /// order.
    pub fn available(&self) -> &[AlgorithmDescriptor] {
        &self.available
    }

    /// Returns the step outcome.
    pub const fn outcome(&self) -> &TemporalStepOutcome {
        &self.outcome
    }
}

/// Structured, deterministic trace for a temporal simulation run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemporalSimulationReport {
    scenario_name: String,
    entries: Vec<TemporalTraceEntry>,
}

impl TemporalSimulationReport {
    /// Returns the scenario name.
    pub fn scenario_name(&self) -> &str {
        &self.scenario_name
    }

    /// Returns trace entries in step order.
    pub fn entries(&self) -> &[TemporalTraceEntry] {
        &self.entries
    }

    /// Returns `true` if there are no trace entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the number of steps that produced a selection.
    pub fn selected_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| matches!(entry.outcome, TemporalStepOutcome::Selected(_)))
            .count()
    }

    /// Returns the number of steps that failed with a temporal or engine
    /// error.
    pub fn failure_count(&self) -> usize {
        self.entries.len() - self.selected_count()
    }

    /// Renders the trace as deterministic human-readable text.
    pub fn render_trace(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for TemporalSimulationReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "scenario: {}", self.scenario_name)?;
        for entry in &self.entries {
            write!(f, "{entry}")?;
        }
        Ok(())
    }
}

impl fmt::Display for TemporalTraceEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let observed = match self.observed_at {
            Some(timestamp) => timestamp.to_string(),
            None => "missing".to_owned(),
        };
        let epoch = match &self.epoch {
            Some(epoch) => epoch.to_string(),
            None => "none".to_owned(),
        };
        let transition = match &self.transition {
            Some(transition) => format!(
                "{}->{}",
                transition
                    .from()
                    .map_or_else(|| "none".to_owned(), ToString::to_string),
                transition.to()
            ),
            None => "none".to_owned(),
        };
        let available = self
            .available
            .iter()
            .map(|descriptor| format!("{}:{}", descriptor.id(), descriptor.status()))
            .collect::<Vec<_>>()
            .join(",");
        let outcome = match &self.outcome {
            TemporalStepOutcome::Selected(selection) => format!(
                "selected algorithm={} posture={}",
                selection.algorithm().id(),
                selection.posture()
            ),
            TemporalStepOutcome::EngineError(error) => format!("engine-error: {error}"),
            TemporalStepOutcome::TemporalError(error) => format!("temporal-error: {error}"),
        };
        writeln!(
            f,
            "step={} scheduled={} observed={} epoch={} transition={} policy={} family={} classification={:?} retention={:?} available=[{}] outcome={}",
            self.step,
            self.scheduled_at,
            observed,
            epoch,
            transition,
            self.policy_id,
            self.family,
            self.context.classification(),
            self.context.retention(),
            available,
            outcome
        )
    }
}

struct StepCatalog {
    descriptors: Vec<AlgorithmDescriptor>,
}

impl Provider for StepCatalog {
    fn provider_id(&self) -> &'static str {
        STEP_CATALOG_PROVIDER_ID
    }

    fn descriptors(&self) -> &[AlgorithmDescriptor] {
        &self.descriptors
    }
}

struct StepPolicy<'a, F> {
    policy_id: &'a str,
    resolve: &'a F,
}

impl<F> TemporalPolicy for StepPolicy<'_, F>
where
    F: Fn(&str, &SecurityContext, AlgorithmFamily, &TemporalContext) -> PolicyPosture,
{
    fn posture(
        &self,
        context: &SecurityContext,
        family: AlgorithmFamily,
        temporal: &TemporalContext,
    ) -> PolicyPosture {
        (self.resolve)(self.policy_id, context, family, temporal)
    }
}

fn canonical_catalog(descriptors: &[AlgorithmDescriptor]) -> Vec<AlgorithmDescriptor> {
    let mut available = descriptors.to_vec();
    available.sort_by(|left, right| left.id().cmp(right.id()));
    available
}

/// Runs a temporal scenario and returns a structured, reproducible trace.
///
/// `resolve` maps a step's policy identifier, security context, algorithm
/// family, and validated temporal context to a [`PolicyPosture`]. This lets a
/// scenario model explicit policy changes across steps and epochs while still
/// evaluating every selection through `ace-engine`.
///
/// Temporal validation failures fail closed: the step records a
/// [`TemporalStepOutcome::TemporalError`] and neither policy evaluation nor
/// selection runs. Rejected observations do not advance coordinator state and
/// do not change the recorded previous epoch.
pub fn run_temporal_scenario<F>(scenario: &TemporalScenario, resolve: F) -> TemporalSimulationReport
where
    F: Fn(&str, &SecurityContext, AlgorithmFamily, &TemporalContext) -> PolicyPosture,
{
    let mut coordinator =
        TemporalCoordinator::new(scenario.schedule.clone(), scenario.clock_policy);
    let mut previous_epoch: Option<EpochId> = None;
    let mut entries = Vec::with_capacity(scenario.steps.len());

    for step in &scenario.steps {
        let available = canonical_catalog(&step.catalog);
        let request = step.request();
        match coordinator.evaluate(&request) {
            Ok(temporal) => {
                let transition = if previous_epoch.as_ref() == Some(temporal.epoch()) {
                    None
                } else {
                    Some(EpochTransition::new(
                        previous_epoch.clone(),
                        temporal.epoch().clone(),
                    ))
                };
                previous_epoch = Some(temporal.epoch().clone());

                let provider = StepCatalog {
                    descriptors: step.catalog.clone(),
                };
                let engine = Engine::new(provider, ());
                let policy = StepPolicy {
                    policy_id: &step.policy_id,
                    resolve: &resolve,
                };
                let outcome = match engine.select_algorithm_at(
                    step.family,
                    &step.context,
                    &temporal,
                    &policy,
                ) {
                    Ok(selection) => TemporalStepOutcome::Selected(selection),
                    Err(error) => TemporalStepOutcome::EngineError(error),
                };
                entries.push(TemporalTraceEntry {
                    step: step.label.clone(),
                    scheduled_at: step.scheduled_at,
                    observed_at: step.observed_at,
                    epoch: Some(temporal.epoch().clone()),
                    transition,
                    policy_id: step.policy_id.clone(),
                    context: step.context,
                    family: step.family,
                    available,
                    outcome,
                });
            }
            Err(error) => entries.push(TemporalTraceEntry {
                step: step.label.clone(),
                scheduled_at: step.scheduled_at,
                observed_at: step.observed_at,
                epoch: None,
                transition: None,
                policy_id: step.policy_id.clone(),
                context: step.context,
                family: step.family,
                available,
                outcome: TemporalStepOutcome::TemporalError(error),
            }),
        }
    }

    TemporalSimulationReport {
        scenario_name: scenario.name.clone(),
        entries,
    }
}
