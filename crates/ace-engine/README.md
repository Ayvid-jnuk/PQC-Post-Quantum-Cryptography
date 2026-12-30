# ace-engine

Deterministic policy evaluation and orchestration boundary for ACE.

## Responsibilities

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

Selection is metadata planning only. The engine does not implement cryptography,
execute protocol operations, negotiate with peers, or verify provider claims.
