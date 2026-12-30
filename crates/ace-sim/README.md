# ace-sim

Deterministic, in-memory scenario simulation for ACE policies and provider
catalogs.

## Scope

- `Scenario`: a named combination of security context and requested algorithm
  family.
- `run_scenarios`: evaluate scenarios with caller-supplied logic.
- `run_with_engine`: evaluate scenarios through an `Engine` and `Policy`.
- `SimulationReport`: ordered outcomes with success and failure counts.

The simulator performs no cryptography, I/O, networking, or timing. It is a
policy-inspection aid, not a security evaluation, formal analysis, or evidence
that a policy is safe.
