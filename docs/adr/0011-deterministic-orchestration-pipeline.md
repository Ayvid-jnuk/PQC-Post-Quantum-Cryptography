# ADR-0011: Deterministic metadata-only orchestration pipeline

- **Status:** Accepted (extended by [ADR-0012](0012-ml-kem-provider-integration.md)
  and [ADR-0014](0014-ml-dsa-provider-integration.md))
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (Sprint 1 orchestration pipeline slice)
- **Related:** [ADR-0005](0005-deterministic-posture-based-selection.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0009](0009-proposed-component-additions.md),
  [ADR-0012](0012-ml-kem-provider-integration.md)

> **Extension (2026-12-31):** ADR-0012 adds generic per-algorithm operation
> capability declarations to provider descriptors and `executable_operations`
> to `Selection` and `ExecutionPlan`. The pipeline remains metadata planning
> over declarations and still never executes cryptographic operations.

## Context

The foundation already provides deterministic single-family selection through
`Policy` and `Engine::select_algorithm`, plus temporal selection through
`TemporalPolicy` and `select_algorithm_at`. It does not yet provide a
caller-facing request that combines algorithm family, security requirements,
data sensitivity, retention, and caller-supported capabilities, nor a
deterministic pipeline that discovers explicit provider capabilities, rejects
unsafe configurations with explicit reasons, and produces an explainable plan.

This sprint slice is requested ahead of the nominal Phase 2/3 design gates to
turn the existing selection foundation into an executable orchestration
pipeline. It remains metadata planning only: no cryptographic operation, key
handling, protocol, or invented hybrid construction is added.

## Decision

1. **Request vocabulary lives in `pqc-core`.** `CryptographicRequest` combines
   an `AlgorithmFamily`, an existing `SecurityContext` (data classification and
   retention), `SecurityRequirements` (posture and optional minimum declared
   NIST category), and `SupportedCapabilities` (the algorithm classes the
   caller supports). Requests are non-secret planning input.
2. **Hybrid preference is an additive posture.** `PolicyPosture::HybridPreferred`
   allows all classes and ranks declared `Hybrid` metadata above `PostQuantum`
   above `Classical`. It never synthesises a hybrid construction; if no provider
   declares hybrid metadata for the family, the next eligible class is ranked
   or the request is rejected when the posture is `HybridRequired`.
3. **Providers declare availability explicitly.** The provider boundary adds
   `ProviderAvailability` (`Available` or `Unavailable`, defaulting to
   `Available` for existing fixtures) and `ProviderDescriptor`, an explicit
   snapshot of provider identifier, availability, and declared algorithm
   descriptors. `Provider::provider_descriptor` captures this metadata.
4. **`Orchestrator` discovers, filters, ranks, and plans.** It captures explicit
   provider descriptors (from adapters or supplied directly) in canonical order,
   rejects duplicate provider identifiers, ignores unavailable providers, and
   considers only `Active` descriptors whose family matches, whose class is
   permitted by the posture and caller capabilities, and whose declared category
   meets any minimum requirement. Eligible configurations are ranked by
   posture class rank, descending declared category, ascending algorithm
   identifier, then ascending provider identifier.
5. **Plans are explicit and metadata-only.** `ExecutionPlan` contains the
   original request, selected configuration descriptor, provider identifier,
   `PolicyDecision`, and a deterministic explanation that explicitly labels the
   result as metadata planning and not evidence of cryptographic security.
6. **Failures are explicit.** `OrchestrationError::NoEligibleConfiguration`
   carries deterministic `RejectionReason` values covering no providers,
   duplicate providers, unavailable providers, unsupported family, deprecated,
   candidate, or otherwise non-selectable status, posture-incompatible class,
   caller-unsupported class, and insufficient declared category. Nothing outside
   the eligible set can silently pass.
7. **Simulation uses the same pipeline and descriptors.** `pqc-sim` adds
   `OrchestrationScenario`, `OrchestrationStep`, and
   `run_orchestration_scenario`, producing reproducible traces of plans and
   explicit rejections without cryptography, clocks, I/O, or timing.

## Consequences

### Positive

- The caller-facing request, discovery, eligibility, ranking, plan, and
  rejection surface are explicit, deterministic, and provider-neutral.
- Existing `Policy`/`Engine` selection and temporal APIs are preserved.
- Simulator traces and examples exercise the same production planning path.
- Unavailable, deprecated, candidate, unsupported, and incompatible
  configurations cannot be silently selected.

### Negative / trade-offs

- Provider availability is declared metadata, not a live health check.
- The ranking is coarse and policy-owned; a caller can still choose a posture
  unsuitable for its data.
- The plan covers one selection step, not multi-step protocol or session
  execution, key lifecycle state, peer negotiation, or provider operations.
- Metadata selection remains unverified and does not establish cryptographic
  security.

## Alternatives considered

- **Extend `Engine::select_algorithm` only.** Rejected: it lacks multi-provider
  discovery, explicit availability, caller capabilities, plan explanation, and
  structured rejection reasons.
- **Create a new crate or trait hierarchy.** Rejected: unnecessary for a
  single-request pipeline; `pqc-engine` remains the orchestration home.
- **Invent hybrid selection from classical and PQC components.** Rejected:
  hybrids are selected only when a provider explicitly declares `Hybrid`
  metadata; no construction or combiner is implemented.
- **Return a string error for rejection.** Rejected: explicit typed reasons and
  stable ordering are needed for tests, simulation traces, and explanations.
