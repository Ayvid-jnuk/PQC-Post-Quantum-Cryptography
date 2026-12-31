//! Deterministic orchestration-pipeline simulation over explicit requests and
//! provider descriptors.

use std::fmt;

use pqc_core::CryptographicRequest;
use pqc_engine::{ExecutionPlan, OrchestrationError, Orchestrator};
use pqc_pqc::ProviderDescriptor;

/// One step in an orchestration scenario: a request and the explicit provider
/// descriptors available for that step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchestrationStep {
    label: String,
    request: CryptographicRequest,
    providers: Vec<ProviderDescriptor>,
}

impl OrchestrationStep {
    /// Creates a step with no providers.
    pub fn new(label: impl Into<String>, request: CryptographicRequest) -> Self {
        Self {
            label: label.into(),
            request,
            providers: Vec::new(),
        }
    }

    /// Adds an explicit provider descriptor to this step.
    #[must_use]
    pub fn with_provider(mut self, provider: ProviderDescriptor) -> Self {
        self.providers.push(provider);
        self
    }

    /// Adds several explicit provider descriptors to this step.
    #[must_use]
    pub fn with_providers(
        mut self,
        providers: impl IntoIterator<Item = ProviderDescriptor>,
    ) -> Self {
        self.providers.extend(providers);
        self
    }

    /// Returns the step label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the caller-facing cryptographic request.
    pub const fn request(&self) -> &CryptographicRequest {
        &self.request
    }

    /// Returns the explicit provider descriptors supplied for this step.
    pub fn providers(&self) -> &[ProviderDescriptor] {
        &self.providers
    }
}

/// A named sequence of orchestration steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchestrationScenario {
    name: String,
    steps: Vec<OrchestrationStep>,
}

impl OrchestrationScenario {
    /// Creates an empty orchestration scenario.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            steps: Vec::new(),
        }
    }

    /// Appends one step.
    #[must_use]
    pub fn with_step(mut self, step: OrchestrationStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Appends several steps.
    #[must_use]
    pub fn with_steps(mut self, steps: impl IntoIterator<Item = OrchestrationStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    /// Returns the scenario name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the scenario steps in order.
    pub fn steps(&self) -> &[OrchestrationStep] {
        &self.steps
    }
}

/// Outcome of one orchestration simulation step.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OrchestrationStepOutcome {
    /// The pipeline produced a metadata-only execution plan.
    Planned(ExecutionPlan),
    /// The pipeline rejected the request with explicit reasons.
    Rejected(OrchestrationError),
}

/// One structured, reproducible orchestration trace entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchestrationTraceEntry {
    step: String,
    request: CryptographicRequest,
    providers: Vec<ProviderDescriptor>,
    outcome: OrchestrationStepOutcome,
}

impl OrchestrationTraceEntry {
    /// Returns the step label.
    pub fn step(&self) -> &str {
        &self.step
    }

    /// Returns the request evaluated by this step.
    pub const fn request(&self) -> &CryptographicRequest {
        &self.request
    }

    /// Returns the discovered providers in canonical order.
    pub fn providers(&self) -> &[ProviderDescriptor] {
        &self.providers
    }

    /// Returns the plan or rejection produced for this step.
    pub const fn outcome(&self) -> &OrchestrationStepOutcome {
        &self.outcome
    }
}

/// Structured, deterministic trace for an orchestration simulation run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchestrationSimulationReport {
    scenario_name: String,
    entries: Vec<OrchestrationTraceEntry>,
}

impl OrchestrationSimulationReport {
    /// Returns the scenario name.
    pub fn scenario_name(&self) -> &str {
        &self.scenario_name
    }

    /// Returns trace entries in step order.
    pub fn entries(&self) -> &[OrchestrationTraceEntry] {
        &self.entries
    }

    /// Returns `true` if there are no trace entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the number of steps that produced a plan.
    pub fn planned_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| matches!(entry.outcome, OrchestrationStepOutcome::Planned(_)))
            .count()
    }

    /// Returns the number of steps that were rejected.
    pub fn rejected_count(&self) -> usize {
        self.entries.len() - self.planned_count()
    }

    /// Renders the trace as deterministic human-readable text.
    pub fn render_trace(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for OrchestrationSimulationReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "scenario: {}", self.scenario_name)?;
        for entry in &self.entries {
            write!(f, "{entry}")?;
        }
        Ok(())
    }
}

impl fmt::Display for OrchestrationTraceEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let requirements = self.request.security_requirements();
        let minimum = requirements
            .minimum_category()
            .map_or_else(|| "none".to_owned(), |category| category.to_string());
        let capabilities = self
            .request
            .supported_capabilities()
            .classes()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let providers = self
            .providers
            .iter()
            .map(|provider| {
                let algorithms = provider
                    .descriptors()
                    .iter()
                    .map(|descriptor| {
                        format!(
                            "{}:{}:{}:ops[{}]",
                            descriptor.id(),
                            descriptor.class(),
                            descriptor.status(),
                            provider.operations_for(descriptor.id())
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "{}:{}:[{}]",
                    provider.provider_id(),
                    availability_label(provider),
                    algorithms
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        let outcome = match &self.outcome {
            OrchestrationStepOutcome::Planned(plan) => format!(
                "planned provider={} configuration={} posture={} executable-operations=[{}] explanation={}",
                plan.provider_id(),
                plan.configuration().id(),
                plan.policy_decision().posture(),
                plan.executable_operations(),
                plan.explanation()
            ),
            OrchestrationStepOutcome::Rejected(error) => format!("rejected {error}"),
        };
        writeln!(
            f,
            "step={} family={} classification={:?} retention={:?} posture={} minimum-category={} capabilities=[{}] providers=[{}] outcome={}",
            self.step,
            self.request.family(),
            self.request.classification(),
            self.request.retention(),
            requirements.posture(),
            minimum,
            capabilities,
            providers,
            outcome
        )
    }
}

fn availability_label(provider: &ProviderDescriptor) -> &'static str {
    if provider.availability().is_available() {
        "available"
    } else {
        "unavailable"
    }
}

/// Runs an orchestration scenario and returns a structured, reproducible trace.
///
/// Each step builds a fresh [`Orchestrator`] from that step's explicit provider
/// descriptors and evaluates its request. The simulator performs no
/// cryptographic operations, I/O, networking, clock reads, or timing.
pub fn run_orchestration_scenario(
    scenario: &OrchestrationScenario,
) -> OrchestrationSimulationReport {
    let entries = scenario
        .steps
        .iter()
        .map(|step| {
            let orchestrator = Orchestrator::new().with_providers(step.providers.clone());
            let providers = orchestrator.discover_capabilities();
            let outcome = match orchestrator.plan(&step.request) {
                Ok(plan) => OrchestrationStepOutcome::Planned(plan),
                Err(error) => OrchestrationStepOutcome::Rejected(error),
            };
            OrchestrationTraceEntry {
                step: step.label.clone(),
                request: step.request.clone(),
                providers,
                outcome,
            }
        })
        .collect();

    OrchestrationSimulationReport {
        scenario_name: scenario.name.clone(),
        entries,
    }
}
