# pqc-sim

Deterministic, in-memory scenario simulation for PQC policy and, in future,
orchestration, temporal, lifecycle, session, and recovery planning.

## Current scope

Static selection scenarios:

- `Scenario`: a named combination of security context and requested algorithm
  family.
- `run_scenarios`: evaluate scenarios with caller-supplied logic.
- `run_with_engine`: evaluate scenarios through an `Engine` and `Policy`.
- `SimulationReport`: ordered outcomes with success and failure counts.

Temporal scenarios:

- `TemporalStep` / `TemporalScenario`: explicit scheduled and observed
  timestamps, security context, algorithm family, policy identifier, and
  available algorithm catalog per step, over an `pqc-time` epoch schedule and
  `ClockPolicy`.
- `run_temporal_scenario`: validates each observation through
  `TemporalCoordinator`, evaluates the resolved `TemporalPolicy` through
  `Engine::select_algorithm_at`, and records a structured trace.
- `TemporalTraceEntry` / `TemporalSimulationReport`: deterministic trace
  entries with epoch, epoch transition, policy identifier, canonical catalog,
  selected algorithm and posture, or typed engine/temporal error. Temporal
  failures fail closed with no policy evaluation or selection.
- `render_trace`: deterministic human-readable rendering of the trace.

Temporal scenarios can model changing security contexts, policy identifiers
(including time-dependent policy resolution), algorithm availability, and
epoch transitions across a session without any cryptography or clock access.

Orchestration pipeline scenarios:

- `OrchestrationStep` / `OrchestrationScenario`: a caller-facing
  `CryptographicRequest` plus explicit provider descriptors (identifier,
  declared availability, declared algorithm catalogs, and declared per-algorithm
  operation capabilities) per step.
- `run_orchestration_scenario`: evaluates each step through `Orchestrator` and
  records canonical provider discovery plus either an `ExecutionPlan` or an
  `OrchestrationError` with explicit rejection reasons.
- `OrchestrationTraceEntry` / `OrchestrationSimulationReport`: deterministic
  structured trace and human-readable rendering with planned/rejected counts,
  per-provider declared operations, and each plan's declared executable
  operations. Unavailable providers and metadata-only fixtures never report
  executable operations.

## Planned expansion

PQC's scope includes simulation, benchmarking, and adversarial evaluation.
`pqc-sim` is the deterministic **simulation** component: temporal scenarios and
traces now cover Sprint 1, and future work expands toward key evolution,
session lifecycles, compromise/recovery plans, and adversarial what-if
scenarios using explicit inputs. Real implementation timing belongs to the
proposed non-production `pqc-bench` crate, not here.

## Limits

The simulator performs no cryptography, I/O, networking, wall-clock timing,
clocks, or randomness. Any future time value must be an explicit scenario
input, never read from a clock and never used as entropy. Simulation is a
planning aid, not a security evaluation, formal analysis, benchmark, or
evidence that a policy, orchestration plan, or recovery workflow is safe.
