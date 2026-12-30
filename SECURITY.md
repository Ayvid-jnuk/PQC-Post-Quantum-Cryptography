# Security Policy

## Project status and guarantees

PQC — Post-Quantum Cryptography is a **pre-alpha engineering foundation**
for adaptive cryptographic orchestration across classical and post-quantum
cryptography. Its long-term scope also covers cryptographic state and key
evolution, temporal coordination, algorithm agility and security policy,
session lifecycle and compromise recovery, and simulation, benchmarking, and
adversarial evaluation. Post-quantum cryptography is a major capability within
that scope, not the whole project.

The current code contains metadata types, deterministic algorithm selection,
explicit-input temporal coordination (`pqc-time`), a metadata-only key state
model, test fixtures, and deterministic static/temporal simulation with
structured traces. It does **not** implement cryptographic primitives, key
operations, orchestration execution, sessions, or encryption protocols, has
not been independently audited, and must **not** be used to protect real data.

No security guarantee, quantum-resistance claim, certification, production
support, or response-time commitment is offered. See
[docs/threat-model.md](docs/threat-model.md) and
[docs/security-invariants.md](docs/security-invariants.md) for the current
scope and known gaps.

## Supported versions

| Version | Status | Security updates |
| --- | --- | --- |
| `0.1.x` (pre-alpha foundation) | Development baseline; not production-ready | Best effort only |
| Any other version | Not supported | None |

No release is currently published. Once releases exist, this table will be
updated to identify which versions receive fixes.

## Scope for security reports

We are interested in reports that affect this repository's actual or intended
security boundaries, including:

- **Policy and selection flaws:** selecting `Candidate` or `Deprecated`
  descriptors, allowing a class outside the policy posture, nondeterministic
  selection, or catalog-order dependence contrary to the documented contract.
- **State flaws:** bypassing key lifecycle transitions, mutating immutable
  record metadata, or any path that causes secret key material to enter
  `pqc-state` types, orchestration plans, session metadata, or evaluation
  reports.
- **Temporal rule flaws:** deriving keys, seeds, nonces, or other secrets from
  time; treating public time as entropy or freshness proof; hidden clock reads
  in pure layers; bypassing documented fail-closed missing-time, drift,
  rollback, or schedule checks; or state advancing after a rejected temporal
  observation.
- **Orchestration, session, and recovery flaws (once implemented):** plan
  tampering or substitution, skipped steps, stale or expired session
  acceptance, incomplete compromise propagation, premature recovery, or
  failure to fail closed on descriptor/key/status mismatch.
- **Evaluation flaws:** simulation, benchmark, or adversarial results presented
  as security proof; benchmarks or reports leaking secrets; or documented
  claims that exceed recorded evidence.
- **Memory safety or soundness:** any `unsafe` code in workspace crates
  (`unsafe` is forbidden), or dependencies with known soundness issues.
- **Supply chain:** malicious or compromised dependencies, CI workflow
  injection, credential exposure, or release integrity problems.
- **Misleading security documentation:** claims of audit, certification,
  quantum resistance, or security guarantees that the code or evidence does
  not support.
- **Future cryptographic or protocol code:** implementation flaws, protocol
  downgrade, nonce misuse, key reuse, or side-channel issues once such code
  exists.

Out of scope at this stage:

- Requests to attack or test systems you do not own or lack permission to test.
- Theoretical weaknesses in standardized algorithms (report those to the
  relevant standards body or implementation maintainers).
- Social engineering, spam, or physical attacks.
- Issues in third-party services, forks, or downstream applications that are
  not part of this repository.

## How to report

**Do not open a public issue, discussion, or pull request for a suspected
vulnerability.**

Preferred channel, once the repository is hosted publicly:

1. Use GitHub's private vulnerability reporting / Security Advisories feature
   for the canonical repository.

If private reporting is unavailable:

2. Contact the maintainers through a private channel listed on the repository
   profile or organization page. Do not send secrets or exploit details to a
   public channel.

Include, as far as you can:

- A concise description of the issue and affected component/commit.
- Steps to reproduce or a minimal proof of concept that does not harm third
  parties or expose real secrets.
- Potential impact and prerequisites.
- Any suggested fix or mitigation.
- Whether you plan to publish your research and any timing constraints.

Encrypt sensitive details if an appropriate key is published; otherwise share
only the minimum needed to establish the report.

## What to expect

- We aim to acknowledge reports on a best-effort basis, but response times are
  not guaranteed for this pre-alpha project.
- We will investigate, ask for clarification when needed, and coordinate a fix
  and disclosure timeline with the reporter where practical.
- We may credit reporters in advisories or release notes if desired.
- No bug bounty, payment, or legal representation is promised.
- Please give us a reasonable opportunity to address the issue before public
  disclosure. We will not ask for indefinite secrecy.

We welcome good-faith security research that avoids privacy violations, data
destruction, service disruption, and testing of systems without permission.

## Security model references

- [Threat model](docs/threat-model.md)
- [Security invariants](docs/security-invariants.md)
- [Architecture](docs/architecture.md)
- [ADR-0003: No custom cryptography](docs/adr/0003-no-custom-cryptography.md)
- [ADR-0004: Defer protocol implementation](docs/adr/0004-defer-protocol-implementation.md)
- [ADR-0007: Adaptive cryptographic orchestration scope](docs/adr/0007-adaptive-cryptographic-orchestration-scope.md)
- [ADR-0008: Temporal coordination as public input](docs/adr/0008-temporal-coordination-as-public-input.md)
