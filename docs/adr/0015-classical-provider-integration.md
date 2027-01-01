# ADR-0015: Vetted classical provider integration for X25519 and Ed25519

- **Status:** Accepted
- **Date:** 2027-01-01
- **Deciders:** PQC maintainers (Sprint 4 classical provider slice)
- **Related:** [ADR-0001](0001-workspace-and-crate-boundaries.md),
  [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0005](0005-deterministic-posture-based-selection.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0012](0012-ml-kem-provider-integration.md),
  [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0014](0014-ml-dsa-provider-integration.md),
  [ADR-0016](0016-x25519-ml-kem-hybrid-composition.md)

## Context

PQC's provider boundary previously exposed real operations only for the
post-quantum ML-KEM-768 and ML-DSA-65 adapters. The broader scope requires
classical and post-quantum integration through the same provider-neutral
capability model. This slice adds the first classical adapters, for:

- **X25519** (RFC 7748): key generation, public-key import/export, and
  shared-secret derivation from a local secret key and peer public key; and
- **Ed25519** (RFC 8032): key generation, verifying-key import/export, pure
  signing, and verification.

The slice must:

- delegate every primitive and encoding to maintained, vetted crates rather
  than implementing field arithmetic, clamping, point decoding, hashing, or
  signature equations in PQC;
- extend the generic operation vocabulary additively so key-agreement
  capabilities can be declared honestly while existing ML-KEM and ML-DSA
  adapters keep their own operation subsets;
- integrate the adapters with the existing provider-neutral discovery and
  orchestration planning engine without adding algorithm-specific logic to
  `pqc-engine` or dependencies to `pqc-core`;
- keep secret and shared-secret material opaque, non-`Clone`, redacted in
  `Debug`, zeroizing, and free of production serialization APIs;
- validate lengths and encodings with typed, fail-closed errors and explicit
  availability handling;
- include official RFC 7748 and RFC 8032 vectors with recorded provenance,
  negative tests, randomness-failure tests, and orchestration/SDK coverage;
- preserve the existing ML-KEM-768 and ML-DSA-65 behaviour and pins; and
- add no KDF, hybrid combiner, protocol, peer authentication, key custody,
  key storage, or production/audit security claim.

Known-answer vectors and tests demonstrate functional conformance for tested
cases only. They are not a security audit, side-channel assessment, FIPS
validation, or evidence of production readiness. The X25519 adapter returns a
raw Diffie-Hellman shared secret; it does not turn that value into a symmetric
key. Hybrid composition with ML-KEM is researched separately in
[ADR-0016](0016-x25519-ml-kem-hybrid-composition.md) and is not implemented
here.

## Provider library evaluation

Candidates were reviewed on 2027-01-01 against the checklist in
[references.md](../references.md): maintenance, advisories, standards
coverage, license, MSRV, `unsafe`/FFI surface, randomness handling, and secret
handling.

| Candidate | Findings at review date | Decision |
| --- | --- | --- |
| `x25519-dalek = 3.0.0` (dalek cryptography) | Pure Rust wrapper over `curve25519-dalek`, implements RFC 7748 X25519, edition 2024, MSRV 1.85, license `BSD-3-Clause`; maintained in the dalek cryptography repositories. The `static_secrets` feature enables reusable/static secret-key operations without the `reusable_secrets` API naming; the `getrandom` feature is not enabled because its convenience `random()` path can panic rather than return a fallible error. No `unsafe` in PQC adapter code. | **Selected.** Pinned exactly (`=3.0.0`) with the `static_secrets` feature. |
| `ed25519-dalek = 3.0.0` (dalek cryptography) | Pure Rust wrapper over `curve25519-dalek` and `ed25519`, implements RFC 8032 Ed25519, edition 2024, MSRV 1.85, license `BSD-3-Clause`; default features include `fast` and `zeroize` but not key-format or legacy-compatibility options. `legacy_compatibility`, `hazmat`, `pkcs8`, `serde`, `batch`, `digest`, and `rand_core` are deliberately not enabled. No `unsafe` in PQC adapter code. | **Selected.** Pinned exactly (`=3.0.0`) with default features. |
| Direct `curve25519-dalek` assembly | Would require selecting and wiring low-level Montgomery/Edwards APIs, hashing, and signature encodings in PQC. | Rejected: duplicates the reviewed high-level RFC wrappers and widens the misuse surface. |
| `ring`, `aws-lc-rs`, or other C/FFI-backed providers | May offer high-quality vetted implementations, but bring native build/FFI/`unsafe` or platform surface and a separate provider evaluation. | Deferred: not needed for this slice and would require independent review of build and binding surface. |
| Implementing X25519/Ed25519 in PQC | Would duplicate specialist constant-time arithmetic and encodings. | Rejected by [ADR-0003](0003-no-custom-cryptography.md). |

### Selected dependency graph and MSRV

- `x25519-dalek = "=3.0.0"` with default features plus `static_secrets`.
  `reusable_secrets` and `getrandom` features are not enabled. Key generation
  uses direct fallible OS randomness rather than the crate's convenience
  generator.
- `ed25519-dalek = "=3.0.0"` with default features. No `legacy_compatibility`,
  `hazmat`, `pkcs8`, `serde`, `batch`, `digest`, or `rand_core` features are
  enabled; no key-format serialization or non-strict compatibility mode is
  exposed.
- `getrandom = "=0.4.4"` (`default-features = false`) is a direct dependency
  of `pqc-pqc` for fallible `getrandom::fill` calls used by X25519 and Ed25519
  key generation and by the ML-KEM/ML-DSA random paths where applicable. It is
  not used to derive secrets from time.
- `zeroize = "=1.9.2"` remains the direct zeroization dependency, and the
  selected dalek crates provide their own zeroization support for secret
  types.
- New locked transitive crates include `curve25519-dalek 5.1.1` (+
  `curve25519-dalek-derive 0.1.1`), `ed25519 3.0.0`, `fiat-crypto 0.3.0`,
  `sha2 0.11.0`, and `subtle 2.6.1` (plus existing shared crates). No duplicate
  incompatible versions of the workspace's existing provider dependencies are
  introduced.
- Advisory review: `curve25519-dalek 5.1.1` includes the fix for
  `RUSTSEC-2026-0620` (fixed in `>=5.1.0`), and `ed25519-dalek 3.0.0`
  includes the released fix for `RUSTSEC-2022-0093` (`>=2`). No advisory
  ignore entry is added to `deny.toml`. Advisory checks are point-in-time and
  limited to configured databases; they do not establish that the graph is
  vulnerability-free.
- The dependencies are confined to `pqc-pqc`. `pqc-core` remains
  dependency-free and `pqc-engine` contains no X25519/Ed25519-specific
  dependency, type, or algorithm code.
- **No MSRV change is required.** `x25519-dalek 3.0.0` and
  `ed25519-dalek 3.0.0` declare MSRV 1.85, below the workspace MSRV of Rust
  1.87 established by
  [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md). A
  `cargo +1.87.0 check --workspace --all-targets --all-features --locked`
  passes.

## Decision

### 1. Extend the generic operation vocabulary for key agreement

The existing nine operations keep their names, declaration order, and labels.
Three key-agreement operations are appended:

- `ProviderOperation::KeyAgreementPublicKeyImport`
  (`"key-agreement-public-key-import"`)
- `ProviderOperation::KeyAgreementPublicKeyExport`
  (`"key-agreement-public-key-export"`)
- `ProviderOperation::SharedSecretDerivation` (`"shared-secret-derivation"`)

`ProviderOperation::ALL` now has twelve entries in that declaration order.
`ProviderOperations` remains a `u16` bitmask, which has room for the twelve
bits; its set API, deterministic iteration/display, and ordering are otherwise
unchanged. Each adapter declares only the operations it implements: ML-KEM
declares its five KEM operations, ML-DSA declares key generation plus
verifying-key import/export, signing, and verification, X25519 declares key
generation plus the three key-agreement operations, and Ed25519 declares key
generation plus verifying-key import/export, signing, and verification.
Metadata-only providers still declare no operations.

### 2. Isolated X25519 adapter in `pqc-pqc::x25519`

1. **Identity and metadata.** `X25519Provider` declares algorithm id
   `x25519`, provider id `dalek-x25519`, family `KeyAgreement`, class
   `Classical`, no declared NIST category (`None`), status `Active`, and the
   four key-agreement operations above. Public constants record
   `PUBLIC_KEY_LENGTH = 32`, `SECRET_KEY_LENGTH = 32`, and
   `SHARED_SECRET_LENGTH = 32`.
2. **Availability.** `X25519Provider::new()` is available; `unavailable()` and
   `with_availability(...)` allow explicit unavailability. Every operation
   checks availability first and fails closed with
   `X25519Error::ProviderUnavailable`. Descriptors keep declared capabilities
   visible when unavailable.
3. **Operations.** `X25519Provider` exposes `generate_keypair()`,
   `import_public_key(&[u8])`, `export_public_key(&X25519PublicKey)`,
   `derive_shared_secret(&X25519SecretKey, &X25519PublicKey)`, plus
   `availability()` and `algorithm_id()`.
4. **Secret handling.**
   - `X25519SecretKey` wraps `x25519_dalek::StaticSecret`; it is opaque,
     non-`Clone`, has redacted `Debug` output, exposes no byte-serialization
     or production import API, zeroizes on drop through the provider, and
     implements the `ZeroizeOnDrop` marker.
   - `X25519SharedSecret` is non-`Clone`, redacted in `Debug`, zeroizes its
     32 bytes on drop, and exposes bytes only through explicit
     `expose_secret()`. It is a raw Diffie-Hellman result, not a finished
     symmetric key.
   - `X25519KeyPair` is non-`Clone`, redacts its secret field in `Debug`, and
     provides `public_key()`, `secret_key()`, and consuming `into_parts()`.
   - `X25519PublicKey` is a cloneable, equality/hashable 32-byte public-key
     wrapper with length-only redacted-style `Debug`, `from_bytes`,
     `as_bytes`, and `to_bytes`.
   - Temporary key-generation byte buffers are zeroized on success and error.
   - Typed error values contain no secret keys, shared secrets, or randomness.
5. **Validation and failure semantics.**
   - Public-key import validates exact 32-byte length and returns
     `X25519Error::InvalidPublicKeyLength { expected, actual }` otherwise. As
     X25519 public keys are encoded coordinates rather than validated curve
     points at import, all 32-byte strings are accepted at this boundary.
   - `derive_shared_secret` checks the provider's contributory result and also
     rejects an all-zero output, returning
     `X25519Error::NonContributorySharedSecret` for low-order peer keys
     instead of exposing the predictable value.
   - Key generation uses fallible `getrandom::fill`; failure returns
     `X25519Error::RandomnessUnavailable` and does not return key material.
   - No per-operation fallback, custom clamping, field arithmetic, or key
     derivation is performed by PQC.
6. **Deterministic test-only helper.** A non-default `test-vectors` feature
   exposes `keypair_from_secret_bytes(&[u8; 32])` for known-answer tests. Its
   documentation warns that it bypasses system randomness and must never be
   used in production. The helper still checks provider availability. No
   public production secret-key import or serialization API is exposed.
7. **Scope boundary.** The adapter provides X25519 operations only. It does
   not provide an X448 adapter, key derivation, hybrid combination, transcript
   binding, authentication, key storage/custody, or a protocol.

### 3. Isolated Ed25519 adapter in `pqc-pqc::ed25519`

1. **Identity and metadata.** `Ed25519Provider` declares algorithm id
   `ed25519`, provider id `dalek-ed25519`, family `Signature`, class
   `Classical`, no declared NIST category (`None`), status `Active`, and the
   five signature operations (`KeyGeneration`, `VerifyingKeyImport`,
   `VerifyingKeyExport`, `Signing`, `Verification`). Public constants record
   `VERIFYING_KEY_LENGTH = 32`, `SIGNATURE_LENGTH = 64`, and
   `SIGNING_KEY_SEED_LENGTH = 32`.
2. **Availability.** `Ed25519Provider::new()` is available; `unavailable()`
   and `with_availability(...)` allow explicit unavailability. Every operation
   checks availability first and fails closed with
   `Ed25519Error::ProviderUnavailable`.
3. **Operations.** `Ed25519Provider` exposes `generate_keypair()`,
   `import_verifying_key(&[u8])`, `export_verifying_key(...)`,
   `sign(&Ed25519SigningKey, message)`, `import_signature(&[u8])`,
   `verify(&Ed25519VerifyingKey, message, &Ed25519Signature)`,
   `availability()`, and `algorithm_id()`.
4. **Secret handling.**
   - `Ed25519SigningKey` wraps `ed25519_dalek::SigningKey`; it is opaque,
     non-`Clone`, redacted in `Debug`, exposes no seed or expanded-key
     serialization/import API, zeroizes on drop through the provider's
     `zeroize` support, and implements the `ZeroizeOnDrop` marker.
   - `Ed25519KeyPair` is non-`Clone`, redacts its signing key in `Debug`, and
     provides `verifying_key()`, `signing_key()`, and consuming
     `into_parts()`.
   - `Ed25519VerifyingKey` and `Ed25519Signature` are cloneable, equality/
     hashable public byte wrappers with length-only `Debug`, `from_bytes`,
     `as_bytes`, and `to_bytes`.
   - Temporary seed buffers used for key generation are zeroized on success
     and error.
   - Typed error values contain no signing keys, seeds, message contents, or
     randomness.
5. **Validation and failure semantics.**
   - Verifying-key import checks exact 32-byte length
     (`InvalidVerifyingKeyLength`) and that the bytes decode as a compressed
     Edwards point using the provider (`InvalidVerifyingKeyEncoding`). Weak or
     small-order keys are accepted by decoding but rejected during strict
     verification.
   - Signature import checks exact 64-byte length only
     (`InvalidSignatureLength`); structural canonicality is enforced by strict
     verification, which rejects small-order verifying keys and `R` values,
     non-canonical scalar `S`, and signatures that fail the verification
     equation, returning `InvalidSignature`.
   - Key generation uses fallible `getrandom::fill`; failure returns
     `RandomnessUnavailable`. Signing is pure RFC 8032 Ed25519, which is
     deterministic by specification and therefore consumes no per-signature
     randomness; provider signing failure maps to `SigningFailed`.
   - Export returns the canonical 32-byte verifying-key or 64-byte signature
     encoding. No pre-hash, Ed25519ph, Ed25519ctx, ZIP-215-verification mode,
     or legacy-compatibility mode is exposed.
6. **Deterministic test-only helper.** A non-default `test-vectors` feature
   exposes `generate_keypair_from_seed(&[u8; 32])` solely for known-answer
   tests, with the same non-production warning and availability check. No
   public production seed/secret-key import API is exposed. Deterministic
   helpers are additive Cargo features and must not be enabled in production
   builds.
7. **Scope boundary.** The adapter provides pure Ed25519 signature operations
   only. It does not provide certificate parsing, identity/trust binding, key
   formats such as PKCS#8, key storage/custody, pre-hash/context variants, or
   a protocol.

### 4. Provider-neutral orchestration integration

- The new operation vocabulary entries and adapter metadata flow through the
  existing generic `Provider`, `ProviderDescriptor`, `Engine`, and
  `Orchestrator` paths with no algorithm-specific code added to `pqc-engine`.
- Real X25519 and Ed25519 providers can be discovered, planned, and selected
  alongside ML-KEM-768 and ML-DSA-65; canonical discovery orders providers by
  identifier (`dalek-ed25519`, `dalek-x25519`, `rustcrypto-ml-dsa-65`,
  `rustcrypto-ml-kem-768`).
- Plans and selections report only the selected available provider's declared
  operations. `ClassicalOnly` requests can select classical key agreement or
  signature descriptors; `PostQuantumRequired` requests do not select these
  classical descriptors. Unavailable adapters are rejected before selection.
- As before, plans and selections remain metadata-only: they report declared
  capabilities and never execute adapters or cryptographic operations.

### 5. Test and vector strategy

1. Three compact fixtures are committed under
   `crates/pqc-pqc/tests/vectors/` with source, retrieval date, transformation,
   source hashes, and file hashes in `PROVENANCE.md`:
   - RFC 7748 Section 5.2 X25519 scalar multiplication vectors: single-call
     vectors 1–2 and iterated vectors at 1 and 1000 iterations (4 rows);
   - RFC 7748 Section 6.1 X25519 Diffie-Hellman vector (1 row); and
   - RFC 8032 Section 7.1 Ed25519 pure test vectors 1, 2, 3, 1024, and
     SHA(abc) (5 rows).
2. Integration tests in `crates/pqc-pqc/tests/x25519.rs` and
   `tests/ed25519.rs` cover metadata/operation declarations, generated-key
   round trips, public-key export/import validation, shared-secret agreement,
   all-zero/low-order X25519 rejection, malformed lengths/encodings,
   modified-message/key/signature rejection, weak/small-order/non-canonical
   Ed25519 rejection, unavailable-provider fail-closed behaviour, and
   feature-gated vector and helper checks. Unit tests cover randomness-failure
   mapping and secret redaction.
3. Engine tests cover real classical plans, four-provider coexistence and
   canonical discovery, and unavailable classical-provider rejection. SDK
   facade tests and a runnable `classical_providers` example demonstrate the
   adapters and capability distinctions.
4. Passing these tests demonstrates functional conformance and fail-closed
   handling for tested cases only. It is not a side-channel, fault-injection,
   fuzzing, audit, or production-readiness assessment.

## Consequences

### Positive

- PQC now has real, pinned, pure-Rust classical key-agreement and signature
  adapters beside the post-quantum providers under one provider boundary and
  operation-capability model.
- Secret keys, shared secrets, and key pairs are opaque, non-`Clone`, redacted,
  and zeroizing; public keys and signatures have explicit validation and
  canonical exports.
- X25519 low-order peer keys fail closed instead of yielding predictable
  shared secrets, and Ed25519 verification uses strict checks against weak
  keys and malleable encodings.
- Official RFC 7748/RFC 8032 vectors with provenance and negative tests give
  reproducible conformance evidence. No MSRV increase was needed.

### Negative / trade-offs

- The dependency graph grows with the dalek crates and their transitive
  crates, adding ongoing advisory, license, and supply-chain review
  obligations.
- Only X25519 and pure Ed25519 are covered; X448, Ed25519ph/ctx, key formats,
  key storage, custody, and protocol integration are not.
- X25519 shared secrets are raw Diffie-Hellman outputs and require a reviewed
  KDF before use; Ed25519 signatures are deterministic by specification and
  have not been fault-injection reviewed.
- The adapters and providers have not been independently audited or
  side-channel reviewed. Zeroization is type-level best effort, not a guarantee
  against allocator copies, swap, core dumps, or memory remanence.
- The exact pins will miss future fixes until a reviewed update is made.
  Declared operation capabilities remain unverified adapter claims.
- Test-only deterministic helpers are additive Cargo features and could be
  enabled accidentally downstream; documentation and review must discourage
  this.

## Alternatives considered

- **Use the `x25519-dalek` `getrandom` feature and `random()` helper.**
  Rejected: that convenience path can panic on RNG failure; direct fallible
  `getrandom::fill` maps failures to a typed error.
- **Enable `ed25519-dalek` `legacy_compatibility`, `hazmat`, or `pkcs8`.**
  Rejected: legacy mode weakens verification, `hazmat` exposes low-level
  primitives we should not use, and key-format serialization is outside this
  slice.
- **Do full point validation at Ed25519 key import.** Rejected: strict
  verification is the authoritative check for weak/small-order keys; keeping
  import at length + decoding matches the provider API and avoids a second
  custom validator.
- **Reject low-order X25519 keys only at import.** Rejected: contributory
  checking belongs at derivation where the actual shared secret is produced;
  import validates length only and derivation fails closed.
- **Implement a hybrid X25519 + ML-KEM construction now.** Rejected: no
  verified construction or review exists in the codebase yet; the research and
  design boundary is recorded separately in
  [ADR-0016](0016-x25519-ml-kem-hybrid-composition.md).
- **Add an algorithm-specific execution trait to `pqc-engine`.** Rejected:
  adapter methods remain concrete in `pqc-pqc`; planning stays provider-neutral
  and metadata-only (PB-309 is separate work).

## Follow-up

- Refresh the provider evaluation when the dalek crates release changes,
  advisories appear, or an MSRV change is proposed; any MSRV increase needs
  its own ADR.
- Add independent side-channel, fault, and cryptographic review before any
  production or protocol claim (PB-602, PB-603).
- Design key derivation and hybrid construction integration only after review
  of [ADR-0016](0016-x25519-ml-kem-hybrid-composition.md); add a SHA-3/KDF
  provider decision first if X-Wing is pursued.
- Design key custody, storage, rotation, and protocol binding separately
  (PB-403, PB-309, PB-208, PB-210).
- Keep `cargo-deny`, license, advisory, MSRV, and multi-platform CI checks
  passing for the pinned dependencies.
