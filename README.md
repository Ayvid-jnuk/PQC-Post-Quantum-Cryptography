# ACE — Adaptive Cryptographic Engine

**An open-source Rust workspace for policy-driven cryptographic agility and post-quantum migration engineering.**

> **Project status: pre-alpha engineering foundation.**
> This repository establishes crate boundaries, domain types, deterministic
> algorithm-selection metadata, tests, CI, and design documentation. It does
> **not** implement cryptographic primitives or encryption protocols, has not
> been independently audited, and **must not be used to protect real data**.
> Nothing here is a claim of security or production readiness.

## Overview

Migrating to post-quantum cryptography is a multi-year engineering problem, not
a single algorithm swap. Applications need to choose algorithms according to
data sensitivity and retention, keep policy separate from implementations,
retire deprecated options deliberately, and evaluate heterogeneous providers
without locking the core to one vendor.

ACE is exploring that problem as a modular Rust workspace. The long-term goal is
an **adaptive cryptographic engine** that:

- selects algorithms from a catalog according to explicit, deterministic policy;
- delegates every cryptographic operation to vetted, maintained libraries;
- treats key lifecycle state as metadata that is separate from secret material;
- supports simulation and reproducible testing of policy decisions;
- remains independent of any paid API, commercial control plane, or hosted
  platform.

Today, only the first architectural layer exists: **metadata, policy
evaluation, and deterministic selection**. No encryption, decryption, key
generation, signing, key exchange, or wire protocol is implemented.

## What exists today

| Available in this foundation | Not yet available |
| --- | --- |
| Validated algorithm identifiers and declared metadata types | Cryptographic primitives or protocol implementations |
| `Provider` catalog boundary for future vetted adapters | Provider adapters or cryptographic dependencies |
| `Policy` trait and deterministic posture-based selection | Peer negotiation, hybrid combiners, wire format |
| Metadata-only key lifecycle state and in-memory reference store | Key generation, key custody, secret storage, durable database |
| Deterministic simulation harness for policy scenarios | Formal analysis, security evaluation, side-channel testing |
| Tests, formatting, linting, docs, CI, supply-chain policy | Independent audit, certification, production readiness |

Algorithm names such as `ml-kem-768` appear only as identifiers in tests,
examples, and documentation. Their presence is not an implementation,
endorsement, or assurance claim.

## Architecture at a glance

ACE separates stable policy and domain logic from cryptographic
implementations and persistence:

```mermaid
flowchart TD
    SDK[ace-sdk<br/>public facade] --> ENGINE[ace-engine<br/>policy selection]
    SDK --> PQC[ace-pqc<br/>provider boundary]
    SDK --> STATE[ace-state<br/>metadata state]
    SDK --> CORE[ace-core<br/>domain vocabulary]

    ENGINE --> PQC
    ENGINE --> STATE
    ENGINE --> CORE

    PQC --> CORE
    STATE --> CORE

    SIM[ace-sim<br/>scenario runner] --> ENGINE
    SIM --> PQC
    SIM --> CORE

    TESTKIT[ace-testkit<br/>test fixtures] -.-> PQC
    TESTKIT -.-> CORE
```

| Crate | Responsibility | Dependencies |
| --- | --- | --- |
| [`ace-core`](crates/ace-core/README.md) | IDs, descriptors, security context, policy postures, errors | **none** |
| [`ace-pqc`](crates/ace-pqc/README.md) | Provider boundary for future vetted cryptographic libraries | `ace-core` |
| [`ace-state`](crates/ace-state/README.md) | Metadata-only key records, lifecycle rules, state store contract | `ace-core` |
| [`ace-engine`](crates/ace-engine/README.md) | Policy evaluation, deterministic algorithm selection, orchestration | `ace-core`, `ace-pqc`, `ace-state` |
| [`ace-sdk`](crates/ace-sdk/README.md) | Public facade and common prelude; no added logic | core, pqc, state, engine |
| [`ace-sim`](crates/ace-sim/README.md) | Deterministic in-memory scenario runner for policy experiments | `ace-core`, `ace-pqc`, `ace-engine` |
| [`ace-testkit`](crates/ace-testkit/README.md) | Test provider and descriptor fixtures; test/example use only | `ace-core`, `ace-pqc` |

Dependency rules and rationale are recorded in
[ADR-0001](docs/adr/0001-workspace-and-crate-boundaries.md) and
[docs/architecture.md](docs/architecture.md).

### Selection in one paragraph

A `Policy` receives a caller-supplied `SecurityContext` and an `AlgorithmFamily`
and returns a `PolicyPosture`. The engine keeps only `Active` descriptors for
that family whose class is allowed by the posture, ranks them deterministically,
and returns the best match or `NoEligibleAlgorithm`. For `PostQuantumPreferred`
the order is `PostQuantum` > `Hybrid` > `Classical`, then higher declared NIST
category, then ascending algorithm identifier. This is **metadata planning**,
not a protocol and not a security proof.

## Security principles

1. **No custom cryptography.** ACE will never implement its own primitives.
   All future cryptographic operations must be delegated to maintained,
   established libraries behind reviewed adapters
   ([ADR-0003](docs/adr/0003-no-custom-cryptography.md)).
2. **No invented guarantees.** The project documents what is implemented and
   what is not. Metadata, tests, and policy decisions are not presented as
   security assurances.
3. **Core independence.** `ace-core` has no third-party dependencies, no I/O,
   no networking, and no paid or commercial platform coupling
   ([ADR-0002](docs/adr/0002-core-independence-from-commercial-platform.md)).
4. **Explicit policy, no silent downgrade.** Selection is deterministic and
   constrained by the posture. Deprecated and candidate algorithms are never
   selected. There is no implicit fallback outside the requested posture.
5. **Secret material stays out of metadata state.** `ace-state` stores key
   records, not keys. Key custody is a separate, future design problem
   ([ADR-0006](docs/adr/0006-state-crate-is-metadata-only.md)).
6. **Memory safety by default.** `unsafe_code` is forbidden across the
   workspace, and no `unsafe` is needed for the current foundation.
7. **Review before protocol.** No protocol or cryptographic operation is
   implemented before design review, provider evaluation, test vectors, and an
   accepted ADR ([ADR-0004](docs/adr/0004-defer-protocol-implementation.md)).
8. **Boring, visible supply chain.** The workspace currently has zero
   third-party dependencies. Future dependencies must be justified, locked, and
   checked by `cargo-deny` policy.

The initial threat model and enforceable invariants are in
[docs/threat-model.md](docs/threat-model.md) and
[docs/security-invariants.md](docs/security-invariants.md).

## Getting started

Prerequisites: Rust **1.85 or newer** (edition 2024). The workspace currently
uses no third-party crates, so builds do not require downloading dependencies.

```sh
# Build all crates
cargo build --workspace --all-targets

# Run unit, integration, and example tests
cargo test --workspace --all-targets --all-features
cargo test --workspace --doc --all-features

# Lint and format checks
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check

# Build API docs with warnings denied
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features

# Run the metadata-selection example
cargo run -p ace-sdk --example adaptive_selection
```

The example uses `ace-testkit` fixtures and prints metadata decisions only. It
performs no cryptographic operations.

## Repository layout

```text
.
├── Cargo.toml                  # Workspace, shared metadata, lints
├── LICENSE                     # MIT
├── README.md
├── CONTRIBUTING.md
├── SECURITY.md
├── deny.toml                   # Supply-chain and license policy
├── rust-toolchain.toml
├── rustfmt.toml
├── .github/workflows/ci.yml    # fmt, clippy, tests, MSRV, docs, cargo-deny
├── crates/
│   ├── ace-core/
│   ├── ace-pqc/
│   ├── ace-state/
│   ├── ace-engine/
│   ├── ace-sdk/
│   ├── ace-sim/
│   └── ace-testkit/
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
| [Architecture](docs/architecture.md) | Crate boundaries, dependency rules, data flow, and future components |
| [Threat model](docs/threat-model.md) | Initial assets, actors, trust boundaries, threats, and open gaps |
| [Protocol design](docs/protocol-design.md) | Pre-design constraints and open questions; no protocol is specified yet |
| [Security invariants](docs/security-invariants.md) | Rules the codebase must uphold and how each is enforced |
| [References](docs/references.md) | Standards, research, and candidate implementation ecosystems |
| [Roadmap](docs/roadmap.md) | Phase-level direction and exit criteria |
| [Product backlog](docs/product-backlog.md) | Phased work items with explicit acceptance criteria |
| [Architecture decisions](docs/adr/README.md) | Accepted design decisions and context |

## Roadmap summary

- **Phase 0 — Engineering foundation (current):** workspace, docs, CI, domain
  model, deterministic selection, metadata state, simulation, tests.
- **Phase 1 — Provider evaluation and adapter contract:** assess maintained
  libraries and define requirements without adding cryptographic operations.
- **Phase 2 — Protocol scope, design, and review:** choose a narrow scope and
  complete an independently reviewed design before any protocol code.
- **Phase 3 — Vetted provider adapters and conformance:** wrap evaluated
  libraries and implement the approved design with standard test vectors.
- **Phase 4 — Lifecycle, persistence, and key custody:** durable metadata
  storage and a separate custody boundary for secret material.
- **Phase 5 — Adaptive policy, SDK hardening, and simulation:** richer policy
  inputs, validation, API versioning, expanded deterministic scenarios.
- **Phase 6 — Adversarial testing, audit, and pilot evaluation:** fuzzing,
  side-channel review, independent audit, and constrained pilots.

See [docs/roadmap.md](docs/roadmap.md) and
[docs/product-backlog.md](docs/product-backlog.md) for exit criteria. Phases
are gates, not calendar promises.

## Contributing and security

Contributions are welcome under the [MIT License](LICENSE). Read
[CONTRIBUTING.md](CONTRIBUTING.md) before opening a change, especially if it
touches dependencies, cryptography, protocols, or state handling.

Do not open public issues for suspected vulnerabilities. Follow
[SECURITY.md](SECURITY.md).

ACE is independent of any commercial platform, paid API, or hosted service. No
telemetry, license checks, or network calls exist in the core.
