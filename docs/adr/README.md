# Architecture Decision Records

Architecture Decision Records (ADRs) capture decisions that shape the
codebase and are expensive to reverse. They record context and trade-offs, not
just outcomes.

## Index

| ADR | Title | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-workspace-and-crate-boundaries.md) | Workspace and crate boundaries | Accepted | 2026-12-30 |
| [0002](0002-core-independence-from-commercial-platform.md) | Core independence from commercial platform and paid APIs | Accepted | 2026-12-30 |
| [0003](0003-no-custom-cryptography.md) | No custom cryptography; vetted providers only | Accepted | 2026-12-30 |
| [0004](0004-defer-protocol-implementation.md) | Defer protocol implementation | Accepted | 2026-12-30 |
| [0005](0005-deterministic-posture-based-selection.md) | Deterministic posture-based selection | Accepted | 2026-12-30 |
| [0006](0006-state-crate-is-metadata-only.md) | State crate is metadata-only | Accepted | 2026-12-30 |
| [0007](0007-adaptive-cryptographic-orchestration-scope.md) | PQC scope is adaptive cryptographic orchestration | Accepted | 2026-12-30 |
| [0008](0008-temporal-coordination-as-public-input.md) | Temporal coordination is public scheduling input | Accepted | 2026-12-30 |
| [0009](0009-proposed-component-additions.md) | Proposed component additions for the broader PQC scope | Accepted | 2026-12-30 |
| [0010](0010-deterministic-temporal-coordination-crate.md) | Deterministic temporal coordination crate (`pqc-time`) | Accepted | 2026-12-30 |
| [0011](0011-deterministic-orchestration-pipeline.md) | Deterministic metadata-only orchestration pipeline | Accepted | 2026-12-30 |
| [0012](0012-ml-kem-provider-integration.md) | Vetted ML-KEM-768 provider integration and declared operation capabilities | Accepted (MSRV amended by ADR-0013) | 2026-12-31 |
| [0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md) | Raise MSRV to Rust 1.87 for security-patched ML-KEM dependencies | Accepted | 2026-12-31 |
| [0014](0014-ml-dsa-provider-integration.md) | Vetted ML-DSA-65 provider integration and signature operation capabilities | Accepted | 2027-01-01 |
| [0015](0015-classical-provider-integration.md) | Vetted classical provider integration for X25519 and Ed25519 | Accepted | 2027-01-01 |
| [0016](0016-x25519-ml-kem-hybrid-composition.md) | X25519 + ML-KEM hybrid composition research and design boundary | Accepted (research/design only; no implementation) | 2027-01-01 |

## Format

Each ADR uses:

- **Title and number** (`ADR-NNNN`)
- **Status:** Proposed, Accepted, Superseded, or Deprecated
- **Date** and **Deciders**
- **Context:** forces at play
- **Decision:** what was chosen
- **Consequences:** positive, negative, and follow-up effects
- **Alternatives considered:** options rejected and why

## Adding or changing an ADR

1. Copy the style of an existing record and use the next free number.
2. Open a change for review before relying on a Proposed ADR.
3. Once accepted, do not rewrite history: create a new ADR that supersedes the
   old one and update its status.
4. Update this index, and update linked docs such as the threat model,
   invariants, architecture, roadmap, and backlog.

ADRs are pre-alpha project records. They do not represent an audit or external
endorsement.
