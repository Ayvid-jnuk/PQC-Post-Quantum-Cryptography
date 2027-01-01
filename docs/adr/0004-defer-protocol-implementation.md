# ADR-0004: Defer protocol implementation

- **Status:** Accepted
- **Date:** 2026-12-30
- **Deciders:** PQC maintainers (initial baseline)

> **Amendment (2027-01-01):** ADR-0012, ADR-0014, and ADR-0015 add direct
> provider adapters for ML-KEM-768, ML-DSA-65, X25519, and Ed25519. The
> decision to defer protocol implementation is unchanged: no wire format,
> negotiation protocol, session state machine, hybrid combiner, KDF/key
> schedule, custody boundary, or orchestration execution exists. Direct
> adapter calls handle transient secret material but are pre-alpha and not a
> protocol.

## Context

The project brief explicitly asks for an engineering foundation, not encryption
protocols yet. Protocol design is high-risk: negotiation, hybrid combiners,
transcript binding, failure semantics, and key lifecycle integration are easy
to get subtly wrong. Implementing a protocol before provider evaluation,
reviewed design, and cleared test plans would create a misleading artifact that
looks usable.

## Decision

The `0.1.0` foundation implements only:

- domain types and validation;
- provider metadata catalog;
- metadata-only key lifecycle state;
- deterministic policy selection;
- a facade, simulation harness, and test fixtures.

It does not implement or specify:

- key generation, encapsulation/decapsulation, signing/verification, AEAD, or
  key derivation operations;
- a wire format, negotiation protocol, or session state machine;
- hybrid combiners or key schedules;
- key custody or secret storage.

[protocol-design.md](../protocol-design.md) records pre-design constraints and
open questions only. Protocol implementation starts only when the exit criteria
there are met, including an accepted scope ADR, reviewed specification, updated
threat model, provider decision, test plan, and independent design review.

## Consequences

### Positive

- No one can mistake the initial repository for a usable encryption library.
- Architecture and threat model can evolve before being locked to a protocol.
- Review effort focuses on getting scope, boundaries, and provider choices
  right first.

### Negative / trade-offs

- The project cannot demonstrate end-to-end cryptographic functionality yet.
- Documentation is intentionally heavy relative to code.
- Early adopters must wait for Phase 2+ work.

## Alternatives considered

- **Implement a minimal hybrid KEM prototype now.** Rejected: would require
  selecting providers, combiner details, and operation APIs before review.
- **Provide a toy protocol for demonstration.** Rejected: toy cryptography
  invites misuse and undermines the project's claims discipline.
- **Write only code and defer docs.** Rejected: constraints and threat model
  must exist before implementation, not after.

## Follow-up

The Phase 2 design gate in [roadmap.md](../roadmap.md) is mandatory. A future
ADR may supersede this decision only after the gate is satisfied and recorded.
