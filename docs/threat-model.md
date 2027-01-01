# Threat Model

- **Status:** working threat model (pre-alpha), not independently reviewed
- **Last reviewed:** 2027-01-01
- **Scope:** the PQC workspace as it exists, including the vetted ML-KEM-768,
  ML-DSA-65, X25519, and Ed25519 provider adapters and the design-only
  X25519 + ML-KEM hybrid research, plus threats that the broader
  adaptive-orchestration scope must address in future design
- **Related:** [architecture.md](architecture.md),
  [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0011](adr/0011-deterministic-orchestration-pipeline.md),
  [ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
  [ADR-0015](adr/0015-classical-provider-integration.md),
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)

## Read this first

PQC currently implements **metadata selection, a deterministic single-request
orchestration pipeline producing metadata-only plans or explicit rejection
reasons, a minimal deterministic temporal coordination layer (`pqc-time`),
metadata-only key state, deterministic selection/temporal/orchestration
simulation with structured traces, a pinned RustCrypto ML-KEM-768 provider
adapter (`pqc-pqc::ml_kem`) exposing real key-generation, public-key
import/export, encapsulation, ciphertext validation, decapsulation, and
opaque shared-secret types, a pinned RustCrypto ML-DSA-65 provider adapter
(`pqc-pqc::ml_dsa`) exposing real signing-key generation, verifying-key
import/export, pure external signing, and verification, and pinned dalek
X25519 and Ed25519 provider adapters (`pqc-pqc::x25519`, `pqc-pqc::ed25519`)
exposing real key agreement and pure signature operations with opaque secret
types and RFC 7748/RFC 8032 conformance vectors**. The planning layers remain
metadata-only: they report declared operation capabilities and
executable-operation declarations from available selected providers but never
execute cryptographic operations. There is no multi-step orchestration
execution, session engine, wire protocol, peer authentication, trust/identity
binding, key custody boundary, durable secret store, hybrid combiner, or key
derivation; X25519 + ML-KEM hybrid composition is design-only research in
ADR-0016. Temporal evaluation covers explicit windows, epochs, schedules,
grace periods, and fail-closed missing time/rollback/drift/schedule checks,
not authenticated time or lifecycle/session deadlines. Provider availability
and operation capabilities are explicit declarations, not live checks or
independent verification. Therefore:

- There is **no runtime data-protection security claim** to evaluate yet.
- Direct calls to the ML-KEM, ML-DSA, X25519, and Ed25519 adapters handle
  secret keys, shared secrets, signing keys, or seeds transiently, but all
  adapters are pre-alpha and not independently audited. Callers must not use
  them to protect real data.
- The threats below describe what a future adaptive cryptographic
  orchestration system must address and what the current code does or does not
  do about each one.
- "Foundation posture" entries are engineering measures, not proofs of
  security. Nothing here has been validated by an independent reviewer.
- Threats marked future-facing cover the broader capability model from
  [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md):
  orchestration, key evolution, temporal coordination, classical/PQC
  integration, policy, session lifecycle, compromise recovery, and evaluation.

This threat model must be revised before any protocol, orchestration execution,
persistent backend, or key-custody feature is added.

## Assets

| ID | Asset | Notes |
| --- | --- | --- |
| A1 | Confidentiality and integrity of protected application data | Future; no data protection exists today |
| A2 | Authenticity of signatures and identities | Direct ML-DSA-65 and Ed25519 adapters can sign and verify messages (with an optional bounded context for ML-DSA-65); no trust/identity binding, key directory, pre-hash/context variants for Ed25519, or protocol exists |
| A3 | Secret keys, seeds, signing keys, and shared secrets | Transiently handled by the direct ML-KEM-768, ML-DSA-65, X25519, and Ed25519 adapters in opaque, redacted, non-`Clone`, zeroizing types; raw X25519 shared secrets require a reviewed KDF before use; no custody boundary, storage, or protocol use exists |
| A4 | Key metadata, lifecycle state, and future evolution records | Implemented as non-secret `KeyRecord` data; versions/lineage future |
| A5 | Policy configuration, security context, and orchestration plans | Trusted caller input today; plans are non-secret metadata with declared executable operations |
| A6 | Provider catalog integrity and claims | Provider adapters declare algorithm metadata, availability, and operation capabilities; unverified by PQC |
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
 metadata,      MemoryStateStore    opaque handles     caller/injected    non-secret
 availability,  today; future       only; not          time; public,      metadata;
 and declared   persistence         designed           not entropy        future
 operations     (metadata only)
 unverified;
 ML-KEM-768, ML-DSA-65,
 X25519, and Ed25519
 adapters direct
 calls only]
   │
   ▼
[Third-party crypto libraries: pinned RustCrypto ml-kem 0.3.3,
 ml-dsa 0.1.3; dalek x25519-dalek 3.0.0, ed25519-dalek 3.0.0;
 getrandom 0.4.4; and zeroize 1.9.2]
(used only through pqc-pqc adapters; not independently audited here)
```

1. **Caller ↔ SDK/engine:** The caller supplies `SecurityContext`,
   `CryptographicRequest` (including security requirements and supported
   capabilities), `Policy`, and in future explicit time, session intent, and
   compromise signals. The engine assumes these are chosen honestly and
   correctly; it does not validate their intent.
2. **Engine ↔ provider adapter:** Descriptor metadata, declared availability,
   and declared operation capabilities are declarations by the adapter. PQC
   does not inspect libraries, parameter sets, or implementations or verify
   that declared operations are present or correct.
3. **Caller ↔ provider adapters:** A caller that directly invokes
   `pqc-pqc::ml_kem` or `pqc-pqc::ml_dsa` passes public keys/ciphertexts or
   verifying keys/messages/contexts/signatures and receives opaque secret
   types and canonical public encodings. A caller that directly invokes
   `pqc-pqc::x25519` or `pqc-pqc::ed25519` passes public keys/messages/
   signatures and secret-key handles and receives opaque secret keys, raw
   shared secrets, signatures, or canonical public encodings. The caller owns
   those values and their lifetime; the adapters provide type-level redaction
   and zeroization, not key custody, access control, secure erasure guarantees,
   key derivation, or protocol/identity binding.
4. **Adapter ↔ provider libraries:** All ML-KEM, ML-DSA, X25519, and Ed25519
   primitive operations are delegated to pinned `ml-kem 0.3.3`,
   `ml-dsa 0.1.3`, `x25519-dalek 3.0.0`, and `ed25519-dalek 3.0.0`;
   randomness for key generation (and ML-KEM encapsulation / ML-DSA hedged
   signing) comes through their `getrandom`/OS paths and fallible APIs, with
   direct fallible `getrandom::fill` for X25519/Ed25519 key generation.
   Ed25519 pure signing is deterministic per RFC 8032. Adapter errors do not
   include secret values or caller data contents. X25519 + ML-KEM hybrid
   composition is not implemented; ADR-0016 records research and review gates
   only.
5. **Engine ↔ state backend:** Key records are non-secret metadata, but may
   still be sensitive operationally (identifiers, algorithms, lifecycle,
   lineage). The in-memory store provides no access control or integrity
   protection.
6. **Planning layers ↔ temporal inputs:** Time is public scheduling input
   supplied across a boundary. It may be skewed, rolled back, or manipulated,
   and must never be treated as entropy or as proof of freshness.
7. **Cryptographic operation ↔ key custody:** Not designed. Secrets must never
   become part of `pqc-state` metadata records, orchestration plans, simulator
   traces, or evaluation reports; other layers see opaque handles only.
8. **Source, dependencies, and evaluation tooling:** The build pipeline and
   third-party supply chain are trusted to the extent that contributors and
   users trust this repository, GitHub Actions, and the pinned crates. PQC has
   no so-called zero-dependency property for its provider adapter. Simulation,
   benchmark, and adversarial results cross into decisions and documentation
   and can be misread.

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
| T-03 | **Custom or flawed cryptography.** Contributors implement their own primitive, combiner, or KDF, or misuse a library. | Catastrophic loss of security, side channels | **Foundation measure:** no custom primitives exist; policy/documentation forbid custom cryptography ([ADR-0003](adr/0003-no-custom-cryptography.md)); `unsafe` is forbidden in workspace crates. ML-KEM-768 operations are delegated to pinned `ml-kem 0.3.3` through `pqc-pqc::ml_kem`; ML-DSA-65 pure external operations are delegated to pinned `ml-dsa 0.1.3` through `pqc-pqc::ml_dsa`; X25519 key agreement and pure Ed25519 signatures are delegated to pinned `x25519-dalek 3.0.0` and `ed25519-dalek 3.0.0` through `pqc-pqc::x25519` and `pqc-pqc::ed25519`, with official NIST ACVP and RFC 7748/RFC 8032 vectors, negative tests, and documented provenance ([ADR-0012](adr/0012-ml-kem-provider-integration.md), [ADR-0014](adr/0014-ml-dsa-provider-integration.md), [ADR-0015](adr/0015-classical-provider-integration.md)). X25519 low-order/non-contributory keys fail closed and Ed25519 uses strict verification. **Limit:** adapter misuse, API misuse, pre-hash/external-mu omission, raw shared-secret misuse, deterministic-signature fault sensitivity, unreviewed hybrid composition, and provider defects remain possible; tests are conformance evidence only. | Independent adapter/provider review, side-channel/fault review, fuzzing expansion, and external audit before any production/protocol claim; hybrid constructions only from published reviewed designs (ADR-0016). |
| T-04 | **Supply-chain compromise.** A malicious or vulnerable dependency, GitHub Action, or tool compromises code or artifacts. | Backdoored builds, leaked secrets, weakened crypto | **Foundation measure:** pinned `ml-kem = 0.3.3`, `ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`, `ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, and `zeroize = 1.9.2` confined to `pqc-pqc`, committed `Cargo.lock`, `cargo-deny` policy, weekly Dependabot, read-only workflow token, MSRV check (Rust 1.87 per [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md), unchanged by ADR-0014/ADR-0015). A local `cargo-deny` run found `RUSTSEC-2026-0385` in transitive `ctutils` 0.4.2 and the lockfile now pins fixed `ctutils` 0.4.9; ML-DSA selection reviewed known timing advisories (`RUSTSEC-2025-0144` / `CVE-2026-22705`) and pinned `ml-dsa 0.1.3` including the fixes; the classical graph pins `curve25519-dalek 5.1.1` (fix for `RUSTSEC-2026-0620`) and `ed25519-dalek 3.0.0` (fix for `RUSTSEC-2022-0093`), with no advisory ignore entries. **Gap:** Actions are referenced by tags, not commit SHAs; `cargo-deny` only covers Rust crates; transitive dependencies require ongoing advisory review; advisory checks are point-in-time; no independent audit exists. | Pin Actions by SHA; review and lock dependencies; require ADR for any new dependency; refresh advisory/license review; evaluate release signing if releases are produced. |
| T-05 | **Memory-safety defects in unsafe code.** A buffer overflow or use-after-free leaks secrets or corrupts decisions. | Arbitrary compromise | **Foundation measure:** `unsafe_code = "forbid"` across workspace crates; workspace code contains no `unsafe`. Third-party crates such as `getrandom`/OS bindings may contain platform code in their own crates; provider/adapter surfaces are not independently audited here. | Review dependencies for `unsafe` and soundness history; document exceptions. |
| T-06 | **Exposure of secret keys or key material.** Secrets are logged, stored in metadata, placed in orchestration plans, serialized in errors, or retained in memory. | Total compromise of affected keys | **Foundation measure (partial):** `pqc-state` has no key-material fields; `KeyRecord` stores metadata only. ML-KEM `MlKem768DecapsulationKey`/`MlKem768SharedSecret`, ML-DSA `MlDsa65SigningKey`/`MlDsa65KeyPair`, and X25519/Ed25519 `X25519SecretKey`/`X25519SharedSecret`/`X25519KeyPair` and `Ed25519SigningKey`/`Ed25519KeyPair` are opaque, non-`Clone` secret types with redacted `Debug` that expose no production secret-key serialization and zeroize on drop (the X25519 shared secret and secret key use explicit `expose_secret()`/destruction boundaries); ML-DSA stores only the expanded signing key, not the seed; temporary randomness/seed/secret buffers are zeroized; errors/plans/traces contain no secret material. **Limits:** `MlKem768SharedSecret::expose_secret()` and `X25519SharedSecret::expose_secret()` return raw shared-secret bytes to the caller; memory locking, swap/core-dump protection, allocator copies, and key custody are not provided; Ed25519 signing keys have no serialization/import API; no independent zeroization audit exists. | Key custody must be designed separately with explicit ownership, storage, and destruction rules before any secret-handling claim. Plans, sessions, logs, and benchmark reports must continue to exclude secrets. Raw shared secrets require a reviewed KDF or hybrid construction before use. |
| T-07 | **Metadata tampering, rollback, or loss.** An attacker or bug alters key records, status, lineage, session state, or expiry; or data is lost. | Wrong lifecycle/session decisions, operational disruption | **Not addressed:** `MemoryStateStore` has no durability, authentication, access control, or concurrency control. Lifecycle transitions and immutable fields are validated in memory only. Provider availability/capability metadata is also unverified and caller-supplied. | Durable backend design with integrity, concurrency, backup, and authorization; conformance tests across stores and for future session/evolution records; reviewed provider capability declarations. |
| T-08 | **Side-channel leakage.** Timing, cache, power, or error behavior leaks secrets or key properties through future implementations or protocol logic. | Key recovery | **Partially delegated, not reviewed:** ML-KEM, ML-DSA, X25519, and Ed25519 operations rely on the provider libraries' implementations; PQC adds no custom constant-time code. Provider releases reviewed for known timing advisories (including `ml-dsa 0.1.3` for `RUSTSEC-2025-0144` / `CVE-2026-22705` and `curve25519-dalek 5.1.1` for `RUSTSEC-2026-0620`) are pinned, but no timing/side-channel review, platform matrix, or fault analysis has been performed for the adapters or dependencies at the pinned versions. Typed errors avoid including secret values, but this is not a side-channel proof. | Constant-time and side-channel requirements must be part of provider evaluation and protocol review; commission timing/implementation review before any production/protocol claim; PQC must not invent constant-time code. |
| T-09 | **Policy mistakes.** An integrator selects an inappropriate posture, uses a context incorrectly, or assumes the engine enforces more than it does. | Weaker protection than expected | **Foundation measure (limited):** selection and orchestration rules are deterministic and tested; no default policy is hidden; explanations label plans as metadata-only; documentation states policy is the caller's responsibility. | Policy validation, authoring guidance, richer versioned contexts, and example deployment profiles require future work. |
| T-10 | **Commercial lock-in, telemetry, or remote control.** Core logic depends on a paid API, license check, remote policy fetch, or hosted service. | Loss of independence, privacy risk, availability coupling | **Foundation measure:** `pqc-core` has zero dependencies and no I/O; no network or telemetry exists; [ADR-0002](adr/0002-core-independence-from-commercial-platform.md) records the rule; CI checks `pqc-core` has no normal dependencies. Provider crates are public crates.io dependencies with permissive licenses; no paid API, telemetry, or hosted service is used. | Any future optional integration must live in a separate opt-in crate or feature and must not be required by core. |
| T-11 | **Misleading security claims.** Documentation, names, or tests imply audit, approval, quantum resistance, or production readiness that does not exist. | Users deploy unsafe software; reputational harm | **Foundation measure:** status warnings in README, crate docs, and ADRs; metadata is documented as unverified; passing NIST ACVP vectors and RFC 7748/RFC 8032 vectors are described as conformance tests only, not audit or production readiness; [ADR-0012](adr/0012-ml-kem-provider-integration.md), [ADR-0014](adr/0014-ml-dsa-provider-integration.md), [ADR-0015](adr/0015-classical-provider-integration.md), and [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md) record limitations and research-only boundaries. | Review all external-facing claims; do not add "secure", "quantum-resistant", "post-quantum secure", "audited", "production-ready", or certification language without evidence. |
| T-12 | **Denial of service or resource exhaustion.** Future parsers, planners, schedulers, or protocol handlers process oversized or malicious inputs. | Availability loss | **Partially addressed for the adapter surface:** key, ciphertext, and signature imports validate exact lengths and bounded sizes; ML-DSA contexts validate the 255-byte limit; malformed lengths/encodings return typed errors rather than allocating unbounded memory. No fuzzing campaign has run yet; no protocol or scheduler exists. | Fuzzing, size limits, bounded planning/scheduling, and resource limits as part of design. |
| T-13 | **Randomness failure.** Key generation, encapsulation, or randomized signing uses weak, repeated, or predictable randomness. | Key or signature compromise | **Foundation measure (delegated):** ML-KEM and ML-DSA key generation request randomness fallibly through the provider's `getrandom`/OS-backed path; ML-KEM encapsulation and ML-DSA hedged signing also use OS randomness; X25519 and Ed25519 key generation use fallible direct `getrandom::fill` and zeroize temporary seed/secret bytes. Failures map to typed `RandomnessUnavailable` errors, with ML-DSA signing RNG failures distinguished from provider rejection-sampling failures (`SigningFailed`). PQC implements no RNG and never derives secrets from time. Ed25519 pure signing is deterministic per RFC 8032 and uses no per-signature randomness. Deterministic seed/input helpers for all four adapters are non-default feature-gated test APIs. **Limit:** randomness quality depends on OS/provider implementation and has not been independently audited here; test helpers could be misused in a production build; Ed25519 deterministic signing has not been reviewed for fault-injection sensitivity. | Keep deterministic helpers out of production builds; review OS/provider randomness and failure behavior; provider evaluation and independent review before any production claim. |
| T-14 | **Metadata confidentiality.** Key identifiers, algorithm choices, lifecycle timestamps, session metadata, and plans can reveal operational information even without secret key material. | Reconnaissance, privacy | **Not addressed:** the in-memory store is unencrypted and unprotected. | Treat production metadata and plans as potentially sensitive in future storage and logging design. |
| T-15 | **Time manipulation, skew, or rollback.** An attacker, misconfigured host, or drifting clock causes expiry, rotation, rekey, validity, or recovery windows to be evaluated incorrectly. | Stale keys or sessions accepted; premature deletion; failed recovery; policy bypass | **Partial foundation measure:** `pqc-time` fails closed on missing time, rollback relative to last accepted time, drift beyond caller-configured tolerance against an optional expected time, and out-of-schedule timestamps; rejected observations do not advance state. Temporal policy evaluation and simulation traces use validated contexts ([ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md)). | Remaining: time is still public and unauthenticated; callers must supply accurate expected timestamps/tolerances; cross-node disagreement and lifecycle/session enforcement need design at their gates. Public time is not an authentication oracle. |
| T-16 | **Time used as secret entropy or freshness proof.** A timestamp, duration, or scheduling counter is used as a key, seed, nonce, IV, salt, or as unverified proof of freshness. | Predictable or reused secrets; replay | **Foundation measure:** provider adapters source key-generation randomness only from fallible OS `getrandom`/provider APIs, never from time; no key, seed, nonce, IV, or salt is derived from time; `pqc-time` performs no entropy derivation and ADR-0008/ADR-0010 and invariants forbid deriving secrets from time. | Provider randomness review (T-13); code review and tests must reject time-derived secret inputs as operations expand. Temporal context is not a freshness proof. |
| T-17 | **Orchestration composition error or plan tampering.** Steps are skipped, reordered, mismatched to keys/descriptors, or combined inconsistently (for example nonce reuse, missing domain separation, incompatible parameters). | Loss of confidentiality/integrity, insecure fallback | **Partial foundation measure:** single-request `ExecutionPlan`s bind a selected configuration descriptor, provider identifier, policy decision, and explanation deterministically, and reject unavailable/deprecated/incompatible configurations explicitly. Plans are not consumed by any operation, and there is no multi-step composition or tamper-evident plan binding yet. | Multi-step orchestration design (PB-207) and operation/plan binding (PB-309) must define deterministic step plans, binding to descriptors/keys, fail-closed validation, and tests for substitution and skipped steps. |
| T-18 | **Session lifecycle confusion and replay.** Expired, closed, failed, or stale sessions continue to be accepted; rekey or re-establishment is skipped; old messages are replayed. | Unauthorized access, data exposure, desynchronization | **Not addressed:** no session concept or protocol exists. | Session lifecycle design (PB-208) and adversarial tests (PB-601) must cover transitions, time boundaries, replay, and re-establishment semantics. |
| T-19 | **Compromise propagation and recovery failure.** Compromised keys or sessions remain usable; recovery is declared complete prematurely; partial recovery leaves split-brain or orphaned state. | Continued attacker access after response | **Not addressed:** lifecycle has a `Compromised` status for metadata, but no session concept, revocation propagation, or recovery workflow exists. | Key evolution (PB-210), recovery design (PB-208), workflows (PB-405, PB-407, PB-507) must define containment, propagation, successor activation, and explicit limits. PQC cannot detect compromise by itself. |
| T-20 | **Key evolution failure.** Wrong successor/version is used, lineage is lost, a key is retired before replacement data exists, or old data becomes unrecoverable. | Data loss, use of revoked keys, incorrect rotation | **Not addressed:** no versions, lineage, rotation automation, or re-protection planning exist. | Key evolution model (PB-210, PB-407) must validate version/lineage/purpose transitions and distinguish metadata retirement from cryptographic destruction. |
| T-21 | **Classical/post-quantum integration gap or misuse.** Classical-only fallback occurs despite policy; a PQC or hybrid provider is missing, mismatched, or misconfigured; a hybrid construction is assembled ad hoc; signature verification is mistaken for authentication; a raw X25519 shared secret is used directly as a key; or classical and PQC component secrets are combined without a reviewed construction. | Weaker protection than intended; interoperability failure | **Partial foundation measure:** catalog metadata distinguishes classes and selection postures; orchestration selects hybrid only when a provider explicitly declares hybrid metadata; unavailable providers are rejected by `Engine` and `Orchestrator`; plan/selection `executable_operations` derive only from the available selected provider's declaration, with metadata-only providers reporting none. Vetted ML-KEM-768, ML-DSA-65, X25519, and Ed25519 adapters exist for direct KEM, key-agreement, and signature operations, declaring only their own operation subsets; X25519 rejects non-contributory values and Ed25519 uses strict verification. **Limits:** no symmetric/KDF adapter, hybrid combiner, protocol, trust/identity binding, plan-to-operation binding, or peer negotiation exists; X-Wing is research/design only (ADR-0016); capability declarations remain unverified. | Provider evaluation and adapter/conformance work must cover classical and PQC classes equally; hybrid constructions only from published, reviewed designs after provider/review gates; plan binding (PB-309) and protocol design remain gated. |
| T-22 | **Quantum-resistance overclaim or capability misrepresentation.** Documentation or output implies that using PQC algorithms or hybrids guarantees quantum resistance or a security level, or declared operations imply runtime availability. | Unsafe deployment, misplaced trust | **Foundation measure (rule):** docs state that algorithm names, NIST categories, availability, and operation capabilities are unverified declarations and no quantum-resistance claim is made; ADR-0007, ADR-0012, ADR-0014, ADR-0015, and ADR-0016 reinforce this; plans distinguish declared capabilities, provider availability, and executable-operation declarations. | Review all claims; state provider assumptions and validation scope; distinguish algorithm support from security evidence; verify provider behavior and runtime state outside declared metadata before execution claims. |
| T-23 | **Evaluation evidence misread or misused.** Simulation, benchmark, or adversarial results are presented as security proof, measured on unrepresentative setups, or leak secrets/operational data in reports. | Bad decisions, overclaiming, information leakage | **Partial foundation measure:** selection/temporal/orchestration simulation remains metadata-only and is documented as non-security; NIST ACVP vector tests for ML-KEM and ML-DSA and RFC 7748/RFC 8032 vector tests for X25519 and Ed25519 are documented as conformance evidence only; no benchmark/adversarial program exists. | Evaluation design (PB-503, PB-607 to PB-609) must record scope, environment, limits, and separate functional, performance, and security evidence. |
| T-24 | **Misuse of test-only deterministic helpers or misrepresented provider capability declarations.** A downstream build enables `test-vectors` in production, uses fixed seeds/randomness/secret bytes as real entropy, or treats declared provider operations as verified runtime capabilities. | Key compromise from predictable randomness; planning or execution based on false capability/availability assumptions. | **Foundation measure:** deterministic ML-KEM, ML-DSA, X25519, and Ed25519 helpers are behind the non-default `test-vectors` feature, explicitly documented as non-production, and default builds/tests exercise the random APIs; ML-DSA's expanded-key decoder for ACVP vectors is private test support only; metadata-only providers declare no operations; each real provider declares only its implemented operation subset; unavailable providers are rejected before planning/selection; plan fields are explicitly declarations. **Limit:** Cargo features are additive and can be enabled downstream; capability declarations remain unverified and this is not runtime attestation. | Keep deterministic helpers out of production feature sets; document downstream feature guidance; review provider adapters and add runtime capability/operation binding before execution claims. |

## Assumptions

- No production data is protected by this repository in its current state.
- Callers choose policies and contexts honestly; PQC is not a policy oracle.
- Provider adapters will accurately declare algorithm metadata, availability,
  and operation capabilities. PQC can test invariants over declarations but
  cannot verify external implementations or runtime state.
- The pinned provider libraries (`ml-kem 0.3.3`, `ml-dsa 0.1.3`,
  `x25519-dalek 3.0.0`, `ed25519-dalek 3.0.0`, `getrandom 0.4.4`, and
  `zeroize 1.9.2`) and their transitive dependencies implement the declared
  FIPS 203/FIPS 204 and RFC 7748/RFC 8032 operations faithfully and handle
  randomness, encodings, zeroization, and side-channel behavior as assumed.
  PQC's adapters and ACVP/RFC vector tests do not independently prove this.
- Callers that directly use `pqc-pqc::ml_kem`, `pqc-pqc::ml_dsa`,
  `pqc-pqc::x25519`, or `pqc-pqc::ed25519` handle decapsulation keys,
  signing/secret keys, seeds, and shared secrets responsibly, do not log or
  persist secret bytes, do not enable `test-vectors` for production builds,
  pass raw X25519/Ml-KEM shared secrets only through an independently reviewed
  KDF or hybrid design, do not combine component secrets ad hoc, treat
  signature verification as only one component of any future identity or
  protocol design, provide their own context/domain separation, and do not
  treat KEM/key-agreement/signature output as a finished protocol key or
  authentication mechanism without an independently reviewed design.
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
- Memory remanence, swap/core-dump inspection, allocator copies, and formal
  zeroization guarantees beyond the provider/type-level measures described.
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
