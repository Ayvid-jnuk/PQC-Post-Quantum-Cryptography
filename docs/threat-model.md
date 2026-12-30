# Threat Model

- **Status:** initial working threat model (pre-alpha), not independently reviewed
- **Last reviewed:** 2026-12-30
- **Scope:** the ACE workspace as it exists in the initial foundation

## Read this first

ACE currently implements **metadata selection and metadata state only**. It
does not encrypt, authenticate, sign, exchange keys, generate keys, or store
secret material. Therefore:

- There is **no runtime data-protection security claim** to evaluate yet.
- The threats below describe what a future ACE must address and what the
  foundation already does or does not do about each one.
- "Foundation posture" entries are engineering measures, not proofs of
  security. Nothing here has been validated by an independent reviewer.

This threat model must be revised before any cryptographic operation, protocol,
persistent backend, or key-custody feature is added.

## Assets

| ID | Asset | Notes |
| --- | --- | --- |
| A1 | Confidentiality and integrity of protected application data | Future; no data protection exists today |
| A2 | Authenticity of signatures and identities | Future; no signature operations exist today |
| A3 | Secret keys, seeds, and shared secrets | Not handled by the current workspace; future key-custody boundary |
| A4 | Key metadata and lifecycle state | Implemented as non-secret `KeyRecord` data |
| A5 | Policy configuration and caller context | Trusted input used by deterministic selection |
| A6 | Provider catalog integrity and claims | Provider adapters will declare algorithm metadata and operations |
| A7 | Source code, dependencies, and build artifacts | Supply-chain integrity |
| A8 | User trust and project reputation | Damaged by overstated security claims |

## Actors

- **Application developer / integrator:** chooses policies, contexts, and
  provider adapters; may misconfigure them.
- **Operator / deployer:** configures runtime environment, persistence, and key
  custody (all future work).
- **Remote attacker:** can observe or modify network traffic and may have
  quantum capabilities at some point in the future.
- **Local attacker:** can read or modify process memory, files, or metadata
  storage if host protections fail.
- **Compromised dependency or provider:** a malicious or flawed crate, build
  tool, or cryptographic library.
- **Well-meaning contributor:** introduces an insecure default, an unvetted
  dependency, or a misleading claim without malicious intent.

## Trust boundaries

```text
[Caller application] --trusts policy config / supplies context--> [ace-sdk / ace-engine]
                                                                         │
                                         ┌───────────────────────────────┼───────────────────────────────┐
                                         ▼                               ▼                               ▼
                                [Provider adapter]              [State backend]                 [Future custody]
                                (metadata unverified;           (MemoryStateStore today;        (not designed)
                                 operations future)              future persistence)
                                         │
                                         ▼
                              [Third-party crypto library]
                              (not yet selected or bundled)
```

1. **Caller ↔ SDK/engine:** The caller supplies `SecurityContext` and a
   `Policy`. The engine assumes the policy and context are chosen honestly and
   correctly; it does not validate their intent.
2. **Engine ↔ provider adapter:** Descriptor metadata is a declaration by the
   adapter. ACE does not inspect libraries, parameter sets, or implementations.
3. **Engine ↔ state backend:** Key records are non-secret metadata, but may
   still be sensitive operationally (identifiers, algorithms, lifecycle). The
   in-memory store provides no access control or integrity protection.
4. **Future cryptographic operation ↔ key custody:** Not designed. Secrets must
   never become part of `ace-state` metadata records.
5. **Source, dependencies, and CI:** The build pipeline and third-party supply
   chain are trusted to the extent that contributors and users trust this
   repository and GitHub Actions.

## Threats and current posture

Status labels:

- **Foundation measure:** something exists in this repository that limits or
  documents the threat.
- **Not addressed:** acknowledged, but no meaningful mitigation exists yet.
- **Out of scope for now:** outside the current foundation; requires separate
  design.

| ID | Threat | Impact | Foundation posture | Follow-up |
| --- | --- | --- | --- | --- |
| T-01 | **Harvest now, decrypt later.** An adversary records traffic today and decrypts it once quantum computing or a cryptanalytic advance breaks classical key establishment. | Loss of long-term confidentiality | **Not addressed for real data** (no data protection exists). Policy vocabulary includes `PostQuantumRequired` and `HybridRequired`, and selection tests cover posture filtering. | Protocol design must make PQC/hybrid policies meaningful and testable; no timeline claim is made here. |
| T-02 | **Algorithm downgrade or policy misconfiguration.** A peer, attacker, or buggy caller causes a weaker algorithm class to be used than intended. | Loss of confidentiality or authenticity | **Foundation measure (limited):** engine selects only `Active` entries allowed by the explicit posture, never falls back outside it, and is deterministic. No negotiation exists, and a caller can deliberately choose `ClassicalOnly`. | Peer negotiation and downgrade resistance are future protocol requirements; policy validation and defaults need review. |
| T-03 | **Custom or flawed cryptography.** Contributors implement their own primitive, combiner, or KDF, or misuse a library. | Catastrophic loss of security, side channels | **Foundation measure:** no primitives exist; policy/documentation forbid custom cryptography ([ADR-0003](adr/0003-no-custom-cryptography.md)); `unsafe` is forbidden. | Provider evaluation, adapter review, vectors, fuzzing, and external audit before any operation ships. |
| T-04 | **Supply-chain compromise.** A malicious or vulnerable dependency, GitHub Action, or tool tooling compromises code or artifacts. | Backdoored builds, leaked secrets, weakened crypto | **Foundation measure:** zero third-party crates, committed `Cargo.lock`, `cargo-deny` policy, weekly Dependabot, read-only workflow token. **Gap:** Actions are referenced by tags, not commit SHAs, and `cargo-deny` only covers Rust crates. | Pin Actions by SHA; review and lock dependencies; require ADR for any new dependency; evaluate release signing if releases are ever produced. |
| T-05 | **Memory-safety defects in unsafe code.** A buffer overflow or use-after-free leaks secrets or corrupts decisions. | Arbitrary compromise | **Foundation measure:** `unsafe_code = "forbid"` across the workspace; current code contains no `unsafe`. Future third-party crates may contain `unsafe` in their own crates. | Review dependencies for `unsafe` and soundness history; document exceptions. |
| T-06 | **Exposure of secret keys or key material.** Secrets are logged, stored in metadata, serialized in errors, or retained in memory. | Total compromise of affected keys | **Foundation measure (design boundary):** `ace-state` has no key-material fields; `KeyRecord` stores metadata only; no logging or serialization exists. | Key custody must be designed separately with zeroization, opaque handles, and explicit ownership rules before any secret is handled. |
| T-07 | **Metadata tampering, rollback, or loss.** An attacker or bug alters key records, status, or expiry; or data is lost. | Wrong lifecycle decisions, operational disruption | **Not addressed:** `MemoryStateStore` has no durability, authentication, access control, or concurrency control. Lifecycle transitions and immutable fields are validated in memory only. | Durable backend design with integrity, concurrency, backup, and authorization. |
| T-08 | **Side-channel leakage.** Timing, cache, power, or error behavior leaks secrets or key properties through future implementations or protocol logic. | Key recovery | **Not addressed:** no cryptographic operations or protocol timing paths exist yet. | Constant-time and side-channel requirements must be part of provider evaluation and protocol review; ACE must not invent constant-time code. |
| T-09 | **Policy mistakes.** An integrator selects an inappropriate posture, uses a context incorrectly, or assumes the engine enforces more than it does. | Weaker protection than expected | **Foundation measure (limited):** selection rules are deterministic and tested; no default policy is hidden; documentation states policy is the caller's responsibility. | Policy validation, linting, review guidance, and example deployment profiles require future work. |
| T-10 | **Commercial lock-in, telemetry, or remote control.** Core logic depends on a paid API, license check, remote policy fetch, or hosted service. | Loss of independence, privacy risk, availability coupling | **Foundation measure:** `ace-core` has zero dependencies and no I/O; no network or telemetry exists; [ADR-0002](adr/0002-core-independence-from-commercial-platform.md) records the rule; CI checks `ace-core` has no normal dependencies. | Any future optional integration must live in a separate opt-in crate or feature and must not be required by core. |
| T-11 | **Misleading security claims.** Documentation, names, or tests imply audit, approval, or production readiness that does not exist. | Users deploy unsafe software; reputational harm | **Foundation measure:** status warnings in README, crate docs, and ADRs; metadata is documented as unverified; tests assert behavior, not security. | Review all external-facing claims; do not add "secure", "audited", "production-ready", or certification language without evidence. |
| T-12 | **Denial of service or resource exhaustion.** Future parsers or protocol handlers process oversized or malicious inputs. | Availability loss | **Not addressed:** no protocol or untrusted input parser exists. Identifier constructors bound input length. | Fuzzing, size limits, and resource bounds as part of protocol design. |
| T-13 | **Randomness failure.** Future key generation or encapsulation uses weak, repeated, or predictable randomness. | Key compromise | **Not addressed:** current code uses no randomness. | Providers must source randomness from approved OS/library facilities; ACE must not implement an RNG. |
| T-14 | **Metadata confidentiality.** Key identifiers, algorithm choices, and lifecycle timestamps can reveal operational information even without secret key material. | Reconnaissance, privacy | **Not addressed:** the in-memory store is unencrypted and unprotected. | Treat production metadata as sensitive in future storage and logging design. |

## Assumptions

- No production data is protected by this repository in its current state.
- Callers choose policies and contexts honestly; ACE is not a policy oracle.
- Provider adapters will accurately declare algorithm metadata. ACE can test
  invariants over declarations but cannot verify external implementations.
- The operating system, Rust toolchain, and CI provider are not compromised.
- The in-memory store is used only in tests, examples, and ephemeral local
  prototypes.

## Out of scope for the initial foundation

- Network protocol attacks against a protocol that does not exist yet.
- Physical attacks, fault injection, and hardware side channels.
- HSM, TPM, and operating-system keystore integration.
- FIPS 140-3 validation, Common Criteria, or any formal certification.
- Quantum resource estimation and cryptographic parameter selection.
- Production incident response and key-compromise recovery procedures.

## Review and update triggers

Revise this threat model whenever any of the following changes:

- A cryptographic operation, provider adapter, or protocol design is proposed.
- A persistent state backend, serialization format, or key-custody interface is
  added.
- A new third-party dependency is introduced.
- The policy model or default policy changes.
- CI, release, or signing processes change.
- At each roadmap phase gate, even if no code changed.
