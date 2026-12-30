# Architecture

- **Status:** initial engineering foundation (pre-alpha)
- **Last reviewed:** 2026-12-30
- **Related ADRs:** [0001](adr/0001-workspace-and-crate-boundaries.md),
  [0002](adr/0002-core-independence-from-commercial-platform.md),
  [0003](adr/0003-no-custom-cryptography.md),
  [0004](adr/0004-defer-protocol-implementation.md),
  [0005](adr/0005-deterministic-posture-based-selection.md),
  [0006](adr/0006-state-crate-is-metadata-only.md)

## Purpose of this document

This document describes the intended shape of ACE, what the current foundation
actually implements, and where the boundaries are between policy, providers,
state, and any future protocol work. It is a design map, not a security
assurance document.

## Goals

- Separate **policy** (what an application requires) from **implementation**
  (which vetted library performs an operation).
- Make algorithm choice **explicit and deterministic** for a given catalog,
  context, and policy.
- Keep the core domain model small, dependency-free, and independent of any
  commercial service or paid API.
- Make cryptographic agility a first-class concern, including migration away
  from classical-only public-key algorithms.
- Provide a repository where security-relevant changes require design review,
  tests, and documentation.
- Keep the foundation honest: no primitives, protocols, or guarantees before
  they are designed, implemented, tested, and reviewed.

## Non-goals

- Implementing cryptographic primitives or inventing new ones.
- Shipping a wire protocol in the initial foundation.
- Providing a key custody solution or HSM integration.
- Acting as a certified cryptographic module.
- Replacing TLS, IKE, or application-level security protocols.
- Offering a hosted control plane, paid API, or proprietary feature gate in the
  core crates.

## Crate boundaries

ACE is a Cargo workspace with seven crates:

| Crate | Layer | Allowed dependencies | Responsibility |
| --- | --- | --- | --- |
| `ace-core` | Domain | **none** | IDs, metadata, context, postures, validation errors |
| `ace-pqc` | Provider boundary | `ace-core` | Provider catalog trait; future vetted-library adapters |
| `ace-state` | State | `ace-core` | Metadata-only key records, lifecycle rules, store contract |
| `ace-engine` | Orchestration | `ace-core`, `ace-pqc`, `ace-state` | Policy evaluation and deterministic selection |
| `ace-sdk` | Facade | `ace-core`, `ace-pqc`, `ace-state`, `ace-engine` | Re-exports and common prelude; no added logic |
| `ace-sim` | Simulation | `ace-core`, `ace-pqc`, `ace-engine` | Deterministic scenario runner for policy experiments |
| `ace-testkit` | Test support | `ace-core`, `ace-pqc` | Test provider and fixture helpers; not production code |

### Dependency rules

1. **`ace-core` is the root and has no dependencies.** It does not depend on
   `std` I/O, networking, clocks, randomness, serialization, async runtimes, or
   any commercial SDK. Today it uses only `std` formatting and string types.
2. **Dependencies point inward toward `ace-core`.** No lower layer depends on
   `ace-engine` or `ace-sdk`.
3. **`ace-pqc` owns the provider boundary.** Any future call into a third-party
   cryptographic library must live behind this boundary, not in `ace-core` or
   `ace-engine`.
4. **`ace-state` owns metadata state only.** It must not become a secret store.
5. **`ace-engine` orchestrates; it does not implement cryptography.** It
   evaluates policy, filters and ranks declared metadata, and will coordinate
   future ports through interfaces.
6. **`ace-sdk` adds no behavior.** It is a convenience and stability boundary.
7. **`ace-sim` and `ace-testkit` are non-production aids.** Test fixtures and
   simulation must never be reachable from production cryptography paths.

The workspace lints and CI enforce `unsafe_code = "forbid"` and check that
`ace-core` has no normal dependencies. See
[security-invariants.md](security-invariants.md).

## Current foundation (implemented)

The current codebase contains the following components.

### 1. Domain vocabulary (`ace-core`)

- `AlgorithmId`: lowercase ASCII slug (for example `ml-kem-768`), validated at
  construction. An identifier is only a label, never evidence of availability
  or assurance.
- `AlgorithmDescriptor`: declared metadata — identifier, `AlgorithmFamily`,
  `AlgorithmClass`, optional `SecurityCategory` (NIST category 1–5 as declared
  by a provider), and `AlgorithmStatus`.
- `AlgorithmStatus`: `Candidate` (not selectable), `Active` (selectable),
  `Deprecated` (never newly selected).
- `SecurityContext`: caller-supplied `DataClassification` and
  `RetentionHorizon`.
- `PolicyPosture`: `ClassicalOnly`, `PostQuantumPreferred`,
  `PostQuantumRequired`, `HybridRequired`.

`ace-core` does not verify that any descriptor is true. It defines vocabulary
and local validation only.

### 2. Provider boundary (`ace-pqc`)

`Provider` is a read-only catalog trait:

- `provider_id() -> &str`
- `descriptors() -> &[AlgorithmDescriptor]`
- default `descriptor(&AlgorithmId) -> Option<&AlgorithmDescriptor>`

No operation-level trait exists yet. This is intentional: defining key,
ciphertext, signature, or error types before the protocol design and provider
evaluation would freeze an API around an unvalidated model.

### 3. Metadata state (`ace-state`)

- `KeyId`: validated opaque identifier.
- `KeyRecord`: identifier, algorithm identifier, `KeyStatus`, creation and
  optional expiry timestamps (Unix epoch seconds supplied by the caller).
- `KeyStatus`: `Pending`, `Active`, `Retired`, `Compromised`, `Destroyed`, with
  an explicit transition function.
- `StateStore`: persistence contract for records.
- `MemoryStateStore`: deterministic in-memory reference implementation.

The crate has no field for secret keys, seeds, or shared secrets. It never reads
a clock. Deleting a record removes metadata only and is not cryptographic
erasure. See [ADR-0006](adr/0006-state-crate-is-metadata-only.md).

### 4. Policy selection (`ace-engine`)

`Policy` maps `(&SecurityContext, AlgorithmFamily)` to `PolicyPosture`.
`Engine<P, S>` owns a provider and a metadata state store and exposes
`select_algorithm`.

Selection algorithm:

1. Evaluate `policy.posture(context, family)`.
2. Filter the provider catalog to descriptors where:
   - `descriptor.family() == family`,
   - `descriptor.status().is_selectable()` (that is, `Active`), and
   - `posture.allows(descriptor.class())`.
3. Sort remaining candidates by:
   - descending class rank. For `PostQuantumPreferred` the rank is
     `PostQuantum` (3) > `Hybrid` (2) > `Classical` (1). Other postures allow
     only one class, so class rank is constant after filtering;
   - descending declared category level, with `None` ranked below category 1;
   - ascending `AlgorithmId` (lexicographic) as the final deterministic
     tie-break.
4. Return the first candidate as `Selection { algorithm, posture }`, or
   `EngineError::NoEligibleAlgorithm { family, posture }`.

Consequences:

- The result depends only on the catalog contents, request, context, policy
  result, and this documented ordering; catalog order does not matter.
- `Candidate` and `Deprecated` entries cannot be selected.
- A posture cannot fall back to a disallowed class inside this API.
- The engine has no default policy. If the caller supplies a weak policy (for
  example `ClassicalOnly` for long-lived data), the engine will follow it. The
  policy is the caller's responsibility.

### 5. Public facade (`ace-sdk`)

Re-exports the workspace surface and a `prelude` module. No additional behavior.
The API is pre-1.0 and unstable.

### 6. Simulation (`ace-sim`)

`Scenario` combines a name, `SecurityContext`, and `AlgorithmFamily`.
`run_scenarios` accepts custom evaluation logic; `run_with_engine` evaluates
scenarios through an engine and policy. Outcomes preserve input order and
record either a `Selection` or an `EngineError`.

The simulator uses no cryptography, network, I/O, timing, or randomness. It is
a policy-inspection and testing aid, not a security evaluation.

### 7. Test support (`ace-testkit`)

`TestProvider` and the `descriptor(...)` helper build deterministic fixtures
for tests and examples. This crate is not a cryptographic provider.

## Data flow: current selection path

```text
caller
  │  AlgorithmFamily + SecurityContext + &dyn Policy
  ▼
Engine::select_algorithm
  │
  ├─► Policy::posture(context, family) ──► PolicyPosture
  │
  ├─► Provider::descriptors() ──► filter Active + family + posture
  │
  ├─► deterministic rank (class, category, id)
  │
  └─► Selection { algorithm: AlgorithmDescriptor, posture }  OR  EngineError
```

No secret material, peer input, network response, clock, or randomness enters
this path.

## Target architecture (future, not implemented)

The following layers are anticipated but have no accepted design yet. They are
listed to show where future work is expected to fit, not to promise APIs.

| Layer | Intended role | Current status |
| --- | --- | --- |
| Richer policy inputs | Peer capabilities, deployment profile, regulatory constraints, explicit policy versioning | Not designed |
| Protocol design | Negotiation, binding, hybrid combination, failure semantics, versioning | Deferred; see [protocol-design.md](protocol-design.md) |
| Provider operation traits | KEM, signature, key agreement, AEAD, hash/KDF interfaces over vetted crates | Not defined |
| Provider adapters | Wrappers around evaluated libraries, with known-answer tests and error mapping | Not implemented |
| Key custody | Generation and storage of secret key material, ideally via OS keystore/HSM or caller-supplied callbacks | Not designed |
| Durable state | Transactional metadata persistence, concurrency, backup, audit | Not designed |
| Conformance harness | Standard test vectors, property tests, fuzzing, interoperability checks | Not implemented |
| External review | Independent design and implementation audit | Not started |

### Boundary expectations for future crypto code

Any future operation-level provider interface must at minimum address:

- **Secret handling:** ownership, zeroization, and non-cloneable types for
  secret material.
- **Error semantics:** explicit failure without leaking secret-dependent detail
  or silently falling back to another algorithm.
- **Policy enforcement:** operations bind to the selected descriptor and do not
  silently substitute algorithms.
- **Input validation:** ciphertext, public key, and signature lengths and
  encodings validated at the adapter boundary when required by the standard.
- **Randomness:** sourced only from an approved operating-system or library
  facility, never from ACE code.
- **Testing:** known-answer tests from the relevant standard, negative tests,
  and fuzzing of parsing surfaces.

These are requirements to design against, not claims about existing code.

## Determinism and purity

The current foundation is deterministic and side-effect free with respect to
external systems:

- No I/O, networking, threads, async runtime, system clock, or RNG is used in
  `ace-core`, `ace-pqc`, `ace-state`, `ace-engine`, `ace-sdk`, or `ace-sim`.
- The in-memory store mutates only caller-owned memory.
- Tests rely on fixed values and do not depend on timing.

Future adapters will inevitably need randomness for key generation and
encapsulation. Those operations must stay outside the pure policy/selection
path so that selection remains testable and reproducible.

## API and versioning posture

- Workspace version: `0.1.0`, `publish = false`.
- MSRV: Rust `1.85` (edition 2024). The MSRV may rise when vetted dependencies
  require it, with an ADR and changelog note.
- Pre-1.0: breaking changes are allowed in minor releases, but must be
  documented.
- `ace-core` is intended to be the most stable interface; `ace-sdk` is the
  recommended application entry point once stabilised.
- `#[non_exhaustive]` is used on public enums to allow additive evolution.

## Open architectural questions

1. What is the first concrete protocol scope: key establishment only, signature
   workflows, or an envelope format? Each has different review needs.
2. Should policy be pure Rust traits, a declarative data format, or both? If a
   data format is added, how is it versioned and validated without coupling to
   a network service?
3. How should peer capabilities be represented without making downgrade
   handling implicit?
4. What is the boundary between `ace-state` metadata and future key custody?
5. Which provider ecosystem(s) meet the evaluation bar for the first adapter?
6. How will known-answer vectors and interoperability tests be sourced and
   versioned?

Answers require ADRs and review. Until then, the workspace stays at the
foundation layer.
