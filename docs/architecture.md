# Architecture

- **Status:** engineering foundation and target architecture (pre-alpha)
- **Last reviewed:** 2027-01-01
- **Related ADRs:** [0001](adr/0001-workspace-and-crate-boundaries.md),
  [0002](adr/0002-core-independence-from-commercial-platform.md),
  [0003](adr/0003-no-custom-cryptography.md),
  [0004](adr/0004-defer-protocol-implementation.md),
  [0005](adr/0005-deterministic-posture-based-selection.md),
  [0006](adr/0006-state-crate-is-metadata-only.md),
  [0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [0008](adr/0008-temporal-coordination-as-public-input.md),
  [0009](adr/0009-proposed-component-additions.md),
  [0010](adr/0010-deterministic-temporal-coordination-crate.md),
  [0011](adr/0011-deterministic-orchestration-pipeline.md),
  [0012](adr/0012-ml-kem-provider-integration.md),
  [0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [0014](adr/0014-ml-dsa-provider-integration.md),
  [0015](adr/0015-classical-provider-integration.md),
  [0016](adr/0016-x25519-ml-kem-hybrid-composition.md)

## Purpose of this document

This document describes PQC's capability model, what the current foundation
actually implements, and how the broader adaptive cryptographic orchestration
architecture is expected to fit together. It separates **implemented**
components from **proposed** components and design work. It is a design map,
not a security assurance document.

## Scope and capability model

PQC is a project for **adaptive cryptographic orchestration**: it coordinates
the use of classical and post-quantum cryptography under explicit security
policy, cryptographic state, and public scheduling inputs. It delegates every
cryptographic primitive and operation to vetted libraries behind reviewed
adapters ([ADR-0003](adr/0003-no-custom-cryptography.md)).

The scope was reassessed in
[ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md). Post-quantum
cryptography is a major capability within the project, not the whole purpose
and not the organizing principle for every layer.

| Capability | Architectural meaning | Current status | Planned home |
| --- | --- | --- | --- |
| **Adaptive cryptographic orchestration** | Compile policy, context, state, time, and intent into explicit, deterministic plans; coordinate approved operations, sessions, and recovery without executing primitives in planning code | One-step selection and deterministic single-request orchestration pipeline implemented in `pqc-engine`, including unavailable-provider rejection and declared executable operations; multi-step orchestration and plan binding proposed | `pqc-engine` (orchestration planning), proposed `pqc-session`, `pqc-protocol` |
| **Cryptographic state and key evolution** | Non-secret records and planning for key versions, lineage, purposes, rotation, retirement, revocation, compromise propagation, and re-protection | Minimal record + status machine implemented in `pqc-state`; evolution model proposed | `pqc-state` (records/storage contract), proposed `pqc-lifecycle` |
| **Temporal coordination** | Deterministic evaluation of effective dates, validity windows, cryptoperiods, rotation/rekey schedules, session lifetimes, deadlines, and grace periods using public time input | Deterministic `pqc-time` windows, epochs, schedules, grace periods, and fail-closed clock validation; temporal policy evaluation in `pqc-engine`; temporal simulation traces in `pqc-sim` | `pqc-time`; lifecycle/session consumers via `pqc-engine`, future `pqc-lifecycle`, `pqc-session` |
| **Classical and post-quantum integration** | One provider boundary for classical symmetric/asymmetric algorithms, KDFs, post-quantum algorithms, and approved hybrid constructions | Metadata catalog accepts `Classical`, `PostQuantum`, and `Hybrid` classes; generic operation-capability declarations; direct pinned RustCrypto ML-KEM-768 adapter in `pqc-pqc::ml_kem` (ADR-0012) and ML-DSA-65 signature adapter in `pqc-pqc::ml_dsa` (ADR-0014); direct pinned X25519 key-agreement and Ed25519 signature adapters in `pqc-pqc::x25519` and `pqc-pqc::ed25519` (ADR-0015); design-only X25519 + ML-KEM hybrid research (ADR-0016); no symmetric/KDF adapter, hybrid implementation, or protocol use | `pqc-pqc` today; provider-neutral rename/split to be decided in Phase 1 |
| **Algorithm agility and security policy** | Explicit postures, deterministic ordering, no hidden defaults or silent fallback, versioned policy inputs, deprecation and migration planning | `Policy` trait, five postures including `HybridPreferred`, deterministic selection and orchestration eligibility, active-only filtering, and explicit rejection reasons implemented | `pqc-core` (policy vocabulary), `pqc-engine` (evaluation), `pqc-sdk` facade |
| **Session lifecycle and compromise recovery** | State machine and plans for establishment, active use, rekey, expiry, close, failure, containment, recovery, and re-establishment | Not implemented; no session types exist | Proposed `pqc-session`, with `pqc-protocol`, `pqc-lifecycle`, `pqc-custody`, `pqc-time` |
| **Simulation, benchmarking, and adversarial evaluation** | Deterministic what-if simulation; reproducible measurement of real implementations; adversarial scenario corpus and review | Deterministic selection, temporal, and orchestration-pipeline simulation with structured traces, plus fixtures, implemented | `pqc-sim` and `pqc-testkit` expand; proposed `pqc-bench`; evaluation program spans all layers |

## Design principles

1. **Policy is separate from implementation.** Security policy, orchestration
   plans, and domain vocabulary must not depend on which library implements an
   algorithm.
2. **Planning is deterministic; execution touches the outside world.** Policy
   selection, orchestration planning, temporal evaluation, lifecycle planning,
   and simulation are pure functions of explicit inputs. Randomness, clocks,
   I/O, persistence, and provider calls live at edges.
3. **Time is public scheduling input, never entropy.** No key, seed, nonce,
   IV, salt, or secret is derived from time. Pure crates never read clocks.
   See [ADR-0008](adr/0008-temporal-coordination-as-public-input.md).
4. **Metadata and secrets are separate.** `pqc-state` and all planning layers
   handle non-secret metadata only. Secret material belongs behind a future
   custody boundary and is referenced by opaque handles.
5. **No custom cryptography.** PQC does not implement primitives, combiners,
   KDFs, constant-time helpers, or random number generators. It may implement
   reviewed orchestration and protocol logic that *uses* vetted provider
   operations.
6. **No invented guarantees.** Metadata, simulation, benchmarks, and
   adversarial tests describe what they observed; they do not prove security or
   quantum resistance.
7. **Provider neutrality across algorithm classes.** The provider boundary
   serves classical, post-quantum, hybrid, and symmetric algorithms equally.
   Post-quantum cryptography is a major capability, not a separate
   architecture.
8. **Review before execution.** Protocol, provider, custody, and orchestration
   execution code follow phase gates, ADRs, test vectors, and independent design
   review.

## Non-goals

- Implementing cryptographic primitives or inventing new constructions.
- Claiming that using post-quantum algorithms or hybrid constructions makes a
  system "quantum resistant" or secure.
- Shipping a wire protocol, key custody, session engine, hybrid combiner, or
  cryptographic implementation not delegated to a vetted provider.
- Becoming a certified cryptographic module or replacing existing standards
  such as TLS, IKEv2, or CMS.
- Providing a hosted control plane, paid API, telemetry, or proprietary feature
  gate in the core crates.
- Treating simulation, benchmarking, or adversarial testing as a substitute for
  independent security review.

## Current foundation (implemented)

The workspace currently has eight crates. The dependency rules and original
boundaries are recorded in
[ADR-0001](adr/0001-workspace-and-crate-boundaries.md); their roles are
broadened by
[ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md) without
changing current behavior.

| Crate | Layer | Allowed dependencies | Current responsibility |
| --- | --- | --- | --- |
| `pqc-core` | Domain | **none** | IDs, metadata, context, postures, cryptographic request vocabulary, validation errors |
| `pqc-pqc` | Provider boundary | `pqc-core`; pinned `ml-kem = 0.3.3`, `ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`, `ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, `zeroize = 1.9.2` | Provider catalog trait, explicit availability, operation-capability declarations, provider descriptors, and the direct ML-KEM-768, ML-DSA-65, X25519, and Ed25519 adapters |
| `pqc-state` | State | `pqc-core` | Metadata-only key records, lifecycle rules, store contract |
| `pqc-time` | Temporal | `pqc-core` | Deterministic clock-free timestamps, durations, windows, epochs, schedules, and fail-closed temporal validation |
| `pqc-engine` | Orchestration | `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-time` | Policy evaluation, temporal policy evaluation, deterministic selection, and single-request orchestration pipeline with plans, declared executable operations, availability rejection, and rejection reasons; no algorithm-specific code |
| `pqc-sdk` | Facade | `pqc-core`, `pqc-pqc`, `pqc-state`, `pqc-time`, `pqc-engine` | Re-exports (including ML-KEM, ML-DSA, X25519, and Ed25519 adapters and capability types) and common prelude; no added logic |
| `pqc-sim` | Simulation | `pqc-core`, `pqc-pqc`, `pqc-time`, `pqc-engine` | Deterministic static, temporal, and orchestration-pipeline scenario runner with structured traces, including declared operations |
| `pqc-testkit` | Test support | `pqc-core`, `pqc-pqc` | Metadata-only test provider and fixture helpers, including declared availability; declares no operations; not production code |

### Dependency rules

1. **`pqc-core` is the root and has no dependencies.** It does not depend on
   `std` I/O, networking, clocks, randomness, serialization, async runtimes, or
   any commercial SDK. It uses only `std` formatting and string types today.
2. **Dependencies point inward toward `pqc-core`.** No lower layer depends on
   `pqc-engine` or `pqc-sdk`; future crates must preserve an acyclic graph.
3. **The provider boundary owns all third-party cryptographic libraries.**
   `pqc-pqc` is the current boundary for classical, post-quantum, hybrid, and
   symmetric provider metadata and adapters. Third-party cryptography is
   currently confined there to pinned `ml-kem = 0.3.3`, `ml-dsa = 0.1.3`,
   `x25519-dalek = 3.0.0`, `ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, and
   `zeroize = 1.9.2` plus locked transitive crates
   ([ADR-0012](adr/0012-ml-kem-provider-integration.md),
   [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
   [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
   [ADR-0015](adr/0015-classical-provider-integration.md)).
   Despite the
   historical name, it is not PQC-only; a rename/split to a provider-neutral
   boundary is a Phase 1 decision
   ([ADR-0009](adr/0009-proposed-component-additions.md)).
4. **`pqc-state` owns metadata state only.** It must not become a secret store.
5. **`pqc-time` is pure public scheduling logic.** It depends only on
   `pqc-core`, never reads clocks, and never derives secret material.
6. **`pqc-engine` plans and orchestrates; it does not implement cryptography.**
   It evaluates policy, filters and ranks declared metadata, reports declared
   executable operations, and is the proposed home of deterministic
   orchestration planning. It contains no provider-specific types, imports, or
   algorithm logic.
7. **`pqc-sdk` adds no behavior.** It is a convenience and stability boundary.
8. **`pqc-sim`, `pqc-bench`, and `pqc-testkit` are non-production aids.** They
   must never be reachable from production cryptography paths.

Workspace lints enforce `unsafe_code = "forbid"`; CI verifies that `pqc-core`
has no normal dependencies. See
[security-invariants.md](security-invariants.md).

### 1. Domain vocabulary (`pqc-core`)

- `AlgorithmId`: lowercase ASCII slug (for example `ml-kem-768`), validated at
  construction. An identifier is only a label, never evidence of availability
  or assurance.
- `AlgorithmDescriptor`: declared metadata — identifier, `AlgorithmFamily`,
  `AlgorithmClass`, optional `SecurityCategory` (NIST category 1–5 as declared
  by a provider), and `AlgorithmStatus`.
- `AlgorithmClass`: `Classical`, `PostQuantum`, `Hybrid`.
- `AlgorithmStatus`: `Candidate` (not selectable), `Active` (selectable),
  `Deprecated` (never newly selected).
- `SecurityContext`: caller-supplied `DataClassification` and
  `RetentionHorizon`.
- `PolicyPosture`: `ClassicalOnly`, `HybridPreferred`,
  `PostQuantumPreferred`, `PostQuantumRequired`, `HybridRequired`.
- `SecurityRequirements`: requested posture and optional minimum declared NIST
  category.
- `SupportedCapabilities`: the algorithm classes the caller declares it
  supports.
- `CryptographicRequest`: caller-facing request combining family, security
  requirements, data sensitivity/retention context, and supported capabilities.

`pqc-core` does not verify that any descriptor is true. It defines vocabulary
and local validation only. Temporal vocabulary lives in the separate pure
`pqc-time` crate. Session and evolution vocabulary and multi-step plan types
remain future additive work under proposed designs.

### 2. Provider boundary (`pqc-pqc`)

`Provider` is a read-only catalog trait:

- `provider_id() -> &str`
- `descriptors() -> &[AlgorithmDescriptor]`
- `availability() -> ProviderAvailability` (defaults to `Available` for
  existing metadata-only fixtures)
- `provider_descriptor() -> ProviderDescriptor` (explicit non-secret snapshot
  of identifier, availability, declared algorithms, and non-empty declared
  operation capability entries)
- `operation_capabilities(&AlgorithmId) -> ProviderOperations` (defaults to
  [`ProviderOperations::NONE`] for metadata-only providers)
- default `descriptor(&AlgorithmId) -> Option<&AlgorithmDescriptor>`

`ProviderAvailability` is `Available` or `Unavailable`. `ProviderDescriptor`
can also be constructed directly by callers or the simulator for explicit
provider discovery. Neither declaration is a live health check or a security
claim.

The provider boundary has a generic operation-capability vocabulary:

- `ProviderOperation` names `KeyGeneration`, `EncapsulationKeyImport`,
  `EncapsulationKeyExport`, `Encapsulation`, and `Decapsulation`, followed by
  `VerifyingKeyImport`, `VerifyingKeyExport`, `Signing`, and `Verification`,
  followed by `KeyAgreementPublicKeyImport`, `KeyAgreementPublicKeyExport`,
  and `SharedSecretDerivation` (twelve operations total).
- `ProviderOperations` is a deterministic operation set with declaration-order
  iteration/display.
- `AlgorithmOperationCapabilities` associates an algorithm identifier with
  declared operations.
- `ProviderDescriptor` carries ordered per-algorithm capability entries;
  builders attach them and accessors expose them (`operation_capabilities`,
  `operations_for`).

These declarations distinguish **declared capabilities** (what an adapter says
an algorithm supports), **declared availability** (whether the provider says it
is available), and **executable-operation declarations** reported in plans and
selections. They are not runtime verification, attestation, or security
evidence. Metadata-only providers declare no operations; unavailable providers
may retain declarations in descriptors but are rejected before selection.

No generic operation-level trait exists yet: defining one before broader
provider evaluation and protocol design would freeze an API around an
unvalidated model. The ML-KEM-768, ML-DSA-65, X25519, and Ed25519 adapters
instead expose concrete, typed methods in `pqc-pqc::ml_kem`,
`pqc-pqc::ml_dsa`, `pqc-pqc::x25519`, and `pqc-pqc::ed25519`; `pqc-core` and
`pqc-engine` contain no algorithm-specific types or behavior. Each adapter
declares only its own operation subset: ML-KEM declares the five KEM
operations; ML-DSA declares `KeyGeneration`, `VerifyingKeyImport`,
`VerifyingKeyExport`, `Signing`, and `Verification`; X25519 declares
`KeyGeneration`, `KeyAgreementPublicKeyImport`, `KeyAgreementPublicKeyExport`,
and `SharedSecretDerivation`; and Ed25519 declares `KeyGeneration`,
`VerifyingKeyImport`, `VerifyingKeyExport`, `Signing`, and `Verification`.

#### ML-KEM-768 adapter (`pqc-pqc::ml_kem`)

`MlKem768Provider` declares algorithm `ml-kem-768`, provider identity
`rustcrypto-ml-kem-768`, family `KeyEncapsulation`, class `PostQuantum`, declared
category 3, status `Active`, and all five operations. It delegates every FIPS
203 primitive operation to pinned `ml-kem = 0.3.3`:

- `generate_keypair()` uses fallible provider/OS randomness; failures map to
  `MlKem768Error::RandomnessUnavailable`.
- `import_encapsulation_key(&[u8])` validates exact 1184-byte length and FIPS
  203 encoding; `export_encapsulation_key(...)` returns canonical bytes.
- `encapsulate(...)` obtains 32 random bytes fallibly and uses provider
  deterministic encapsulation; it returns `MlKem768Encapsulation` containing a
  ciphertext and opaque shared secret.
- `decapsulate(...)` takes a validated 1088-byte `MlKem768Ciphertext` and
  returns an opaque shared secret. Valid-length modified ciphertexts follow
  FIPS 203 implicit rejection rather than failing import.
- Every operation checks declared availability first and fails closed with
  `MlKem768Error::ProviderUnavailable`.

`MlKem768DecapsulationKey` and `MlKem768SharedSecret` are opaque, non-`Clone`,
redacted in `Debug`, expose no production secret-key serialization, and zeroize
on drop (shared secret via its own `Drop`; decapsulation key via the provider's
`zeroize` feature). `MlKem768SharedSecret` exposes raw bytes only through
`expose_secret()`. Temporary randomness/seed/shared-key buffers are zeroized.
Typed error variants contain no secret values or input contents.

A non-default `test-vectors` feature exposes deterministic seed/fixed-`m`
helpers for known-answer tests. Internal private test support decodes ACVP
expanded keys solely to test official vectors; it is not a public secret-key
import API. Compact NIST ACVP fixtures with provenance live under
`crates/pqc-pqc/tests/vectors/`. Passing them is conformance evidence for tested
cases, not an audit, side-channel assessment, or production-readiness claim.

The adapter provides KEM operations only. It does not provide key derivation,
hybrid combination, transcript binding, authentication, key storage/custody, or
a protocol. `MlKem768Provider::new()` is available by default;
`unavailable()`/`with_availability(...)` allow explicit unavailability in
tests and orchestration fixtures.

#### ML-DSA-65 adapter (`pqc-pqc::ml_dsa`)

`MlDsa65Provider` declares algorithm `ml-dsa-65`, provider identity
`rustcrypto-ml-dsa-65`, family `Signature`, class `PostQuantum`, declared
category 3, status `Active`, and the five signature operations listed above.
It delegates FIPS 204 pure external operations to pinned `ml-dsa = 0.1.3`:

- `generate_keypair()` uses fallible provider/OS randomness; failures map to
  `MlDsa65Error::RandomnessUnavailable`.
- `import_verifying_key(&[u8])` requires the exact 1952-byte FIPS 204 encoding
  and `export_verifying_key(...)` returns canonical bytes. Every byte string of
  the exact length decodes syntactically; a key that does not match the signer
  is rejected during verification rather than at import.
- `sign(...)` uses FIPS 204 pure external **hedged (randomized)** signing with
  fallible OS randomness and a caller-supplied context of up to 255 bytes.
  RNG failure maps to `RandomnessUnavailable`; rejection-sampling failure maps
  to `SigningFailed`.
- `import_signature(&[u8])` validates exact 3309-byte length and FIPS 204
  signature decoding; `verify(...)` returns `Ok(())` for an accepted signature
  and `InvalidSignature` otherwise.
- Invalid lengths/encodings/contexts return typed errors, and every operation
  checks declared availability first and fails closed with `ProviderUnavailable`.

`MlDsa65SigningKey` wraps only the provider's expanded signing key (not a
seed-retaining key), is opaque, non-`Clone`, redacted in `Debug`, exposes no
serialization, and zeroizes on drop. `MlDsa65KeyPair` is non-`Clone` and
redacts its signing-key field. Verifying keys and signatures are public byte
wrappers with length-only `Debug`. Typed errors contain no secret values or
input contents.

A non-default `test-vectors` feature exposes deterministic seed,
deterministic-signing, and fixed-hedged-randomness helpers for known-answer
tests only. Private test support decodes ACVP expanded keys solely to check
official vectors; it is not a public secret-key import API. Compact NIST ACVP
keygen/siggen/sigver fixtures with provenance live under
`crates/pqc-pqc/tests/vectors/`. Passing them is conformance evidence for
tested cases, not an audit, side-channel assessment, or production-readiness
claim.

The adapter supports only pure external ML-DSA-65. It does not expose pre-hash
ML-DSA, external-mu/internal interfaces, PKCS#8 or secret-key import/export,
trust/identity binding, key storage/custody, or a protocol.
`MlDsa65Provider::new()` is available by default;
`unavailable()`/`with_availability(...)` allow explicit unavailability in
tests and orchestration fixtures.

#### X25519 adapter (`pqc-pqc::x25519`)

`X25519Provider` declares algorithm `x25519`, provider identity
`dalek-x25519`, family `KeyAgreement`, class `Classical`, no declared category,
status `Active`, and the four key-agreement operations listed above. It
delegates RFC 7748 operations to pinned `x25519-dalek = 3.0.0` (with
`static_secrets`):

- `generate_keypair()` obtains 32 bytes of fallible OS randomness through
  direct `getrandom::fill`; failure maps to
  `X25519Error::RandomnessUnavailable`, and temporary secret bytes are
  zeroized.
- `import_public_key(&[u8])` validates exact 32-byte length; all 32-byte
  strings are accepted at import because X25519 public keys are encoded
  coordinates. `export_public_key(...)` returns canonical bytes.
- `derive_shared_secret(&X25519SecretKey, &X25519PublicKey)` delegates
  Diffie-Hellman to the provider and fails closed with
  `X25519Error::NonContributorySharedSecret` for low-order/non-contributory
  peer keys (including an all-zero result). The returned
  `X25519SharedSecret` is a raw shared secret, not a finished key.
- Every operation checks declared availability first and fails closed with
  `X25519Error::ProviderUnavailable`.

`X25519SecretKey` and `X25519SharedSecret` are opaque, non-`Clone`, redacted
in `Debug`, expose no production secret-key serialization, and zeroize on drop;
`X25519SharedSecret` exposes bytes only through `expose_secret()`.
`X25519KeyPair` is non-`Clone` and redacts its secret key; `X25519PublicKey` is
a cloneable public byte wrapper. Errors contain no secret values.

A non-default `test-vectors` feature exposes `keypair_from_secret_bytes` for
RFC 7748 known-answer tests only, with a non-production warning. The adapter
provides no key derivation, hybrid combiner, protocol, X448 support, or key
custody/storage.

#### Ed25519 adapter (`pqc-pqc::ed25519`)

`Ed25519Provider` declares algorithm `ed25519`, provider identity
`dalek-ed25519`, family `Signature`, class `Classical`, no declared category,
status `Active`, and the five signature operations. It delegates RFC 8032
pure Ed25519 operations to pinned `ed25519-dalek = 3.0.0`:

- `generate_keypair()` obtains a 32-byte seed with fallible OS randomness
  through direct `getrandom::fill`; failure maps to
  `Ed25519Error::RandomnessUnavailable`, and temporary seed bytes are zeroized.
- `import_verifying_key(&[u8])` validates exact 32-byte length and compressed
  Edwards point decoding (`InvalidVerifyingKeyLength` /
  `InvalidVerifyingKeyEncoding`); `export_verifying_key(...)` returns
  canonical bytes.
- `sign(...)` produces pure RFC 8032 Ed25519 signatures, which are
  deterministic by specification and consume no per-signature randomness;
  provider signing failure maps to `SigningFailed`.
- `import_signature(&[u8])` validates exact 64-byte length only; `verify(...)`
  uses strict verification, rejecting weak/small-order keys and `R` values,
  non-canonical `S`, and failed signature equations with `InvalidSignature`.
- Every operation checks declared availability first and fails closed with
  `Ed25519Error::ProviderUnavailable`.

`Ed25519SigningKey` and `Ed25519KeyPair` are non-`Clone`, redact secret
material in `Debug`, expose no signing-key/seed serialization, and zeroize on
drop. `Ed25519VerifyingKey` and `Ed25519Signature` are cloneable public byte
wrappers. A non-default `test-vectors` feature exposes
`generate_keypair_from_seed` for RFC 8032 known-answer tests only, with a
non-production warning. The adapter provides no pre-hash/context variants,
PKCS#8/key storage, trust/identity binding, or protocol.

X25519 + ML-KEM hybrid composition is documented as research/design only in
[ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md); no combiner, KDF, or
hybrid adapter is implemented.

Classical adapter conformance fixtures (RFC 7748 and RFC 8032) live under
`crates/pqc-pqc/tests/vectors/` with recorded provenance in `PROVENANCE.md`.
Passing them is conformance evidence for tested cases only, not an audit,
side-channel assessment, or production-readiness claim.

### 3. Metadata state (`pqc-state`)

- `KeyId`: validated opaque identifier.
- `KeyRecord`: identifier, algorithm identifier, `KeyStatus`, creation and
  optional expiry timestamps (Unix epoch seconds supplied by the caller).
- `KeyStatus`: `Pending`, `Active`, `Retired`, `Compromised`, `Destroyed`, with
  an explicit transition function.
- `StateStore`: persistence contract for records.
- `MemoryStateStore`: deterministic in-memory reference implementation.

The crate has no field for secret keys, seeds, or shared secrets. It never reads
a clock. Deleting a record removes metadata only and is not cryptographic
erasure. Key versions, lineage, rotation planning, and session records are not
implemented; see proposed `pqc-lifecycle` and `pqc-session`. See
[ADR-0006](adr/0006-state-crate-is-metadata-only.md).

### 4. Policy selection (`pqc-engine`)

`Policy` maps `(&SecurityContext, AlgorithmFamily)` to `PolicyPosture`.
`TemporalPolicy` maps `(&SecurityContext, AlgorithmFamily, &TemporalContext)`
to `PolicyPosture` for time-aware evaluation. `Engine<P, S>` owns a provider
and a metadata state store and exposes `select_algorithm` and
`select_algorithm_at` (the temporal counterpart).

Selection algorithm:

1. Evaluate `policy.posture(context, family)`.
2. If the provider declares `ProviderAvailability::Unavailable`, fail closed
   with `EngineError::ProviderUnavailable { provider_id }` before selection.
3. Filter the provider catalog to descriptors where:
   - `descriptor.family() == family`,
   - `descriptor.status().is_selectable()` (that is, `Active`), and
   - `posture.allows(descriptor.class())`.
4. Sort remaining candidates by:
   - descending class rank. For `PostQuantumPreferred` the rank is
     `PostQuantum` (3) > `Hybrid` (2) > `Classical` (1); for
     `HybridPreferred` it is `Hybrid` (3) > `PostQuantum` (2) > `Classical`
     (1). Other postures allow only one class, so class rank is constant after
     filtering;
   - descending declared category level, with `None` ranked below category 1;
   - ascending `AlgorithmId` (lexicographic) as the final deterministic
     tie-break.
5. Return the first candidate as `Selection { algorithm, posture,
   executable_operations }`, where `executable_operations` is the selected
   available provider's declared operations for that algorithm (empty for
   metadata-only providers), or `EngineError::NoEligibleAlgorithm { family,
   posture }`.

Consequences:

- The result depends only on the catalog contents, request, context, policy
  result, and this documented ordering; catalog order does not matter.
- `Candidate` and `Deprecated` entries cannot be selected.
- A posture cannot fall back to a disallowed class inside this API.
- The engine has no default policy. If the caller supplies a weak policy (for
  example `ClassicalOnly` for long-lived data), the engine will follow it. The
  policy is the caller's responsibility.
- `select_algorithm_at` applies the same filtering and ranking with the
  posture produced by a `TemporalPolicy` and a validated `TemporalContext`.
  Temporal failures occur in `pqc-time` before policy evaluation; the engine
  itself never reads clocks or evaluates schedules.
- This is **one selection step**. It does not plan multi-step orchestration,
  manage sessions, negotiate with peers, or execute operations.

### 4a. Orchestration pipeline (`pqc-engine`)

`Orchestrator` turns a caller-facing `CryptographicRequest` into a structured
`ExecutionPlan` or an `OrchestrationError::NoEligibleConfiguration` with
explicit `RejectionReason`s ([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)).

Pipeline stages:

1. **Request and policy decision.** The request supplies family, security
   requirements (posture plus optional minimum declared NIST category), data
   sensitivity and retention (`SecurityContext`), and caller-supported
   capabilities. `PolicyDecision` records the effective posture, minimum
   category, and supported classes.
2. **Capability discovery.** Providers are captured as explicit
   `ProviderDescriptor` values from adapters or supplied directly. Discovery
   sorts providers by identifier and each catalog by algorithm identifier;
   duplicate provider identifiers are rejected explicitly.
3. **Eligibility evaluation.** Unavailable providers are recorded as
   `ProviderUnavailable` and excluded from selection even if they declare
   operations. For available providers, only descriptors matching the requested
   family are considered. `Candidate`, `Deprecated`, or other non-selectable
   statuses are rejected explicitly. Remaining descriptors must satisfy the
   posture, caller-supported capabilities, and minimum declared category (an
   absent category does not satisfy a minimum). Canonical provider ordering
   preserves and sorts each provider's declared operation-capability entries.
4. **Deterministic selection.** Eligible configurations are ranked by posture
   class rank, descending declared category (absent below category 1),
   ascending algorithm identifier, then ascending provider identifier. Catalog
   and provider registration order do not affect the result.
5. **Plan production.** `ExecutionPlan` contains the original request, selected
   configuration descriptor, provider identifier, `PolicyDecision`,
   `executable_operations` declared by the selected available provider for the
   selected algorithm, and a deterministic explanation. Metadata-only providers
   yield no executable operations. The explanation lists declared executable
   operations or states that none are declared, and explicitly states that
   this is a metadata plan that does not establish cryptographic security or
   imply that an operation ran.
6. **Rejection production.** When no configuration is eligible, every
   unavailable provider and ineligible matching algorithm is recorded as a
   typed `RejectionReason`: no providers, duplicate provider, unavailable
   provider, unsupported family, deprecated/candidate/non-selectable status,
   posture-incompatible class, caller-unsupported class, or insufficient
   declared category.

`HybridPreferred` and `HybridRequired` act only on provider metadata declaring
`AlgorithmClass::Hybrid`; PQC does not synthesise hybrid constructions or
combiners. The pipeline is pure, provider-neutral, clock-free, I/O-free, and
never executes provider operations. It plans one configuration for one request
and does not bind multi-step operations, inspect key records, or execute
anything. Declared executable operations are adapter declarations, not runtime
verification that a provider can perform or correctly perform them; binding
plans to actual operations remains PB-309.

### 5. Public facade (`pqc-sdk`)

Re-exports the workspace surface, including the ML-KEM-768, ML-DSA-65,
X25519, and Ed25519 adapters, operation-capability vocabulary, and
plans/selections with `executable_operations`, plus a `prelude` module. No
additional behavior. The `ml_kem_provider`, `ml_dsa_provider`, and
`classical_providers` examples demonstrate the direct provider adapters and
the distinction between metadata-only providers, declared capability, declared
availability, and executable operations. The API is pre-1.0 and unstable.

### 6. Simulation (`pqc-sim`)

Static selection: `Scenario` combines a name, `SecurityContext`, and
`AlgorithmFamily`. `run_scenarios` accepts custom evaluation logic;
`run_with_engine` evaluates scenarios through an engine and policy. Outcomes
preserve input order and record either a `Selection` or an `EngineError`.

Temporal scenarios: `TemporalScenario` combines a name, an `pqc-time`
`EpochSchedule`, a `ClockPolicy`, and ordered `TemporalStep`s. Each step
supplies explicit scheduled/observed timestamps, a `SecurityContext`, family,
policy identifier, and algorithm catalog. `run_temporal_scenario` validates
time through `TemporalCoordinator`, resolves a `TemporalPolicy`, selects via
`Engine::select_algorithm_at`, and records a deterministic trace containing
the accepted epoch, epoch transition, policy identifier, canonical catalog,
and selection or typed `TemporalError`/`EngineError`. Temporal failures fail
closed with no policy evaluation or selection. Traces are reproducible and
renderable as text.

Orchestration scenarios: `OrchestrationScenario` combines a name and ordered
`OrchestrationStep`s. Each step carries a caller-facing `CryptographicRequest`
and explicit `ProviderDescriptor`s with declared availability, catalogs, and
per-algorithm operation-capability declarations. `run_orchestration_scenario`
evaluates each step through `Orchestrator`, records canonical discovered
providers and their declared operations, and stores either an `ExecutionPlan`
(whose executable operations derive only from the selected available provider)
or an `OrchestrationError` with rejection reasons. Traces are deterministic and
renderable as text, including `ops[...]` and planned
`executable-operations=[...]`.

The simulator uses no cryptography, network, I/O, wall-clock timing, clock
reads, or randomness; scenario timestamps are explicit inputs. It is a
policy-inspection and testing aid, not a security evaluation.

### 7. Test support (`pqc-testkit`)

`TestProvider` and the `descriptor(...)` helper build deterministic,
metadata-only fixtures for tests and examples, including declared provider
availability. `TestProvider` declares no operation capabilities, so it cannot
claim executable operations. This crate is not a cryptographic provider.

## Data flow: current selection path

```text
caller
  │  AlgorithmFamily + SecurityContext + &dyn Policy
  ▼
Engine::select_algorithm
  │
  ├─► Policy::posture(context, family) ──► PolicyPosture
  │
  ├─► Provider::availability() ──► if Unavailable: EngineError::ProviderUnavailable
  │
  ├─► Provider::descriptors() ──► filter Active + family + posture
  │
  ├─► deterministic rank (class, category, id)
  │
  ├─► Provider::operation_capabilities(algorithm) ──► declared operations
  │
  └─► Selection { algorithm, posture, executable_operations }  OR  EngineError
```

No secret material, peer input, network response, clock, or randomness enters
this path.

## Data flow: orchestration pipeline

```text
CryptographicRequest (family, SecurityRequirements, SecurityContext, SupportedCapabilities)
  │
  ▼
Orchestrator::plan(&request)
  │
  ├─► PolicyDecision::from_request ──► posture, minimum category, capabilities
  ├─► discover_capabilities ──► canonical ProviderDescriptor snapshots (with declared ops)
  ├─► evaluate availability, Active status, family, posture, capabilities, category
  │      └─► unavailable/ineligible entries ──► RejectionReason(s)
  ├─► deterministic rank (class, category, algorithm id, provider id)
  ├─► selected provider operations_for(selected algorithm) ──► executable_operations
  │
  ├─► Ok(ExecutionPlan { request, provider_id, configuration, policy_decision,
  │                     executable_operations, explanation })
  └─► Err(NoEligibleConfiguration { family, posture, reasons })
```

No secret material, peer input, network response, clock, randomness, or
cryptographic operation enters this path.

## Data flow: temporal selection path

```text
caller-supplied explicit time observation + expected time (optional)
  │
  ▼
TemporalCoordinator::evaluate(&TemporalRequest)      (pqc-time, no clock)
  │  checks missing time, drift, rollback, epoch membership
  ├─► Err(TemporalError)  ──► fail closed; state unchanged; no selection
  │
  └─► Ok(TemporalContext { timestamp, epoch })
        │
        ▼
  TemporalPolicy::posture(context, family, &temporal)  (pqc-engine)
        │  PolicyPosture
        ▼
  same deterministic availability/filter/rank/select contract
        │  (unavailable provider fails closed; executable operations come from
        │   the selected available provider's declaration)
        │
        └─► Selection { algorithm, posture, executable_operations } OR EngineError
```


## Target architecture (proposed components remain unimplemented)

The broader scope adds capabilities that do not exist yet. The component map
below is recorded as a target in
[ADR-0009](adr/0009-proposed-component-additions.md). `pqc-time` is now
implemented in the workspace ([ADR-0010](adr/0010-deterministic-temporal-coordination-crate.md)),
the single-request orchestration pipeline lives in `pqc-engine`
([ADR-0011](adr/0011-deterministic-orchestration-pipeline.md)), the direct
pinned ML-KEM-768 adapter lives in `pqc-pqc::ml_kem`
([ADR-0012](adr/0012-ml-kem-provider-integration.md)), the direct pinned
ML-DSA-65 adapter lives in `pqc-pqc::ml_dsa`
([ADR-0014](adr/0014-ml-dsa-provider-integration.md)), and the direct pinned
X25519 and Ed25519 adapters live in `pqc-pqc::x25519` and `pqc-pqc::ed25519`
([ADR-0015](adr/0015-classical-provider-integration.md)); hybrid X25519 +
ML-KEM composition remains design-only research
([ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)). The other proposed
crates are not and may only be added through their phase gates and design ADRs.

```mermaid
flowchart TD
    APP[Application / operator] --> SDK[pqc-sdk<br/>facade]

    SDK --> ENGINE[pqc-engine<br/>policy, selection & orchestration planning]
    SDK --> SESSION[pqc-session - proposed<br/>session lifecycle & recovery]
    SDK --> STATE[pqc-state<br/>metadata-only records]
    SDK --> TIME[pqc-time<br/>deterministic temporal coordination]
    SDK --> PROTOCOL[pqc-protocol - proposed<br/>reviewed protocols]
    SDK --> CUSTODY[pqc-custody - proposed<br/>opaque secret handles]

    ENGINE --> CORE[pqc-core<br/>domain vocabulary]
    ENGINE --> TIME
    ENGINE --> LIFECYCLE[pqc-lifecycle - proposed<br/>key evolution planning]
    ENGINE --> PROVIDER[pqc-pqc / proposed provider-neutral boundary<br/>catalog, capability declarations & adapters]
    ENGINE --> STATE
    ENGINE -. opaque handles .-> CUSTODY

    SESSION --> CORE
    SESSION --> TIME
    SESSION --> LIFECYCLE
    SESSION --> ENGINE
    SESSION --> STATE

    LIFECYCLE --> CORE
    LIFECYCLE --> TIME
    LIFECYCLE --> STATE

    PROTOCOL --> CORE
    PROTOCOL --> PROVIDER
    PROTOCOL --> TIME

    CUSTODY --> BACKEND[OS keystore / HSM / caller callback]

    PROVIDER --> LIBS[Vetted libraries<br/>pinned ml-kem 0.3.3, ml-dsa 0.1.3,<br/>x25519-dalek 3.0.0, ed25519-dalek 3.0.0 today;<br/>future symmetric, KDF, PQC, hybrid]

    SIM[pqc-sim<br/>deterministic simulation] -.-> ENGINE
    SIM -.-> TIME
    SIM -.-> LIFECYCLE
    SIM -.-> SESSION
    SIM -.-> STATE

    BENCH[pqc-bench - proposed<br/>real-implementation benchmarks] -.-> PROVIDER
    BENCH -.-> ENGINE
    BENCH -.-> SESSION

    TESTKIT[pqc-testkit<br/>fixtures] -.-> SIM
    TESTKIT -.-> PROTOCOL
```

### Proposed crate additions

| Component | Responsibility | Justification | Status |
| --- | --- | --- | --- |
| `pqc-lifecycle` | Key evolution and compromise planning: versions, lineage, purposes, rotation, retirement, revocation, successor selection, propagation plans | Keeps `pqc-state` a storage/record boundary and gives evolution policy a pure planning home | Proposed; design Phase 2 (PB-210), implementation Phase 4 (PB-407) |
| `pqc-session` | Session lifecycle and compromise-recovery state machine and planning over metadata | Sessions span keys, time, operations, and recovery; stateless selection cannot express them | Proposed; design Phase 2 (PB-208), implementation Phase 5 (PB-506, PB-507) |
| `pqc-protocol` | Reviewed protocol message encodings, state machines, and transcript handling using provider operations | Protocol code has the highest review bar and must be isolated from policy, adapters, and state | Proposed; implementation Phase 3 (PB-305) only after the Phase 2 gate |
| `pqc-custody` | Opaque secret handles; generation, use, and destruction interfaces; OS keystore/HSM/caller integration | Categorically different from metadata; required before any key operation | Proposed; design PB-403, implementation Phase 4 |
| `pqc-bench` | Reproducible benchmarking of planning and real adapter/session implementations | Real timing/cost measurement is not deterministic simulation and must not be presented as security evidence | Proposed; Phase 6 (PB-607) |
| Provider-neutral boundary | Rename `pqc-pqc` to `pqc-provider` or split neutral contracts from class-specific adapter crates | Historical name does not describe classical/symmetric/PQC scope; change deferred until provider evaluation | Decision Phase 1 (PB-102) |
| Durable state backend crate(s) | Concrete backend(s) implementing `pqc-state` | Keeps storage dependencies and backend choices out of `pqc-state`/`pqc-core` | Design/implementation Phase 4 (PB-409) |

Exact APIs and dependencies of the remaining proposed crates are subject to
their phase gates and design review. The implemented `pqc-time` crate is
documented above; lifecycle/session-specific deadline and cryptoperiod
consumers remain future work. If a proposed crate is not justified, the
capability stays in a smaller component. If `pqc-engine` becomes too broad, a
later ADR may split orchestration planning into `pqc-orchestrator`.

### Capability architecture

#### Adaptive cryptographic orchestration

Orchestration is PQC's organizing capability. The intended flow is:

```text
intent + security context + policy + metadata state + explicit time
        │
        ▼
policy evaluation (requirements and constraints)
        │
        ▼
candidate orchestration plan(s) over catalog capabilities
        │
        ▼
deterministic validation and selection of an explainable plan
        │
        ▼
execution coordination through approved protocol, provider, and custody boundaries
```

A plan describes *which* kinds of operations, keys, sessions, and lifecycle
actions are required and under which constraints; it contains no secret
material and performs no cryptography. Execution must bind to the selected plan
and descriptor, fail closed on mismatch, and never silently substitute an
algorithm. Planning is deterministic for the same explicit inputs. Whether
policy is expressed as Rust traits, a declarative format, or both is an open
design question (PB-501).

Orchestration does not imply automatic peer negotiation or autonomous trust.
Negotiation, if ever supported, requires reviewed protocol design. Compromise
signals come from callers or operators; PQC is not an intrusion-detection
system.

#### Classical and post-quantum cryptographic integration

The provider boundary treats classical symmetric/asymmetric algorithms, KDFs,
post-quantum algorithms, and hybrid constructions as first-class provider
capabilities. Provider descriptors declare class, family, optional category,
and status; these declarations are unverified metadata. All primitives and
constructions come from evaluated libraries or reviewed combinations built from
them. Hybrid designs require published analysis and independent review
([protocol-design.md](protocol-design.md)).

Post-quantum cryptography is a major capability: it drives provider
evaluation, postures, migration planning, and hybrid analysis. It does not
define the whole architecture or justify claims of quantum resistance.

#### Algorithm agility and security policy

The implemented postures and deterministic selection order are the first
policy primitive. Planned extensions include versioned policy inputs (deployment
profile, regulatory constraints, retention, explicit temporal windows,
lifecycle state), migration and deprecation planning, and policy authoring
guidance. Policy remains caller-owned and explicit. No hidden default, remote
policy fetch, telemetry, or automatic relaxation is planned. Policy validation
should report misconfiguration rather than silently changing a posture.

#### Cryptographic state and key evolution

`pqc-state` remains the metadata record and storage contract. Proposed
`pqc-lifecycle` would own pure planning over those records and explicit time,
covering key versions/generations, purposes, lineage, rotation, retirement,
revocation, compromise propagation, successor selection, and re-protection
planning. Secret material never enters either crate. Coordination between
metadata updates and custody actions needs defined ordering, idempotency, and
reconciliation semantics (PB-408) rather than an assumed atomic transaction.
No erasure guarantee follows from deleting metadata or marking a key
`Destroyed`.

#### Temporal coordination

Temporal coordination is shared infrastructure. `pqc-time` evaluates explicit,
caller-supplied time values against validity windows, epochs, schedules, and
explicit grace periods, with fail-closed checks for missing time, drift beyond
a caller-supplied tolerance, rollback, and out-of-schedule timestamps. It never
reads a system clock itself, never uses time as entropy, and produces
deterministic outcomes for the same inputs. `pqc-engine` evaluates
`TemporalPolicy` against a validated `TemporalContext`, and `pqc-sim` replays
temporal scenarios with structured traces. Skew, rollback, missing time, and
inconsistent time across nodes remain documented assumptions and policy inputs
(T-15, T-16), not hidden guarantees. Lifecycle cryptoperiods, session
lifetimes, and integration boundaries that read an operating-system clock
remain future work outside the pure crates.

#### Session lifecycle and compromise recovery

Sessions are stateful, time-aware coordination contexts. A future
`pqc-session` component is expected to model non-secret session metadata and a
state machine covering establishment, active use, rekey due, expiry, close,
failure, suspected or confirmed compromise, containment, recovery, and
re-establishment. The exact states and transitions are design work (PB-208),
not fixed here. Recovery uses caller/operator-supplied compromise signals,
metadata transitions, revocation, successor activation, and re-establishment
plans; partial failure and stale keys or sessions must be handled explicitly.
PQC cannot detect compromise by itself and does not promise recovery.

#### Simulation, benchmarking, and adversarial evaluation

These are three different activities with different evidence:

| Activity | Home | What it can show | What it cannot show |
| --- | --- | --- | --- |
| Deterministic simulation | `pqc-sim` (existing, expanded) | Policy, temporal, lifecycle, session, and recovery planning behavior on explicit scenarios; reproducibility and edge cases | Security of any provider, protocol, or real deployment |
| Benchmarking | `pqc-bench` (proposed) | Runtime, latency, memory, or cost of real implementations under recorded conditions | Side-channel resistance, security, or correctness by itself |
| Adversarial evaluation | `pqc-sim` scenarios, `pqc-testkit` fixtures, fuzz/property tests, independent review | Whether specified misuse, downgrade, replay, temporal, compromise, or recovery cases are handled as designed | A security proof or absence of unknown flaws |

Simulation stays deterministic, offline, clock-free, and crypto-free.
Benchmarking may use real providers and host timing but reports only measured
performance under stated conditions. Adversarial evaluation spans the
workspace and external review. None of these replaces the audit and review
gates.

### Boundary expectations for future crypto and orchestration code

Any future operation-level provider interface or execution path must at minimum
address:

- **Secret handling:** ownership, zeroization, and non-cloneable types for
  secret material; opaque handles at orchestration layers.
- **Error semantics:** explicit failure without leaking secret-dependent detail
  or silently falling back to another algorithm.
- **Policy and plan binding:** operations bind to the selected descriptor, key
  record, and orchestration plan; no silent substitution or downgrade.
- **Input validation:** ciphertext, public key, signature, identifier, and
  encoding lengths validated at the adapter or protocol boundary when required
  by the standard.
- **Randomness:** sourced only from an approved operating-system or provider
  facility through a reviewed adapter, never from PQC code and never from time.
- **Temporal handling:** explicit time inputs, documented skew/rollback
  assumptions, no time-derived secrets.
- **Testing:** standard known-answer tests, negative tests, property tests, and
  fuzzing of parsing surfaces.

The current ML-KEM-768, ML-DSA-65, X25519, and Ed25519 adapters implement
these expectations for four providers (validation, opaque redacted secret
types, zeroization, fail-closed errors, NIST ACVP or RFC conformance tests).
They remain requirements to design and review against for broader providers
and future execution paths, not blanket claims of security.

## Determinism and purity

Metadata and planning paths remain deterministic and side-effect free with
respect to external systems:

- `pqc-core`, `pqc-state`, `pqc-engine`, `pqc-sdk` metadata surface, and
  `pqc-sim` perform no I/O, networking, thread spawning, async runtime use,
  system clock reads, or randomness use.
- `pqc-pqc` metadata/capability declarations and provider descriptor snapshots
  are deterministic. Its direct ML-KEM-768, ML-DSA-65, X25519, and Ed25519
  operations are explicit edge calls that may read OS randomness for key
  generation (and ML-KEM encapsulation / ML-DSA hedged signing) through the
  providers or direct fallible `getrandom::fill`; Ed25519 pure signing is
  deterministic per RFC 8032. Failures are typed and fail-closed.
  Deterministic seed/fixed-randomness helpers for these adapters are
  non-default `test-vectors` APIs for tests only.
- The in-memory store mutates only caller-owned memory.
- Timing-independent planning tests rely on fixed inputs; randomness-dependent
  adapter tests assert relationships (round trips, implicit rejection) rather
  than specific random secret values.

`pqc-time` and the temporal simulation path preserve the pure planning
property. Future pure planning crates (`pqc-lifecycle`, `pqc-session`) and
expanded simulation must preserve it as well. Provider operations and custody
need randomness and external calls; those operations must stay outside the pure
planning path so that planning, policy, and simulation remain reproducible.

## API and versioning posture

- Workspace version: `0.1.0`, `publish = false`.
- MSRV: Rust `1.87` (edition 2024), raised from 1.85 by
  [ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md) for the
  security-patched transitive `ctutils` release. The MSRV may rise when
  vetted dependencies require it, with an ADR and changelog note.
- Pre-1.0: breaking changes are allowed in minor releases, but must be
  documented.
- `pqc-core` is intended to be the most stable interface; `pqc-sdk` is the
  recommended application entry point once stabilised.
- `#[non_exhaustive]` is used on public enums to allow additive evolution.

## Open architectural questions

1. What is the first concrete protocol scope: key establishment only, signature
   workflows, or an envelope format? Each has different review needs.
2. Should provider naming become `pqc-provider`, or should neutral contracts and
   PQC/classical adapters split into separate crates?
3. Should policy be Rust traits, a versioned declarative format, or both, and
   how should plans be explained and validated without a network service?
4. How should peer capabilities be represented without making downgrade
   handling implicit?
5. How should orchestration plans represent ordering, failure policy, and
   recovery without embedding cryptographic constructions?
6. How should cross-node time disagreement, authenticated time sources, and
   grace-period policy be handled beyond the explicit per-coordinator
   assumptions and fail-closed checks implemented in `pqc-time`?
7. Where do session records live, who owns transitions, and how are they
   reconciled with custody and orchestration state?
8. What is the boundary between `pqc-state` metadata, proposed `pqc-lifecycle`
   planning, and proposed `pqc-custody` handles?
9. Which provider ecosystem(s) meet the evaluation bar for the remaining
   classical symmetric/KDF and PQC adapters, and how should the
   ML-KEM-768/ML-DSA-65/X25519/Ed25519 evaluation and vector-provenance
   approach (ADR-0012, ADR-0014, ADR-0015) generalize? Should a future hybrid
   slice pursue the design-only X-Wing research in ADR-0016 after provider,
   SHA-3/KDF, and review gates?
10. How should benchmarking and adversarial evaluation results be recorded so
    they inform decisions without being mistaken for security assurance?

Answers require ADRs and review. Until then, the workspace stays at the
metadata and selection foundation described above.
