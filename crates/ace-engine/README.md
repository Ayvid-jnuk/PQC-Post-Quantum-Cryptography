# ace-engine

Policy evaluation and orchestration planning boundary for ACE.

## Responsibilities today

- `Policy`: maps a `SecurityContext` and `AlgorithmFamily` to a
  `PolicyPosture`. Closures with the matching signature implement `Policy`
  automatically.
- `Engine<P, S>`: owns a provider catalog and a metadata state store, and
  performs deterministic algorithm selection.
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

## Broader scope (not implemented)

ACE's target is adaptive cryptographic orchestration across classical and
post-quantum cryptography. `ace-engine` is the proposed home of deterministic
**orchestration planning**: turning policy, context, catalog capabilities,
metadata state, explicit temporal inputs, and session intent into an
explainable plan across providers, protocols, lifecycle, and sessions
(PB-207, PB-307). If that responsibility grows too broad, a later ADR may split
it into an orchestrator crate.

Selection remains metadata planning only. The engine does not implement
cryptography, execute protocol operations, negotiate with peers, evaluate
schedules, manage sessions, read clocks, verify provider claims, or handle
secrets. Time enters only as an explicit future input, never as entropy.
