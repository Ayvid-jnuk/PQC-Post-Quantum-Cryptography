# PQC — Post-Quantum Cryptography

**An open-source Rust workspace for adaptive cryptographic orchestration across
classical and post-quantum cryptography.**

> **Project status: pre-alpha engineering foundation.**
> This repository establishes crate boundaries, domain types, deterministic
> algorithm selection, a deterministic single-request orchestration pipeline
> with explicit plans, declared executable operations, and rejection reasons,
> deterministic temporal coordination (`pqc-time`), a metadata-only key state
> model, temporal, orchestration, and static simulation traces, pinned
> RustCrypto ML-KEM-768 and ML-DSA-65 provider adapters and pinned dalek X25519
> and Ed25519 provider adapters with opaque secret types and NIST ACVP/RFC
> conformance tests, CI, and design documentation. It does **not** implement
> cryptographic primitives itself or any encryption, authentication, or
> communication protocol, has not been independently audited, and **must not be
> used to protect real data**. Nothing here is a claim of cryptographic
> security, quantum resistance, or production readiness.

## Overview

PQC is a long-term project for **adaptive cryptographic orchestration**: a
system that coordinates how applications use cryptography over time under
explicit policy and managed state. Post-quantum cryptography is a major
capability within the project — not the whole project and not its only
purpose.

The original vision covers seven capability areas:

| Capability | What PQC aims to provide |
| --- | --- |
| **Adaptive cryptographic orchestration** | Turn policy, security context, state, and scheduling inputs into explicit, explainable plans that coordinate provider-backed operations across keys, sessions, and time. |
| **Cryptographic state and key evolution** | Track key metadata, versions, lineage, rotation, retirement, revocation, and compromise history without storing secret material. |
| **Temporal coordination** | Use time as public scheduling input for effective dates, validity windows, cryptoperiods, rotation, rekey, and session deadlines — never as a source of secret entropy. |
| **Classical and post-quantum integration** | Integrate classical symmetric/asymmetric algorithms, post-quantum algorithms, and approved hybrid constructions through one provider boundary over vetted libraries. |
| **Algorithm agility and security policy** | Keep policy separate from implementations, select deterministically, reject deprecated options, and plan migrations and deprecations without silent fallback. |
| **Session lifecycle and compromise recovery** | Model session establishment, rekey, expiry, close, failure, compromise containment, recovery, and re-establishment as explicit, policy-driven processes. |
| **Simulation, benchmarking, and adversarial evaluation** | Inspect policy and lifecycle behavior deterministically, measure real implementations under controlled conditions, and evaluate misuse, downgrade, temporal, and recovery failures. |

PQC delegates every cryptographic primitive and operation to maintained,
established libraries behind reviewed adapters. It does not invent primitives,
combiners, random number generators, or security guarantees, and its core
remains independent of any paid API, commercial control plane, or hosted
platform.

Today, the engineering layer includes **metadata, policy evaluation,
deterministic selection, a deterministic orchestration pipeline over explicit
provider descriptors, deterministic temporal coordination and validation,
metadata-only key state, a deterministic scenario runner with structured
traces, a direct ML-KEM-768 key-encapsulation provider adapter**
([ADR-0012](docs/adr/0012-ml-kem-provider-integration.md)), **a direct ML-DSA-65
digital-signature provider adapter**
([ADR-0014](docs/adr/0014-ml-dsa-provider-integration.md)), **and direct X25519
key-agreement and Ed25519 signature provider adapters**
([ADR-0015](docs/adr/0015-classical-provider-integration.md)). The orchestration
pipeline distinguishes declared provider capabilities, declared availability,
and the executable operations reported for an available selected provider; it
still produces metadata-only plans and never executes cryptography. The
ML-KEM-768 adapter delegates FIPS 203 key generation, encapsulation, and
decapsulation to pinned `ml-kem = 0.3.3`; the ML-DSA-65 adapter delegates FIPS
204 pure external key generation, hedged signing, and verification to pinned
`ml-dsa = 0.1.3`; the X25519 and Ed25519 adapters delegate RFC 7748 and RFC
8032 operations to pinned `x25519-dalek = 3.0.0` and `ed25519-dalek = 3.0.0`.
They add no protocol, peer authentication, key custody, key storage, hybrid
combiner, or key derivation; X25519 shared secrets are raw Diffie-Hellman
outputs and require a reviewed KDF before use. Hybrid X25519 + ML-KEM design
research is recorded as design-only in ADR-0016. Other classical adapters,
sessions, and wire protocols are not implemented. The broader capabilities
are designed in the roadmap and backlog, not built.

## What exists today

| Available in this foundation | Not yet available |
| --- | --- |
| Validated algorithm identifiers and declared metadata types for classical, post-quantum, and hybrid classes | Custom cryptographic primitives or communication protocol implementations |
| Provider catalog boundary (`pqc-pqc`), generic operation-capability declarations, direct ML-KEM-768 and ML-DSA-65 adapters delegating FIPS 203/204 operations to pinned `ml-kem = 0.3.3` and `ml-dsa = 0.1.3`, and direct X25519 and Ed25519 adapters delegating RFC 7748/8032 operations to pinned `x25519-dalek = 3.0.0` and `ed25519-dalek = 3.0.0` | Other classical symmetric/KDF adapters, pre-hash/external-mu signatures, hybrid combiners, KEM/signature/key-agreement protocols, key derivation, peer identity, wire formats |
| `Policy` trait and deterministic posture-based selection; `Orchestrator` plans with explicit provider discovery, availability checks, declared executable operations, and rejection reasons | Multi-step orchestration planning, operation execution by the engine, peer negotiation |
| Opaque, non-`Clone`, redacted, zeroizing ML-KEM-768, ML-DSA-65, X25519, and Ed25519 key/shared-secret types; public-key/ciphertext/signature validation; NIST ACVP and RFC 7748/RFC 8032 conformance vectors | Key custody, key storage/serialization, production secret-key import/export, rotation automation, direct `pqc-core` cryptographic types |
| Metadata-only key records, lifecycle statuses, and an in-memory reference store | Key versions/lineage, durable storage, secret storage |
| Deterministic clock-free `pqc-time` windows, epochs, schedules, grace periods, and fail-closed missing-time/drift/rollback validation | Lifecycle cryptoperiods, session/key deadline consumers, authenticated time, cross-node time agreement |
| Deterministic simulation harness for static, temporal, and orchestration-pipeline scenarios with structured traces | Lifecycle, session, recovery, and expanded adversarial scenario suites |
| Test fixtures, formatting, linting, docs, CI, and supply-chain policy | Benchmarking harness, independent audit, certification, production readiness |

Algorithm names such as `aes-256-gcm` appear only as identifier examples in
tests, examples, and documentation unless an adapter exists. `ml-kem-768`,
`ml-dsa-65`, `x25519`, and `ed25519` have pinned provider adapters in
`pqc-pqc::ml_kem`, `pqc-pqc::ml_dsa`, `pqc-pqc::x25519`, and
`pqc-pqc::ed25519`, but passing vectors and tests are functional conformance
evidence only, not an audit or assurance claim. Supporting post-quantum
algorithms is **not** a claim of quantum resistance.

## Capability status

| Capability | Implemented today | Planned direction |
| --- | --- | --- |
| Adaptive orchestration | Single-family policy selection; deterministic single-request orchestration pipeline producing metadata-only `ExecutionPlan`s or explicit rejection reasons (`pqc-engine`), with declared executable operations derived only from the selected available provider | Multi-step orchestration plans spanning policy, context, time, state, lifecycle, and session intent; operation execution and plan binding; peer negotiation |
| State and key evolution | `KeyRecord`, `KeyStatus`, state machine, `StateStore`, in-memory reference store | Versions/lineage, rotation/retirement/revocation/compromise workflows, durable backends, separate custody boundary |
| Temporal coordination | `pqc-time` windows, epochs, schedules, grace periods, and fail-closed clock validation; `TemporalPolicy` / `select_algorithm_at` in `pqc-engine`; temporal simulation traces in `pqc-sim` (ADR-0008, ADR-0010) | Lifecycle cryptoperiods, session/key deadlines, authenticated time, cross-node assumptions |
| Classical and post-quantum integration | Catalog metadata accepts `Classical`, `PostQuantum`, and `Hybrid` classes; generic provider operation-capability declarations; pinned RustCrypto ML-KEM-768 adapter with key generation, encapsulation-key import/export, encapsulation, decapsulation, validation, and NIST ACVP conformance tests; pinned RustCrypto ML-DSA-65 adapter with signing-key generation, verifying-key import/export, pure external randomized signing, verification, validation, and NIST ACVP conformance tests; pinned X25519 key-agreement and Ed25519 pure-signature adapters with validation and RFC 7748/RFC 8032 conformance tests; design-only X25519 + ML-KEM hybrid research (ADR-0016) | Evaluated provider adapters for classical symmetric/KDF and other PQC operations; pre-hash/external-mu signature modes if designed; reviewed/approved hybrid constructions and key derivation; protocol integration |
| Algorithm agility and policy | Explicit postures (including `HybridPreferred` over declared metadata), deterministic ranking, `Active`-only selection, availability/capability/category checks, explicit rejection reasons, no silent fallback | Versioned policy inputs, validation, migration/deprecation planning, authoring guidance |
| Session lifecycle and recovery | None | Session state machine, recovery planning, operator/caller-supplied compromise signals, containment and re-establishment workflows |
| Simulation, benchmarking, adversarial evaluation | Deterministic, offline selection, temporal, and orchestration-pipeline simulator (`pqc-sim`) with structured traces and fixtures (`pqc-testkit`) | Lifecycle/session/recovery what-if simulation, reproducible benchmarking (`pqc-bench` candidate), adversarial evaluation corpus, independent review |

## Architecture at a glance

PQC separates domain vocabulary, policy and planning, temporal coordination,
cryptography providers, metadata state, secret custody, persistence, and
evaluation tooling. The eight crates below exist today:

```mermaid
flowchart TD
    SDK[pqc-sdk<br/>public facade] --> ENGINE[pqc-engine<br/>policy, orchestration pipeline, temporal selection]
    SDK --> PQC[pqc-pqc<br/>provider boundary]
    SDK --> STATE[pqc-state<br/>metadata state]
    SDK --> TIME[pqc-time<br/>temporal coordination]
    SDK --> CORE[pqc-core<br/>domain vocabulary]

    ENGINE --> PQC
    ENGINE --> STATE
    ENGINE --> TIME
    ENGINE --> CORE

    PQC --> CORE
    STATE --> CORE
    TIME --> CORE

    SIM[pqc-sim<br/>deterministic simulation] --> ENGINE
    SIM --> PQC
    SIM --> TIME
    SIM --> CORE

    TESTKIT[pqc-testkit<br/>test fixtures] -.-> PQC
    TESTKIT -.-> CORE
```

| Crate | Responsibility today | Dependencies |
| --- | --- | --- |
| [`pqc-core`](crates/pqc-core/README.md) | Dependency-free domain vocabulary: algorithm IDs/classes/families, metadata, security context, policy postures, cryptographic requests, errors; future home of additive session and evolution vocabulary | **none** |
| [`pqc-pqc`](crates/pqc-pqc/README.md) | Current provider boundary and catalog for all algorithm classes, with explicit availability, operation-capability declarations, and pinned ML-KEM-768 (`pqc-pqc::ml_kem`), ML-DSA-65 (`pqc-pqc::ml_dsa`), X25519 (`pqc-pqc::x25519`), and Ed25519 (`pqc-pqc::ed25519`) adapters; name is historical — a provider-neutral rename/split remains proposed | `pqc-core`, pinned `ml-kem = 0.3.3`, `ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`, `ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, `zeroize = 1.9.2` |
| [`pqc-state`](crates/pqc-state/README.md) | Metadata-only key records, lifecycle rules, state store contract, in-memory reference store; never secrets | `pqc-core` |
| [`pqc-time`](crates/pqc-time/README.md) | Deterministic, clock-free temporal coordination: explicit timestamps, windows, epochs, schedules, grace periods, fail-closed validation | `pqc-core` |
| [`pqc-engine`](crates/pqc-engine/README.md) | Policy evaluation, temporal policy evaluation, deterministic selection, and the deterministic single-request orchestration pipeline with plans, declared executable operations, availability rejection, and rejection reasons; contains no algorithm-specific code | `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-time` |
| [`pqc-sdk`](crates/pqc-sdk/README.md) | Public facade and common prelude for workspace types (including the ML-KEM-768, ML-DSA-65, X25519, and Ed25519 adapters and capability vocabulary); no added logic | core, pqc, state, time, engine |
| [`pqc-sim`](crates/pqc-sim/README.md) | Deterministic, offline static, temporal, and orchestration-pipeline scenario runner with structured traces; expands toward lifecycle, session, recovery, and adversarial what-if scenarios | `pqc-core`, `pqc-pqc`, `pqc-time`, `pqc-engine` |
| [`pqc-testkit`](crates/pqc-testkit/README.md) | Test provider and descriptor fixtures; test/example use only | `pqc-core`, `pqc-pqc` |

### Proposed components (not implemented)

The broader scope identifies missing architectural responsibilities recorded in
[ADR-0009](docs/adr/0009-proposed-component-additions.md). `pqc-time` was
accepted and implemented by
[ADR-0010](docs/adr/0010-deterministic-temporal-coordination-crate.md); the
remaining proposed components are **not** part of the workspace yet:

| Proposed component | Responsibility | Earliest phase |
| --- | --- | --- |
| `pqc-lifecycle` | Key evolution and compromise planning over metadata: versions, lineage, rotation, retirement, revocation, successors | Design Phase 2, implement Phase 4 |
| `pqc-session` | Session lifecycle and compromise-recovery state machine and planning | Design Phase 2, implement Phase 5 |
| `pqc-protocol` | Reviewed protocol message processing and state machines, only after the Phase 2 gate | Implement Phase 3 after review |
| `pqc-custody` | Secret-material boundary with opaque handles and OS keystore/HSM/caller integration | Design Phase 2/4, implement Phase 4 |
| `pqc-bench` | Non-production reproducible benchmarking of real adapters and orchestration/session paths | Phase 6 |
| Provider-neutral rename/split | Decide whether `pqc-pqc` becomes `pqc-provider` or splits into neutral contracts plus class-specific adapters | Phase 1 |
| Durable state backend crate(s) | Concrete persistence backend(s) implementing the `pqc-state` contract | Phase 4 |

None of these is implemented, and none may be added without an accepted design
ADR and its phase gate. [docs/architecture.md](docs/architecture.md) describes
the target architecture in detail.

### Selection in one paragraph

A `Policy` receives a caller-supplied `SecurityContext` and an `AlgorithmFamily`
and returns a `PolicyPosture`. The engine keeps only `Active` descriptors for
that family whose class is allowed by the posture, ranks them deterministically,
and returns the best match or `NoEligibleAlgorithm`; an unavailable provider is
rejected with `ProviderUnavailable` before selection. For
`PostQuantumPreferred` the order is `PostQuantum` > `Hybrid` > `Classical`; for
`HybridPreferred` it is `Hybrid` > `PostQuantum` > `Classical` over declared
metadata only. Both then rank by higher declared NIST category and ascending
algorithm identifier. A `TemporalPolicy` can make the posture depend on an
`pqc-time`-validated `TemporalContext` (timestamp and epoch); missing time,
rollback, excess drift, and out-of-schedule timestamps fail closed before policy
evaluation. Selections and orchestration plans also expose
`executable_operations`: the operation names declared by the selected available
provider for the selected algorithm, or none for metadata-only providers. This
is **metadata planning for one step**, not a protocol, an operation execution,
a security proof, or a negotiation strategy.

## Security principles

1. **No custom cryptography.** PQC will never implement its own primitives,
   hybrid combiners, KDFs, or random number generators. All cryptographic
   operations are delegated to maintained, established libraries behind
   reviewed adapters. The current ML-KEM-768 and ML-DSA-65 adapters delegate to
   pinned `ml-kem = 0.3.3` and `ml-dsa = 0.1.3`, and the X25519 and Ed25519
   adapters delegate to pinned `x25519-dalek = 3.0.0` and `ed25519-dalek =
   3.0.0` ([ADR-0003](docs/adr/0003-no-custom-cryptography.md),
   [ADR-0012](docs/adr/0012-ml-kem-provider-integration.md),
   [ADR-0014](docs/adr/0014-ml-dsa-provider-integration.md),
   [ADR-0015](docs/adr/0015-classical-provider-integration.md)).
2. **No invented guarantees, no quantum-resistance claims.** The project
   documents what is implemented and what is not. Metadata, tests, simulations,
   benchmarks, and policy decisions are not security assurances. Declared NIST
   categories are provider metadata, not a proof of strength.
3. **Time is public scheduling input, never secret entropy.** Temporal inputs
   may drive validity, rotation, and session decisions, but no key, nonce, seed,
   or secret may be derived from or mixed with time. Pure layers do not read
   clocks; `pqc-time` validates only explicitly supplied observations and fails
   closed on missing time, rollback, excess drift, and out-of-schedule times
   ([ADR-0008](docs/adr/0008-temporal-coordination-as-public-input.md),
   [ADR-0010](docs/adr/0010-deterministic-temporal-coordination-crate.md)).
4. **Core independence.** `pqc-core` has no third-party dependencies, no I/O,
   no networking, no clocks, and no paid or commercial platform coupling
   ([ADR-0002](docs/adr/0002-core-independence-from-commercial-platform.md)).
5. **Explicit policy, no silent downgrade.** Selection is deterministic and
   constrained by the posture. Deprecated and candidate algorithms are never
   selected, and there is no implicit fallback outside the requested posture.
6. **Secret material stays out of metadata state.** `pqc-state` stores key
   records, not keys. Secret custody is a separate boundary to be designed
   ([ADR-0006](docs/adr/0006-state-crate-is-metadata-only.md)).
7. **Memory safety by default.** `unsafe_code` is forbidden across the
   workspace.
8. **Review before protocol and broader execution.** The direct ML-KEM-768,
   ML-DSA-65, X25519, and Ed25519 adapters are implemented under
   [ADR-0012](docs/adr/0012-ml-kem-provider-integration.md),
   [ADR-0014](docs/adr/0014-ml-dsa-provider-integration.md), and
   [ADR-0015](docs/adr/0015-classical-provider-integration.md); hybrid
   X25519 + ML-KEM composition remains research/design only
   ([ADR-0016](docs/adr/0016-x25519-ml-kem-hybrid-composition.md)). No
   protocol, session engine, key custody, peer authentication, or orchestration
   execution path is implemented before design review, provider evaluation,
   test vectors, and accepted ADRs
   ([ADR-0004](docs/adr/0004-defer-protocol-implementation.md)). Planning
   layers still report declarations only and perform no cryptographic
   operation.
9. **Boring, visible supply chain.** Third-party dependencies are confined to
   `pqc-pqc` and pinned in `Cargo.lock` (`ml-kem = 0.3.3`, `ml-dsa = 0.1.3`,
   `x25519-dalek = 3.0.0`, `ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`,
   `zeroize = 1.9.2`, and their transitive crates). Dependencies must be
   justified by ADR, locked, and checked by the `cargo-deny` policy. A local
   supply-chain check found and resolved a transitive constant-time utility
   advisory (`ctutils`), which is why the workspace MSRV is Rust 1.87
   ([ADR-0013](docs/adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md)).
   The ML-DSA and classical provider integrations did not change the MSRV
   ([ADR-0014](docs/adr/0014-ml-dsa-provider-integration.md),
   [ADR-0015](docs/adr/0015-classical-provider-integration.md)).

The threat model and enforceable invariants are in
[docs/threat-model.md](docs/threat-model.md) and
[docs/security-invariants.md](docs/security-invariants.md).

## Getting started

Prerequisites: Rust **1.87 or newer** (edition 2024). The pinned provider
crates are ordinary crates.io dependencies locked in `Cargo.lock`; the first
build fetches them (use `--offline` after dependencies are cached). The
minimum Rust version was raised from 1.85 to 1.87 for a security-patched
transitive dependency in
[ADR-0013](docs/adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md).

```sh
# Build all crates
cargo build --workspace --all-targets

# Run unit, integration, and example tests
cargo test --workspace --all-targets --all-features --locked
cargo test --workspace --doc --all-features --locked

# Lint and format checks
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all -- --check

# Build API docs with warnings denied
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

# Run the metadata-selection example
cargo run -p pqc-sdk --example adaptive_selection --locked

# Run the temporal adaptive orchestration example (includes static baseline)
cargo run -p pqc-sdk --example temporal_orchestration --locked

# Run the cryptographic orchestration pipeline example
cargo run -p pqc-sdk --example orchestration_pipeline --locked

# Run the reproducible orchestration simulation trace example
cargo run -p pqc-sdk --example orchestration_simulation --locked

# Run the ML-KEM-768 provider adapter and capability-distinction example
cargo run -p pqc-sdk --example ml_kem_provider --locked

# Run the ML-DSA-65 signature provider adapter example
cargo run -p pqc-sdk --example ml_dsa_provider --locked

# Run the X25519/Ed25519 classical provider adapter example
cargo run -p pqc-sdk --example classical_providers --locked
```

The metadata-selection, temporal, and orchestration examples use `pqc-testkit`
fixtures and print metadata plans, explicit rejection reasons, and structured
traces only; they perform no cryptographic operations. The `ml_kem_provider`,
`ml_dsa_provider`, and `classical_providers` examples invoke the real adapters
directly to demonstrate round trips, typed rejection, and unavailable-provider
failures, but do not print secret keys or shared secrets and do not implement a
protocol, key derivation, peer authentication, or session handling.

## Repository layout

```text
.
├── Cargo.toml                  # Workspace, shared metadata, lints
├── Cargo.lock
├── LICENSE                     # MIT
├── README.md
├── CONTRIBUTING.md
├── SECURITY.md
├── deny.toml                   # Supply-chain and license policy
├── rust-toolchain.toml
├── rustfmt.toml
├── .github/workflows/ci.yml    # fmt, clippy, tests, MSRV, docs, cargo-deny
├── crates/
│   ├── pqc-core/
│   ├── pqc-pqc/
│   ├── pqc-state/
│   ├── pqc-time/
│   ├── pqc-engine/
│   ├── pqc-sdk/
│   ├── pqc-sim/
│   └── pqc-testkit/
└── docs/
    ├── architecture.md
    ├── threat-model.md
    ├── protocol-design.md
    ├── security-invariants.md
    ├── references.md
    ├── roadmap.md
    ├── product-backlog.md
    └── adr/
```

## Documentation

| Document | Purpose |
| --- | --- |
| [Architecture](docs/architecture.md) | Capability model, current and target components, dependency rules, temporal data flow, and proposed additions |
| [Threat model](docs/threat-model.md) | Assets, actors, trust boundaries, threats including temporal, lifecycle, session, and evaluation risks, and current gaps |
| [Protocol design](docs/protocol-design.md) | Pre-design constraints and open questions; no protocol is specified yet |
| [Security invariants](docs/security-invariants.md) | Rules the codebase must uphold, including time-as-input and secret-boundary rules |
| [References](docs/references.md) | Standards, research, and candidate implementation ecosystems across classical and post-quantum cryptography |
| [Roadmap](docs/roadmap.md) | Phase-level direction, capability coverage, and exit criteria |
| [Product backlog](docs/product-backlog.md) | Phased work items with explicit acceptance criteria, including proposed components |
| [Architecture decisions](docs/adr/README.md) | Accepted decisions, including the scope reassessment (ADR-0007 to ADR-0009), deterministic temporal coordination (ADR-0010), the deterministic orchestration pipeline (ADR-0011), the vetted ML-KEM-768 provider integration and operation-capability model (ADR-0012), the Rust 1.87 MSRV decision for security-patched dependencies (ADR-0013), the vetted ML-DSA-65 provider integration and signature operation vocabulary (ADR-0014), the vetted X25519/Ed25519 classical providers and key-agreement vocabulary (ADR-0015), and X25519 + ML-KEM hybrid composition research (ADR-0016) |

## Roadmap summary

- **Phase 0 — Engineering foundation and scope baseline (current):** workspace,
  docs, CI, domain model, deterministic selection, metadata state, simulation,
  tests, the broader scope reassessment, and the Sprint 1 temporal adaptive
  orchestration slice (`pqc-time`, temporal policy evaluation, temporal
  simulation traces, and example) plus the Sprint 1 cryptographic orchestration
  pipeline (request vocabulary, explicit provider descriptors/availability,
  deterministic plans/rejections, simulation traces, and examples), plus the
  Sprint 2 cross-phase ML-KEM-768 provider slice (pinned `ml-kem = 0.3.3`
  adapter, generic operation-capability declarations, declared executable
  operations in plans/selections, unavailable-provider rejection, NIST ACVP
  conformance vectors, opaque zeroizing secret types, and examples), plus the
  Sprint 3 cross-phase ML-DSA-65 signature slice (pinned `ml-dsa = 0.1.3`
  adapter, four added signature operations, pure external randomized
  signing/verification, NIST ACVP conformance vectors, opaque zeroizing signing
  keys, and example), plus the Sprint 4 cross-phase classical provider slice
  (pinned `x25519-dalek = 3.0.0` and `ed25519-dalek = 3.0.0` adapters, three
  added key-agreement operations, RFC 7748/RFC 8032 conformance vectors,
  opaque zeroizing secret/shared-secret types, typed fail-closed errors,
  classical provider example, and design-only X25519 + ML-KEM hybrid research
  in ADR-0016). Hosted CI run pending.
- **Phase 1 — Cryptographic substrate and provider-neutral integration:**
  evaluate classical and post-quantum libraries, decide the provider boundary and
  naming, define operation requirements and catalog metadata. The ML-KEM-768,
  ML-DSA-65, X25519, and Ed25519 evaluations and adapters are recorded in
  ADR-0012, ADR-0014, and ADR-0015; broad classical/PQC evaluation (symmetric,
  KDF, other parameter sets) and provider-boundary decisions remain planned.
- **Phase 2 — Adaptive orchestration, protocol, session, and temporal design:**
  independently reviewed designs for the first protocol, orchestration model,
  session lifecycle and recovery, temporal coordination, and key evolution; no
  protocol code.
- **Phase 3 — Vetted providers, approved protocol, and orchestration kernel:**
  reviewed classical/PQC adapters and approved hybrid constructions, protocol
  implementation, deterministic orchestration planning, and conformance tests.
- **Phase 4 — State, key evolution, temporal coordination, and custody:** durable
  metadata storage, separate key custody, key-evolution model, temporal engine
  (core implemented early in Sprint 1; lifecycle/session consumers remain), and
  metadata/custody coordination semantics.
- **Phase 5 — Adaptive policy, session lifecycle, recovery, SDK, and
  simulation:** richer versioned policy, migration/deprecation planning, session
  lifecycle and recovery workflows, SDK hardening, and expanded simulation.
- **Phase 6 — Benchmarking, adversarial evaluation, audit, and pilots:**
  reproducible benchmarks, adversarial evaluation corpus, side-channel review,
  independent audit, and constrained pilots with explicit risk acceptance.

See [docs/roadmap.md](docs/roadmap.md) and
[docs/product-backlog.md](docs/product-backlog.md) for exit criteria and
acceptance criteria. Phases are gates, not calendar promises.

## Contributing and security

Contributions are welcome under the [MIT License](LICENSE). Read
[CONTRIBUTING.md](CONTRIBUTING.md) before opening a change, especially if it
touches dependencies, cryptography, protocols, temporal logic, state handling,
or evaluation claims.

Do not open public issues for suspected vulnerabilities. Follow
[SECURITY.md](SECURITY.md).

PQC is independent of any commercial platform, paid API, or hosted service. No
telemetry, license checks, or network calls exist in the core.
