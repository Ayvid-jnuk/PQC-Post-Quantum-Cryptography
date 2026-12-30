# Threat Model

- **Status:** initial working threat model (pre-alpha), not independently reviewed
- **Last reviewed:** 2026-12-30
- **Scope:** the PQC workspace as it exists in the foundation, plus threats that
  the broader adaptive-orchestration scope must address in future design
- **Related:** [architecture.md](architecture.md),
  [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)

## Read this first

PQC currently implements **metadata selection, a deterministic single-request
orchestration pipeline producing metadata-only plans or explicit rejection
reasons, a minimal deterministic temporal coordination layer (`pqc-time`),
metadata-only key state, and deterministic selection/temporal/orchestration
simulation with structured traces**. It does not orchestrate multi-step
operations, manage sessions, encrypt, authenticate, sign, exchange keys,
generate keys, or store secret material. Temporal evaluation covers explicit
windows, epochs, schedules, grace periods, and fail-closed missing
time/rollback/drift/schedule checks, not authenticated time or lifecycle/session
deadlines. Provider availability and capabilities are explicit declarations,
not live checks. Therefore:

- There is **no runtime data-protection security claim** to evaluate yet.
- The threats below describe what a future adaptive cryptographic
  orchestration system must address and what the foundation already does or
  does not do about each one.
- "Foundation posture" entries are engineering measures, not proofs of
  security. Nothing here has been validated by an independent reviewer.
- Threats marked future-facing cover the broader capability model from
  [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md):
  orchestration, key evolution, temporal coordination, classical/PQC
  integration, policy, session lifecycle, compromise recovery, and evaluation.

This threat model must be revised before any cryptographic operation, protocol,
orchestration execution, persistent backend, or key-custody feature is added.

## Assets

| ID | Asset | Notes |
| --- | --- | --- |
| A1 | Confidentiality and integrity of protected application data | Future; no data protection exists today |
| A2 | Authenticity of signatures and identities | Future; no signature operations exist today |
| A3 | Secret keys, seeds, and shared secrets | Not handled by the current workspace; future custody boundary |
| A4 | Key metadata, lifecycle state, and future evolution records | Implemented as non-secret `KeyRecord` data; versions/lineage future |
| A5 | Policy configuration, security context, and orchestration plans | Trusted caller input today; plans proposed as non-secret metadata |
| A6 | Provider catalog integrity and claims | Provider adapters will declare algorithm metadata and operations |
| A7 | Source code, dependencies, and build artifacts | Supply-chain integrity |
| A8 | User trust and project reputation | Damaged by overstated security or quantum-resistance claims |
| A9 | Temporal scheduling inputs and time-dependent decisions | Public, potentially inaccurate or attacker-influenced; never secret |
| A10 | Session metadata, lifecycle state, and recovery plans | Future; non-secret operational state |
| A11 | Simulation, benchmark, and adversarial evaluation results | Future; evidence whose scope and limits matter |

## Actors

- **Application developer / integrator:** chooses policies, contexts, and
  provider adapters; may misconfigure them.
- **Operator / deployer:** configures runtime environment, persistence, key
  custody, clocks, and recovery actions (mostly future work).
- **Remote attacker:** can observe or modify network traffic, influence public
  time observations, and may have quantum capabilities at some point in the
  future.
- **Local attacker:** can read or modify process memory, files, metadata
  storage, or local clocks if host protections fail.
- **Compromised dependency or provider:** a malicious or flawed crate, build
  tool, or cryptographic library.
- **Compromised key or session holder:** an attacker who obtains secret
  material or session state and may try to keep using it after rotation or
  recovery.
- **Well-meaning contributor or evaluator:** introduces an insecure default, an
  unvetted dependency, a misleading claim, or misreads simulation/benchmark
  results as security evidence.

## Trust boundaries

```text
[Caller application / operator]
   │  policy, context, explicit time, session/recovery intent
   ▼
[pqc-sdk / pqc-engine / proposed planning layers]
   │
   ├──────────────┬──────────────────┬──────────────────┬─────────────────┐
   ▼              ▼                  ▼                  ▼                 ▼
[Provider      [Metadata state     [Proposed custody  [Proposed temporal [Proposed session
 adapter]       backend]            boundary]          inputs]            state]
 metadata       MemoryStateStore    opaque handles     caller/injected    non-secret
 unverified;    today; future       only; not          time; public,      metadata;
 operations     persistence         designed           not entropy        future
 future]
   │
   ▼
[Third-party crypto library]
(not yet selected or bundled)
```

1. **Caller ↔ SDK/engine:** The caller supplies `SecurityContext`,
   `CryptographicRequest` (including security requirements and supported
   capabilities), `Policy`, and in future explicit time, session intent, and
   compromise signals. The engine assumes these are chosen honestly and
   correctly; it does not validate their intent.
2. **Engine ↔ provider adapter:** Descriptor metadata is a declaration by the
   adapter. PQC does not inspect libraries, parameter sets, or implementations.
3. **Engine ↔ state backend:** Key records are non-secret metadata, but may
   still be sensitive operationally (identifiers, algorithms, lifecycle,
   lineage). The in-memory store provides no access control or integrity
   protection.
4. **Planning layers ↔ temporal inputs:** Time is public scheduling input
   supplied across a boundary. It may be skewed, rolled back, or manipulated,
   and must never be treated as entropy or as proof of freshness.
5. **Future cryptographic operation ↔ key custody:** Not designed. Secrets must
   never become part of `pqc-state` metadata records or orchestration plans;
   other layers see opaque handles only.
6. **Source, dependencies, and evaluation tooling:** The build pipeline and
   third-party supply chain are trusted to the extent that contributors and
   users trust this repository and GitHub Actions. Simulation, benchmark, and
   adversarial results cross into decisions and documentation and can be
   misread.

## Threats and current posture

Status labels:

- **Foundation measure:** something exists in this repository that limits or
  documents the threat.
- **Not addressed:** acknowledged, but no meaningful mitigation exists yet.
- **Future design requirement:** a capability is planned; the threat must be
  designed for at its phase gate.

| ID | Threat | Impact | Foundation posture | Follow-up |
| --- | --- | --- | --- | --- |
| T-01 | **Harvest now, decrypt later.** An adversary records traffic today and decrypts it once quantum computing or a cryptanalytic advance breaks classical key establishment. | Loss of long-term confidentiality | **Not addressed for real data** (no data protection exists). Policy vocabulary includes `PostQuantumRequired` and `HybridRequired`, and selection tests cover posture filtering. | Protocol and migration design must make PQC/hybrid policies meaningful and testable; no timeline claim is made. |
| T-02 | **Algorithm downgrade or policy misconfiguration.** A peer, attacker, or buggy caller causes a weaker algorithm class to be used than intended. | Loss of confidentiality or authenticity | **Foundation measure (limited):** engine selects only `Active` entries allowed by the explicit posture, never falls back outside it, and is deterministic. The Sprint 1 orchestration pipeline additionally filters by caller-supported capabilities and minimum declared category, rejects unavailable providers and ineligible or deprecated configurations with explicit reasons, and ranks independently of catalog/provider order. No negotiation or orchestration execution exists, and a caller can deliberately choose `ClassicalOnly`. | Peer negotiation, multi-step plan binding, and downgrade resistance are future protocol/orchestration requirements; policy validation and defaults need review. |
| T-03 | **Custom or flawed cryptography.** Contributors implement their own primitive, combiner, or KDF, or misuse a library. | Catastrophic loss of security, side channels | **Foundation measure:** no primitives exist; policy/documentation forbid custom cryptography ([ADR-0003](adr/0003-no-custom-cryptography.md)); `unsafe` is forbidden. | Provider evaluation, adapter review, vectors, fuzzing, and external audit before any operation ships. |
| T-04 | **Supply-chain compromise.** A malicious or vulnerable dependency, GitHub Action, or tool compromises code or artifacts. | Backdoored builds, leaked secrets, weakened crypto | **Foundation measure:** zero third-party crates, committed `Cargo.lock`, `cargo-deny` policy, weekly Dependabot, read-only workflow token. **Gap:** Actions are referenced by tags, not commit SHAs, and `cargo-deny` only covers Rust crates. | Pin Actions by SHA; review and lock dependencies; require ADR for any new dependency; evaluate release signing if releases are ever produced. |
| T-05 | **Memory-safety defects in unsafe code.** A buffer overflow or use-after-free leaks secrets or corrupts decisions. | Arbitrary compromise | **Foundation measure:** `unsafe_code = "forbid"` across the workspace; current code contains no `unsafe`. Future third-party crates may contain `unsafe` in their own crates. | Review dependencies for `unsafe` and soundness history; document exceptions. |
| T-06 | **Exposure of secret keys or key material.** Secrets are logged, stored in metadata, placed in orchestration plans, serialized in errors, or retained in memory. | Total compromise of affected keys | **Foundation measure (design boundary):** `pqc-state` has no key-material fields; `KeyRecord` stores metadata only; no logging or serialization exists. | Key custody must be designed separately with zeroization, opaque handles, and explicit ownership rules before any secret is handled. Plans, sessions, and benchmark reports must also exclude secrets. |
| T-07 | **Metadata tampering, rollback, or loss.** An attacker or bug alters key records, status, lineage, session state, or expiry; or data is lost. | Wrong lifecycle/session decisions, operational disruption | **Not addressed:** `MemoryStateStore` has no durability, authentication, access control, or concurrency control. Lifecycle transitions and immutable fields are validated in memory only. | Durable backend design with integrity, concurrency, backup, and authorization; conformance tests across stores and for future session/evolution records. |
| T-08 | **Side-channel leakage.** Timing, cache, power, or error behavior leaks secrets or key properties through future implementations or protocol logic. | Key recovery | **Not addressed:** no cryptographic operations or protocol timing paths exist yet. | Constant-time and side-channel requirements must be part of provider evaluation and protocol review; PQC must not invent constant-time code. |
| T-09 | **Policy mistakes.** An integrator selects an inappropriate posture, uses a context incorrectly, or assumes the engine enforces more than it does. | Weaker protection than expected | **Foundation measure (limited):** selection and orchestration rules are deterministic and tested; no default policy is hidden; explanations label plans as metadata-only; documentation states policy is the caller's responsibility. | Policy validation, authoring guidance, richer versioned contexts, and example deployment profiles require future work. |
| T-10 | **Commercial lock-in, telemetry, or remote control.** Core logic depends on a paid API, license check, remote policy fetch, or hosted service. | Loss of independence, privacy risk, availability coupling | **Foundation measure:** `pqc-core` has zero dependencies and no I/O; no network or telemetry exists; [ADR-0002](adr/0002-core-independence-from-commercial-platform.md) records the rule; CI checks `pqc-core` has no normal dependencies. | Any future optional integration must live in a separate opt-in crate or feature and must not be required by core. |
| T-11 | **Misleading security claims.** Documentation, names, or tests imply audit, approval, quantum resistance, or production readiness that does not exist. | Users deploy unsafe software; reputational harm | **Foundation measure:** status warnings in README, crate docs, and ADRs; metadata is documented as unverified; tests assert behavior, not security. | Review all external-facing claims; do not add "secure", "quantum-resistant", "post-quantum secure", "audited", "production-ready", or certification language without evidence. |
| T-12 | **Denial of service or resource exhaustion.** Future parsers, planners, schedulers, or protocol handlers process oversized or malicious inputs. | Availability loss | **Not addressed:** no protocol, scheduler, or untrusted input parser exists. Identifier constructors bound input length. | Fuzzing, size limits, bounded planning/scheduling, and resource limits as part of design. |
| T-13 | **Randomness failure.** Future key generation or encapsulation uses weak, repeated, or predictable randomness. | Key compromise | **Not addressed:** current code uses no randomness. | Providers must source randomness from approved OS/library facilities through reviewed adapters; PQC must not implement an RNG or use time as an entropy source. |
| T-14 | **Metadata confidentiality.** Key identifiers, algorithm choices, lifecycle timestamps, session metadata, and plans can reveal operational information even without secret key material. | Reconnaissance, privacy | **Not addressed:** the in-memory store is unencrypted and unprotected. | Treat production metadata and plans as potentially sensitive in future storage and logging design. |
| T-15 | **Time manipulation, skew, or rollback.** An attacker, misconfigured host, or drifting clock causes expiry, rotation, rekey, validity, or recovery windows to be evaluated incorrectly. | Stale keys or sessions accepted; premature deletion; failed recovery; policy bypass | **Partial foundation measure:** `pqc-time` fails closed on missing time, rollback relative to last accepted time, drift beyond caller-configured tolerance against an optional expected time, and out-of-schedule timestamps; rejected observations do not advance state. Temporal policy evaluation and simulation traces use validated contexts ([ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md)). | Remaining: time is still public and unauthenticated; callers must supply accurate expected timestamps/tolerances; cross-node disagreement and lifecycle/session enforcement need design at their gates. Public time is not an authentication oracle. |
| T-16 | **Time used as secret entropy or freshness proof.** A timestamp, duration, or scheduling counter is used as a key, seed, nonce, IV, salt, or as unverified proof of freshness. | Predictable or reused secrets; replay | **Foundation measure:** no randomness, nonce, or secret generation exists; `pqc-time` performs no entropy derivation and ADR-0008/ADR-0010 and invariants forbid deriving secrets from time. | Provider randomness review (T-13); code review and tests must reject time-derived secret inputs when operations exist. Temporal context is not a freshness proof. |
| T-17 | **Orchestration composition error or plan tampering.** Steps are skipped, reordered, mismatched to keys/descriptors, or combined inconsistently (for example nonce reuse, missing domain separation, incompatible parameters). | Loss of confidentiality/integrity, insecure fallback | **Partial foundation measure:** single-request `ExecutionPlan`s bind a selected configuration descriptor, provider identifier, policy decision, and explanation deterministically, and reject unavailable/deprecated/incompatible configurations explicitly. Plans are not consumed by any operation, and there is no multi-step composition or tamper-evident plan binding yet. | Multi-step orchestration design (PB-207) and operation/plan binding (PB-309) must define deterministic step plans, binding to descriptors/keys, fail-closed validation, and tests for substitution and skipped steps. |
| T-18 | **Session lifecycle confusion and replay.** Expired, closed, failed, or stale sessions continue to be accepted; rekey or re-establishment is skipped; old messages are replayed. | Unauthorized access, data exposure, desynchronization | **Not addressed:** no session concept or protocol exists. | Session lifecycle design (PB-208) and adversarial tests (PB-601) must cover transitions, time boundaries, replay, and re-establishment semantics. |
| T-19 | **Compromise propagation and recovery failure.** Compromised keys or sessions remain usable; recovery is declared complete prematurely; partial recovery leaves split-brain or orphaned state. | Continued attacker access after response | **Not addressed:** lifecycle has a `Compromised` status for metadata, but no session concept, revocation propagation, or recovery workflow exists. | Key evolution (PB-210), recovery design (PB-208), workflows (PB-405, PB-407, PB-507) must define containment, propagation, successor activation, and explicit limits. PQC cannot detect compromise by itself. |
| T-20 | **Key evolution failure.** Wrong successor/version is used, lineage is lost, a key is retired before replacement data exists, or old data becomes unrecoverable. | Data loss, use of revoked keys, incorrect rotation | **Not addressed:** no versions, lineage, rotation automation, or re-protection planning exist. | Key evolution model (PB-210, PB-407) must validate version/lineage/purpose transitions and distinguish metadata retirement from cryptographic destruction. |
| T-21 | **Classical/post-quantum integration gap or misuse.** Classical-only fallback occurs despite policy; a PQC or hybrid provider is missing, mismatched, or misconfigured; a hybrid construction is assembled ad hoc. | Weaker protection than intended; interoperability failure | **Not addressed for operations:** catalog metadata distinguishes classes and selection postures, and the orchestration pipeline selects hybrid only when a provider explicitly declares hybrid metadata and otherwise rejects or ranks the next allowed class deterministically. No provider operations, adapters, or combiners exist. | Provider evaluation (Phase 1) and adapter/conformance work (Phase 3) must cover classical and PQC classes equally; hybrid constructions only from published, reviewed designs. |
| T-22 | **Quantum-resistance overclaim or capability misrepresentation.** Documentation or output implies that using PQC algorithms or hybrids guarantees quantum resistance or a security level. | Unsafe deployment, misplaced trust | **Foundation measure (rule):** docs state that algorithm names and NIST categories are unverified metadata and no quantum-resistance claim is made; ADR-0007 reinforces this. | Review all claims; state provider assumptions and validation scope; distinguish algorithm support from security evidence. |
| T-23 | **Evaluation evidence misread or misused.** Simulation, benchmark, or adversarial results are presented as security proof, measured on unrepresentative setups, or leak secrets/operational data in reports. | Bad decisions, overclaiming, information leakage | **Not addressed:** simulation exists only for selection and is documented as non-security; no benchmark/adversarial program exists. | Evaluation design (PB-503, PB-607 to PB-609) must record scope, environment, limits, and separate functional, performance, and security evidence. |

## Assumptions

- No production data is protected by this repository in its current state.
- Callers choose policies and contexts honestly; PQC is not a policy oracle.
- Provider adapters will accurately declare algorithm metadata. PQC can test
  invariants over declarations but cannot verify external implementations.
- The operating system, Rust toolchain, and CI provider are not compromised.
- The in-memory store is used only in tests, examples, and ephemeral local
  prototypes.
- Time supplied to PQC is public scheduling input. It may be wrong or
  manipulated; `pqc-time` validates explicit observations against the
  coordinator's last accepted time, schedule, and configured drift tolerance,
  but no decision may treat time as secret, as entropy, or as sufficient proof
  of freshness without a designed protocol mechanism.
- PQC does not detect provider compromise, key compromise, or session
  compromise on its own. Recovery depends on explicit caller/operator signals
  and reviewed procedures to be designed.

## Out of scope for the initial foundation

- Network protocol attacks against a protocol that does not exist yet.
- Physical attacks, fault injection, and hardware side channels.
- HSM, TPM, and operating-system keystore integration (future custody design).
- FIPS 140-3 validation, Common Criteria, or any formal certification.
- Quantum resource estimation and cryptographic parameter selection.
- Production incident response procedures, though compromise recovery
  *planning* is now in scope for the roadmap (Phase 2 design, Phase 5
  implementation).

## Review and update triggers

Revise this threat model whenever any of the following changes:

- A cryptographic operation, provider adapter, or protocol design is proposed.
- An orchestration plan, temporal rule, lifecycle/evolution rule, session state
  machine, or recovery workflow is designed or changed.
- A persistent state backend, serialization format, or key-custody interface is
  added.
- A new third-party dependency is introduced.
- The policy model or default policy changes.
- Evaluation, benchmark, or adversarial evidence is published as a claim.
- CI, release, or signing processes change.
- At each roadmap phase gate, even if no code changed.
