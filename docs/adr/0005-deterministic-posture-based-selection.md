# ADR-0005: Deterministic posture-based selection

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (initial baseline)

## Context

The "adaptive" part of PQC needs a first, testable meaning. Algorithm selection
must be predictable, explainable, and free of hidden fallback. A full policy
language, scoring engine, or peer negotiation protocol would be premature
before protocol and provider decisions. The foundation needs a minimal model
that demonstrates policy separation without implying security guarantees.

## Decision

1. A `Policy` maps `(&SecurityContext, AlgorithmFamily)` to a
   `PolicyPosture`. There is **no default policy**; callers must supply one.
2. Postures:
   - `ClassicalOnly`: only `Classical`.
   - `PostQuantumRequired`: only `PostQuantum`.
   - `HybridRequired`: only `Hybrid`.
   - `PostQuantumPreferred`: all classes allowed, ranked `PostQuantum` >
     `Hybrid` > `Classical`.
   - `HybridPreferred`: added by [ADR-0011](0011-deterministic-orchestration-pipeline.md);
     all classes allowed, ranked `Hybrid` > `PostQuantum` > `Classical` when a
     provider explicitly declares hybrid metadata.
3. The engine filters provider descriptors to:
   - requested family,
   - `Active` status only (`Candidate` and `Deprecated` excluded),
   - class allowed by the posture.
4. Remaining candidates are ranked by:
   - descending class priority (varies for `PostQuantumPreferred` and
     `HybridPreferred`),
   - descending declared NIST category, with absent category below category 1,
   - ascending `AlgorithmId` for deterministic tie-breaking.
5. The top candidate is returned with the posture in a `Selection`. If none
   match, `EngineError::NoEligibleAlgorithm` is returned. There is no fallback
   outside the posture.
6. Descriptor metadata is treated as a provider declaration, not verified fact.
   The policy is caller-owned configuration; policy mistakes are not prevented.

## Consequences

### Positive

- Selection is deterministic, independent of catalog order, and easy to test.
- "What was selected and under what posture" is explicit in the result.
- Deprecated algorithms cannot be silently chosen.
- The model is small enough to revise before protocol work.

### Negative / trade-offs

- The posture vocabulary is coarse and may not cover regulatory or peer
  constraints.
- `PostQuantumPreferred` ordering (`PostQuantum` before `Hybrid`) is an
  explicit policy choice that some users may disagree with; they can use
  `HybridRequired` or `PostQuantumRequired`.
- NIST category ties are broken by identifier, which may not match a user's
  preference for key sizes, performance, or vendor.
- A caller can deliberately choose a posture unsuitable for long-lived data.

## Alternatives considered

- **Provider/catalog order as priority.** Rejected: selection would depend on
  catalog construction order and hide policy in adapter code.
- **Weighted scoring.** Rejected: premature complexity and opaque trade-offs.
- **Randomized selection.** Rejected: non-deterministic and not useful for
  policy control.
- **Default conservative policy.** Rejected: hidden assumptions; caller must
  choose explicitly.

## Follow-up

Phase 5 may extend context inputs and policy validation (PB-501, PB-505).
Changes to ranking or postures require a new ADR or an update to this one with
tests.
