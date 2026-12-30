# ace-engine

Policy evaluation and orchestration planning boundary for ACE.

## Responsibilities today

- `Policy`: maps a `SecurityContext` and `AlgorithmFamily` to a
  `PolicyPosture`. Closures with the matching signature implement `Policy`
  automatically.
- `Engine<P, S>`: owns a provider catalog and a metadata state store, and
  performs deterministic algorithm selection.
- `TemporalPolicy`: maps a `SecurityContext`, `AlgorithmFamily`, and a
  validated `TemporalContext` from `ace-time` to a `PolicyPosture`. Closures
  with the matching signature implement it automatically.
- `Engine::select_algorithm_at`: temporal counterpart of `select_algorithm`;
  it uses the same filtering and ranking with a posture produced by a
  `TemporalPolicy`.
- `Selection`: the selected descriptor plus the posture that produced it.

## Selection contract

1. Evaluate the policy to obtain a posture.
2. Keep `Active` descriptors for the requested family whose class is allowed by
   the posture. `Candidate` and `Deprecated` entries are never selected.
3. Rank by class (`PostQuantum` > `Hybrid` > `Classical` for
   `PostQuantumPreferred`), then by descending declared security category
   (absent category ranks below category 1), then by ascending algorithm
   identifier.
4. Return the first candidate, or `EngineError::NoEligibleAlgorithm`.

## Temporal selection

`select_algorithm_at` takes a `TemporalContext` that can only be produced by a
successful `ace-time` `TemporalCoordinator` evaluation. Missing timestamps,
clock rollback, excess drift, and out-of-schedule timestamps fail closed in
`ace-time` before policy evaluation or selection runs. The engine itself never
reads a clock and never evaluates schedules or derives entropy from time.

## Broader scope (not implemented)

ACE's target is adaptive cryptographic orchestration across classical and
post-quantum cryptography. `ace-engine` is the proposed home of deterministic
**orchestration planning**: turning policy, context, catalog capabilities,
metadata state, explicit temporal inputs, and session intent into an
explainable plan across providers, protocols, lifecycle, and sessions
(PB-207, PB-307). If that responsibility grows too broad, a later ADR may split
it into an orchestrator crate.

Selection remains metadata planning only. The engine does not implement
cryptography, execute protocol operations, negotiate with peers, manage
sessions, read clocks, verify provider claims, or handle secrets. Time enters
only through `ace-time` as an explicit input, never as entropy.
