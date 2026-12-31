# pqc-engine

Policy evaluation and orchestration planning boundary for PQC.

## Responsibilities today

- `Policy`: maps a `SecurityContext` and `AlgorithmFamily` to a
  `PolicyPosture`. Closures with the matching signature implement `Policy`
  automatically.
- `Engine<P, S>`: owns a provider catalog and a metadata state store, and
  performs deterministic algorithm selection.
- `TemporalPolicy`: maps a `SecurityContext`, `AlgorithmFamily`, and a
  validated `TemporalContext` from `pqc-time` to a `PolicyPosture`. Closures
  with the matching signature implement it automatically.
- `Engine::select_algorithm_at`: temporal counterpart of `select_algorithm`;
  it uses the same filtering and ranking with a posture produced by a
  `TemporalPolicy`.
- `Selection`: the selected descriptor, the posture that produced it, and
  `executable_operations` declared by the selected available provider.
- `Orchestrator`: deterministic single-request orchestration pipeline over
  explicit provider descriptors, producing `ExecutionPlan`s or
  `OrchestrationError::NoEligibleConfiguration` with typed `RejectionReason`s.
- `PolicyDecision`, `ExecutionPlan`, and `RejectionReason`: effective policy
  decision, selected configuration/provider/declared executable operations and
  explanation, and explicit rejection reasons.

## Orchestration pipeline

`Orchestrator::plan(&CryptographicRequest)` discovers provider capabilities in
canonical order, rejects duplicate provider identifiers, records unavailable
providers as `ProviderUnavailable` rejections, and keeps only `Active`
descriptors matching family, posture, caller-supported capabilities, and any
minimum declared category. Eligible configurations are ranked by posture class
rank, descending declared category, ascending algorithm identifier, then
ascending provider identifier. The plan records the original request, selected
descriptor, provider identifier, policy decision, declared
`executable_operations` for the selected algorithm, and a metadata-only
explanation. `Engine::select_algorithm` and `select_algorithm_at` reject an
unavailable provider with `EngineError::ProviderUnavailable` and expose the
selected provider's declared operations on `Selection`.

Declared capabilities, provider availability, and executable-operation
declarations are distinct: metadata-only providers report no executable
operations, and a non-empty set is an adapter declaration rather than a runtime
guarantee. The engine contains no algorithm-specific code, performs no
cryptographic operation, and does not establish cryptographic security.

## Selection contract

1. Evaluate the policy to obtain a posture.
2. Keep `Active` descriptors for the requested family whose class is allowed by
   the posture. `Candidate` and `Deprecated` entries are never selected.
3. Rank by class (`PostQuantum` > `Hybrid` > `Classical` for
   `PostQuantumPreferred`; `Hybrid` > `PostQuantum` > `Classical` for
   `HybridPreferred` over declared metadata), then by descending declared security category
   (absent category ranks below category 1), then by ascending algorithm
   identifier.
4. Return the first candidate, or `EngineError::NoEligibleAlgorithm`.

## Temporal selection

`select_algorithm_at` takes a `TemporalContext` that can only be produced by a
successful `pqc-time` `TemporalCoordinator` evaluation. Missing timestamps,
clock rollback, excess drift, and out-of-schedule timestamps fail closed in
`pqc-time` before policy evaluation or selection runs. The engine itself never
reads a clock and never evaluates schedules or derives entropy from time.

## Broader scope (not implemented)

PQC's target is adaptive cryptographic orchestration across classical and
post-quantum cryptography. The Sprint 1 `Orchestrator` covers one request over
explicit provider descriptors ([ADR-0011](../../docs/adr/0011-deterministic-orchestration-pipeline.md)).
Deterministic multi-step **orchestration planning** across metadata state,
explicit temporal inputs, lifecycle, and session intent remains proposed
(PB-207, PB-307). If that responsibility grows too broad, a later ADR may split
it into an orchestrator crate.

Selection and the pipeline remain metadata planning only. The engine does not
implement cryptography, execute provider operations, bind plans to execution,
execute protocol operations, negotiate with peers, manage sessions, read
clocks, verify provider claims, or handle secrets. Time enters only through
`pqc-time` as an explicit input, never as entropy.
