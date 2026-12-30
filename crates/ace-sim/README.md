# ace-sim

Deterministic, in-memory scenario simulation for ACE policy and, in future,
orchestration, temporal, lifecycle, session, and recovery planning.

## Current scope

- `Scenario`: a named combination of security context and requested algorithm
  family.
- `run_scenarios`: evaluate scenarios with caller-supplied logic.
- `run_with_engine`: evaluate scenarios through an `Engine` and `Policy`.
- `SimulationReport`: ordered outcomes with success and failure counts.

## Planned expansion

ACE's scope includes simulation, benchmarking, and adversarial evaluation.
`ace-sim` is the deterministic **simulation** component: it is intended to model
temporal schedules, key evolution, session lifecycles, compromise/recovery
plans, and adversarial what-if scenarios using explicit inputs. Real
implementation timing belongs to the proposed non-production `ace-bench`
crate, not here.

## Limits

The simulator performs no cryptography, I/O, networking, wall-clock timing,
clocks, or randomness. Any future time value must be an explicit scenario
input, never read from a clock and never used as entropy. Simulation is a
planning aid, not a security evaluation, formal analysis, benchmark, or
evidence that a policy, orchestration plan, or recovery workflow is safe.
