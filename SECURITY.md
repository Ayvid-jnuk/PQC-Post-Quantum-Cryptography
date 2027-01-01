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
a single-request orchestration pipeline with declared executable operations,
explicit-input temporal coordination (`pqc-time`), a metadata-only key state
model, test fixtures, deterministic static/temporal/orchestration simulation
with structured traces, a direct ML-KEM-768 provider adapter backed by pinned
`ml-kem = 0.3.3`, and a direct ML-DSA-65 signature provider adapter backed by
pinned `ml-dsa = 0.1.3`. PQC itself implements no cryptographic primitives,
orchestration execution, sessions, key custody, or encryption protocols, has
not been independently audited, and must **not** be used to protect real data.
Direct calls to the ML-KEM and ML-DSA adapters involve transient secret keys,
shared secrets, or signing keys and are pre-alpha only.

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
- **Supply chain:** malicious or compromised dependencies (including the pinned
  `ml-kem`, `ml-dsa`, `zeroize`, and transitive crates), CI workflow injection,
  credential exposure, or release integrity problems.
- **ML-KEM-768 provider adapter flaws:** accepting invalid encapsulation-key
  lengths or encodings, mishandling ciphertext lengths or FIPS 203 implicit
  rejection, returning the wrong validation error, failing to fail closed when
  a provider is unavailable or randomness fails, exposing or logging secret
  key/shared-secret material in `Debug`/errors, missing zeroization, or
  accidentally exposing secret-key serialization/import APIs.
- **ML-DSA-65 provider adapter flaws:** accepting invalid verifying-key,
  signature, or context lengths, accepting malformed FIPS 204 signature
  encodings, mishandling verification rejection, failing to fail closed when a
  provider is unavailable or randomness fails, exposing or logging signing-key
  or randomness material in `Debug`/errors, missing zeroization, accidentally
  exposing production secret-key serialization/import APIs, or exposing
  deterministic/off-conformance signature modes outside the non-default test
  feature.
- **Provider capability and availability flaws:** planning an unavailable
  provider, reporting executable operations not declared by the selected
  available provider, allowing metadata-only fixtures to claim operations, or
  presenting capability declarations as verified runtime guarantees.
- **Test-helper misuse:** enabling the non-default `test-vectors` feature in a
  production build, treating deterministic seed/fixed-randomness helpers as
  production entropy, or exposing vector secrets in logs or reports
  (including ML-DSA deterministic signing or fixed hedged-randomness helpers).
- **Misleading security documentation:** claims of audit, certification,
  quantum resistance, or security guarantees that the code or evidence does
  not support; presenting NIST ACVP vector conformance as an audit or
  production-readiness claim.
- **Cryptographic or protocol code:** implementation flaws, protocol downgrade,
  nonce misuse, key reuse, or side-channel issues in the current adapter or in
  future provider/protocol code.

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
- [ADR-0012: Vetted ML-KEM-768 provider integration](docs/adr/0012-ml-kem-provider-integration.md)
- [ADR-0013: Raise MSRV to Rust 1.87 for security-patched ML-KEM dependencies](docs/adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md)
- [ADR-0014: Vetted ML-DSA-65 provider integration](docs/adr/0014-ml-dsa-provider-integration.md)
