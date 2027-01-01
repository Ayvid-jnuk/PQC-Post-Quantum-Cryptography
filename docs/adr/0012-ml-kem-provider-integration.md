# ADR-0012: Vetted ML-KEM-768 provider integration and declared operation capabilities

- **Status:** Accepted (MSRV decision amended by
  [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md))
- **Date:** 2026-12-31
- **Deciders:** PQC maintainers (Sprint 2 ML-KEM provider slice)
- **Related:** [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0005](0005-deterministic-posture-based-selection.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0011](0011-deterministic-orchestration-pipeline.md),
  [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0014](0014-ml-dsa-provider-integration.md)

> **Amendment (2027-01-01, ADR-0015):** ADR-0015 appends three key-agreement
> operations to the generic vocabulary and adds X25519 and Ed25519 adapters in
> `pqc-pqc::x25519` and `pqc-pqc::ed25519`. The ML-KEM-768 adapter, its five
> declared KEM operations, its API, and its pinned dependency are unchanged.
>
> **Amendment (2027-01-01):** ADR-0014 extends the generic operation vocabulary
> with four signature operations and widens `ProviderOperations` from `u8` to
> `u16`. The ML-KEM-768 adapter now declares only its five KEM operations
> (`KEM_OPERATIONS`) rather than the global all-operations set; its API,
> behavior, pinned dependency, and validation scope are unchanged.
>
> **Amendment (2026-12-31):** After the dependency graph was locked, the
> local `cargo-deny check` found `RUSTSEC-2026-0385` in transitive `ctutils`
> 0.4.2. Fixed `ctutils` releases require Rust 1.87, so
> [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md) raises the
> workspace MSRV from 1.85 to 1.87 and updates the lockfile to `ctutils 0.4.9`.
> The direct `ml-kem = 0.3.3` and `zeroize = 1.9.2` pins and adapter design are
> unchanged. References below to preserving MSRV 1.85 describe the initial
> provider-evaluation rationale; the current MSRV is 1.87.

## Context

PQC's provider boundary previously exposed only declared algorithm metadata.
The project now needs a real, vetted ML-KEM-768 integration that:

- delegates FIPS 203 key generation, encapsulation, and decapsulation to a
  maintained provider library rather than implementing primitives in PQC;
- initially targets the existing Rust 1.85 MSRV where a suitable maintained
  crate exists, with an explicit MSRV ADR if a security or dependency
  requirement forces a higher MSRV (which led to ADR-0013);
- differentiates a provider's declared capabilities, its declared availability,
  and the operations an execution plan may report as executable;
- keeps ML-KEM-specific types and behavior out of `pqc-core` and `pqc-engine`;
- validates public keys and ciphertexts, handles implicit rejection correctly,
  protects secret types, and is covered by official known-answer and negative
  tests; and
- adds no protocol, peer authentication, key custody, hybrid combiner, or
  production-readiness claim.

Known-answer vectors alone do not establish implementation security. The
provider decision and adapter tests here are functional conformance and
engineering-integrity evidence, not an audit or certification.

## Provider library evaluation

Evaluation was performed on 2026-12-31 against the checklist in
[references.md](../references.md). Candidates were screened for maintenance,
advisories, FIPS 203 status, license, MSRV, randomness handling, platform
support, and FFI/`unsafe` exposure.

| Candidate | Findings at review date | Decision |
| --- | --- | --- |
| `ml-kem` `=0.3.3` (RustCrypto) | Pure Rust, `no_std`-capable with `alloc`, implements FIPS 203 ML-KEM, edition 2024, MSRV 1.85, license `Apache-2.0 OR MIT`; repository actively maintained; no OSV advisories found for the crate and no advisory in the RustCrypto KEMs repository affecting it (a repository advisory existed only for the unrelated `hqc-kem`); this review is not a guarantee against future advisories. | **Selected.** Pinned exactly. |
| `ml-kem` `0.3.4`+ (including `0.3.8`) | Newer releases raise the MSRV above 1.85 (observed 1.87 and 1.89 requirements during resolution). | Rejected at initial selection to preserve MSRV 1.85; the direct pin remains unchanged after ADR-0013, and a future update should re-evaluate these releases. |
| `libcrux-ml-kem` `0.0.13` | Maintained Cryspen implementation with formal-verification work, but the reviewed release required MSRV 1.88. Its verification scope and assumptions were not independently assessed here. | Rejected for this slice to avoid an MSRV bump; a future candidate if the project accepts a higher MSRV or a separate provider decision. |
| `pqcrypto` / `pqcrypto-kyber` | Bindings around PQClean C code with FFI/`unsafe` and build-system surface; the available releases are older (2024) and use legacy Kyber naming/parameters rather than the FIPS 203 ML-KEM interface. | Rejected: avoids unmaintained bindings and legacy Kyber/FIPS 203 confusion. |
| Implementing ML-KEM in PQC | Would duplicate specialist cryptography and constant-time arithmetic. | Rejected by [ADR-0003](0003-no-custom-cryptography.md). |

The selected dependency set is small and pinned in the workspace manifest and
`Cargo.lock`:

- `ml-kem = "=0.3.3"` with `default-features = false` and features `alloc`,
  `getrandom`, `hazmat`, and `zeroize`. `getrandom` supplies provider/OS
  randomness through `TryCryptoRng`; `zeroize` enables decapsulation-key
  zeroization; `hazmat` only unhides the deterministic encapsulation API used
  internally for random-`m` encapsulation and the feature-gated test helpers.
- `zeroize = "=1.9.2"` (MSRV 1.85, `Apache-2.0 OR MIT`) as a direct dependency
  of `pqc-pqc` for shared-secret and temporary-buffer zeroization.

Both dependencies are confined to `pqc-pqc`; `pqc-core` remains dependency-free
and `pqc-engine` contains no algorithm-specific dependency or ML-KEM code.
The dependency tree also includes transitive crates resolved by Cargo; they
are pinned in `Cargo.lock` and subject to `deny.toml` and `cargo-deny` review.
A local `cargo-deny check` (cargo-deny 0.22.3, run after locking the graph)
found `RUSTSEC-2026-0385` in transitive `ctutils` 0.4.2 (reached through
`hybrid-array`'s enabled `ctutils` feature). The lockfile was updated to
`ctutils 0.4.9`, whose MSRV is Rust 1.87; this raised the workspace MSRV via
[ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md). With that
update, `cargo-deny check` passes (`advisories ok, bans ok, licenses ok,
sources ok`) with no advisory ignore entries.

## Decision

### 1. Generic operation-capability vocabulary in `pqc-pqc`

1. Add a provider-neutral operation vocabulary:
   - `ProviderOperation`: `KeyGeneration`, `EncapsulationKeyImport`,
     `EncapsulationKeyExport`, `Encapsulation`, `Decapsulation`.
   - `ProviderOperations`: a small set type with `none`, `all`,
     `from_operation`, `with`, `union`, `contains`, `is_empty`, and
     deterministic declaration-order iteration/display.
   - `AlgorithmOperationCapabilities`: an association of an `AlgorithmId` with
     its declared `ProviderOperations`.
2. Extend `ProviderDescriptor` with an ordered list of per-algorithm
   operation-capability entries. `ProviderDescriptor::new` remains
   backward-compatible and starts with no operations; builders
   `with_operation_capabilities` and `with_algorithm_operations` attach
   declarations, and accessors expose them (`operation_capabilities`,
   `operations_for`).
3. Extend `Provider` with a default method
   `operation_capabilities(&AlgorithmId) -> ProviderOperations` returning
   `ProviderOperations::NONE`. `Provider::provider_descriptor` captures the
   non-empty declared operation sets for the provider's declared algorithms.
   Existing metadata-only fixtures therefore continue to declare no executable
   operations.

Declared capabilities are adapter claims, not runtime verification that an
implementation exists, is correct, is constant-time, or is secure.

### 2. Engine, simulator, and facade integration

1. `ExecutionPlan::executable_operations` and
   `Selection::executable_operations` return the operations declared by the
   selected **available** provider for the selected algorithm. They return the
   empty set for metadata-only providers and never invent operations from
   algorithm descriptors.
2. Unavailable providers are rejected before selection:
   `EngineError::ProviderUnavailable` in `Engine` and the existing
   `RejectionReason::ProviderUnavailable` in `Orchestrator`. A provider whose
   availability is `Unavailable` cannot be planned or selected even when it
   declares operations.
3. `Orchestrator` canonical discovery preserves and deterministically orders
   operation-capability entries alongside algorithm descriptors. Plans record
   executable operations only from the selected available provider, and plan
   explanations list those operations or state "no executable operations".
   Existing metadata-only plans and rejection behavior remain compatible.
4. `ExecutionPlan`, `Selection`, and simulator traces remain metadata-only
   artifacts: they carry operation names and capability declarations, never
   key material, shared secrets, ciphertexts, or randomness.
5. `pqc-sim` trace rendering includes per-algorithm declared operations in
   canonical providers and planned executable operations in step outcomes.
   `pqc-testkit::TestProvider` remains metadata-only and declares no
   operations.
6. `pqc-sdk` re-exports the new provider/capability and ML-KEM adapter types
   and provides a runnable `ml_kem_provider` example.

### 3. ML-KEM-768 adapter in `pqc-pqc::ml_kem`

1. **Identity and metadata.** The adapter declares algorithm id `ml-kem-768`,
   provider id `rustcrypto-ml-kem-768`, family `KeyEncapsulation`, class
   `PostQuantum`, declared category `Category3`, status `Active`, and all five
   `ProviderOperation` values. Public constants record encapsulation-key
   length 1184 bytes, ciphertext length 1088 bytes, shared-secret length 32
   bytes, and seed length 64 bytes.
2. **Availability.** `MlKem768Provider::new()` is available;
   `unavailable()` and `with_availability(...)` allow explicit
   unavailability. Every operation checks availability first and fails closed
   with `MlKem768Error::ProviderUnavailable`. Declarations remain visible in
   the provider descriptor when unavailable so callers can distinguish
   capability declarations from availability.
3. **Operations.** `MlKem768Provider` exposes:
   - `generate_keypair()` using fallible provider/OS randomness;
   - `import_encapsulation_key(&[u8])` and `export_encapsulation_key(...)`;
   - `encapsulate(&MlKem768EncapsulationKey)` using fallible OS randomness for
     `m` followed by provider deterministic encapsulation;
   - `decapsulate(&MlKem768DecapsulationKey, &MlKem768Ciphertext)`.
4. **Input types and validation.** `MlKem768EncapsulationKey` is imported only
   after exact length and FIPS 203 encoding validation via the provider crate;
   export returns canonical bytes. `MlKem768Ciphertext` enforces exact
   ciphertext length only. A valid-length modified ciphertext is not rejected
   at import: FIPS 203 implicit rejection applies during decapsulation,
   returning the provider's pseudorandom shared secret instead of the sender's
   secret. `MlKem768Error` distinguishes invalid encapsulation-key length,
   invalid encapsulation-key encoding, invalid ciphertext length, randomness
   unavailability, and provider unavailability; error values contain no secret
   material.
5. **Secret handling.** `MlKem768DecapsulationKey` is opaque, non-`Clone`,
   redacted in `Debug`, and exposes no seed or expanded-key serialization.
   Its inner provider key is zeroized on drop by `ml-kem/zeroize`, and the
   wrapper also implements the `ZeroizeOnDrop` marker.
   `MlKem768SharedSecret` is opaque, non-`Clone`, redacted in `Debug`,
   exposes bytes only through explicit `expose_secret()`, and zeroizes on drop.
   `MlKem768KeyPair` and `MlKem768Encapsulation` are non-secret-printing
   wrappers whose `Debug` output redacts secret components. Temporary `m` and
   shared-key buffers are zeroized after use.
6. **Deterministic test helpers.** A non-default `test-vectors` feature exposes
   `generate_keypair_from_seed` (64-byte `d || z`) and
   `encapsulate_deterministic` (32-byte `m`) for known-answer and fixture
   tests. Their documentation warns that they bypass system randomness and
   must not be used in production. Internal unit tests also use a private
   expanded-key decoder solely to check NIST ACVP decapsulation/key-validation
   vectors; no production secret-key import or serialization API is exposed.
7. **No ML-KEM leakage into planning layers.** ML-KEM types and behavior live
   only in `pqc-pqc::ml_kem`; `pqc-core` and `pqc-engine` remain generic and
   algorithm-agnostic. The adapter provides KEM operations only, not key
   derivation, hybrid combination, transcript binding, authentication, key
   storage, or a communication protocol. Shared secrets are returned to the
   caller and are not consumed by the engine or state layers.

### 4. Test and vector strategy

1. Compact tab-separated fixtures are committed under
   `crates/pqc-pqc/tests/vectors/` with `PROVENANCE.md` recording the NIST
   ACVP source, commit, retrieval date, transformations, hashes, and NIST
   notice. Extracts cover ML-KEM-768 key generation (25 vectors),
   encapsulation (25), decapsulation including valid and modified-ciphertext
   implicit rejection (10), encapsulation-key checks (10), and
   decapsulation-key checks (10).
2. Tests also cover round trips, malformed key/ciphertext lengths, invalid key
   encodings, unavailable-provider fail-closed behavior, operation-capability
   metadata and canonical ordering, deterministic test helpers, and absence of
   secret values from `Debug` output and error text. Engine, simulator, SDK,
   and provider-contract tests verify the distinction between metadata-only,
   declared capability, availability, and executable-operation surfaces.
3. Passing official vectors demonstrates functional agreement with those
   vectors. It is not a security audit, side-channel assessment, FIPS 140
   validation, or production-readiness evidence.

## Consequences

### Positive

- PQC now has a real, pinned, pure-Rust ML-KEM-768 provider adapter behind the
  existing provider boundary; the MSRV is Rust 1.87 (raised from 1.85 by
  [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md) for the
  security-patched transitive `ctutils` release).
- Generic planning remains provider-neutral and cannot claim operations a
  provider did not declare or select an unavailable provider.
- Key and shared-secret types are explicitly opaque, redacted, and zeroizing;
  no secret material enters metadata plans, traces, errors, or state.
- Official NIST ACVP vectors and negative tests provide reproducible
  conformance checks and recorded provenance.

### Negative / trade-offs

- The workspace now has third-party cryptography and transitive dependencies;
  supply-chain and advisory review is therefore an ongoing obligation.
- Version `0.3.3` remains pinned (initial selection favored MSRV 1.85) and
  will miss fixes or improvements available in newer releases until a
  separate provider update is reviewed; the transitive `ctutils` dependency
  was updated to a security-patched release under ADR-0013.
- The adapter does not provide key custody, secure memory locking, swap/core
  dump protection, key serialization, rotation, or protocol integration.
- Side-channel and constant-time behavior of the provider and adapter has not
  been independently reviewed. For example, explicit `expose_secret()` hands
  raw bytes to callers, who become responsible for their handling.
- Declared capabilities and availability are unverified adapter claims; PQC
  cannot prove a provider implementation, parameter set, or future runtime
  state.
- Test-only deterministic helpers exist in the public API behind a feature and
  could be misused if a downstream build enables `test-vectors` in production;
  documentation and review must discourage this.

## Alternatives considered

- **Wait for the full Phase 1/3 provider program before adding any operation.**
  Rejected for this explicit Sprint 2 slice: the project needs an end-to-end
  vetted KEM integration and capability distinction now, while retaining
  pre-alpha boundaries and disclaimers.
- **Adopt the newest `ml-kem` release and raise MSRV.** Initially rejected to
  preserve Rust 1.85 compatibility. The MSRV was later raised to 1.87 by
  ADR-0013 for the advisory-patched transitive `ctutils` release, while the
  `ml-kem` pin stayed at `0.3.3`; a future review may update the pin.
- **Use `PQClean` bindings or FFI.** Rejected: FFI/`unsafe`/build complexity and
  legacy Kyber concerns.
- **Put ML-KEM constants/types in `pqc-core` or `pqc-engine`.** Rejected:
  violates provider isolation and algorithm neutrality; only generic operation
  capability metadata belongs in the shared boundary.
- **Serialize decapsulation keys or expose seeded/expanded key import in the
  public adapter.** Rejected: key storage/custody is a separate, unreviewed
  boundary; exposing it would create secret-handling obligations without a
  design. Test vectors use a private test-only decoder instead.
- **Treat corrupt ciphertexts as a hard error.** Rejected: FIPS 203 specifies
  implicit rejection for valid-length ciphertexts that fail re-encryption.
  Length and encoding validation occur at the appropriate import boundaries.
- **Let plans advertise operations based only on algorithm metadata.** Rejected:
  metadata-only fixtures must not claim executable operations, and unavailable
  providers must not be planned.

## Follow-up

- Refresh the dependency evaluation when `ml-kem` releases change, new
  advisories appear, or an MSRV change is proposed (see ADR-0013 for the
  current MSRV of Rust 1.87).
- Add independent provider/side-channel review and cryptographic review before
  any production or protocol claim (PB-602, PB-603).
- Design key custody, storage, rotation, and protocol binding separately
  (PB-403, PB-309, PB-208, PB-210).
- Keep `cargo-deny`, license, advisory, MSRV, and cross-platform CI checks
  passing for the pinned dependencies.
- Revisit whether deterministic test helpers should move behind a dedicated
  test-support crate or remain feature-gated here.
