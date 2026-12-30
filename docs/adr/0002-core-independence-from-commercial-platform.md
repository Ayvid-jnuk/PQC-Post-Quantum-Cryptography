# ADR-0002: Core independence from commercial platform and paid APIs

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (initial baseline)

## Context

Cryptographic tooling can drift toward vendor lock-in: telemetry, remote policy
distribution, license checks, hosted key services, or "enterprise" features
that become mandatory for normal use. The project brief requires the core to
remain independent of any future paid API or commercial platform.

## Decision

1. `pqc-core` has no third-party dependencies and contains no telemetry,
   licensing, network, or commercial types. It is MIT-licensed.
2. Default builds of `pqc-engine` and `pqc-sdk` are offline libraries. They do
   not contact any service for policy, configuration, updates, or validation.
3. All policy evaluation is local and caller-driven. There is no remote policy
   fetch, feature flag check, or kill switch.
4. Any future hosted service, paid API, dashboard, or commercial product must
   live outside the core crates and remain optional. Using PQC must never
   require an account, license key, or proprietary component.
5. Optional integrations must be additive, opt-in, off by default, and unable
   to change `pqc-core` semantics. If an optional integration cannot be removed
   without breaking basic use, it does not belong in this workspace.
6. No "open-core" boundary may place security-relevant fixes or basic
   post-quantum functionality behind a paid tier.

## Consequences

### Positive

- Users can audit and depend on a self-contained, offline core.
- No availability, privacy, or pricing dependency on an external service.
- Supply-chain surface stays small and visible.
- Community contributions are not constrained by a commercial roadmap.

### Negative / trade-offs

- Managed conveniences (hosted policy UI, key management, telemetry dashboards)
  are not built in; they must be separate projects if ever needed.
- Integrators must implement their own policy distribution and operations
  tooling, or use separate optional crates.
- Enforcement is partly by review: keeping telemetry or network code out of
  default crates requires vigilance in code review and CI.

## Alternatives considered

- **Open-core with optional cloud SDK in the workspace.** Rejected: blurs the
  boundary, and "optional" commercial dependencies tend to become defaults.
- **Remote policy service as primary configuration.** Rejected: availability
  and trust dependency, conflicts with offline determinism.
- **No formal policy; rely on good intentions.** Rejected: the constraint is
  important enough to document and check.

## Follow-up

Phase 5 includes a core independence audit (PB-504). Any proposed optional
integration requires an ADR demonstrating compliance with this decision.
