# ADR-0014: Vetted ML-DSA-65 provider integration and signature operation capabilities

- **Status:** Accepted
- **Date:** 2027-01-01 (provider evaluation and vector work performed 2026-12-31)
- **Deciders:** PQC maintainers (Sprint 3 ML-DSA provider slice)
- **Related:** [ADR-0001](0001-workspace-and-crate-boundaries.md),
  [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0005](0005-deterministic-posture-based-selection.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0012](0012-ml-kem-provider-integration.md),
  [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md),
  [ADR-0015](0015-classical-provider-integration.md)

> **Amendment (2027-01-01):** ADR-0015 appends three key-agreement operations
> to the generic vocabulary (`ProviderOperation::ALL` now has twelve entries)
> and adds X25519 and Ed25519 adapters in `pqc-pqc::x25519` and
> `pqc-pqc::ed25519`. The ML-DSA-65 adapter, its five declared signature
> operations, its API, and its pinned dependency are unchanged.

## Context

PQC's provider boundary previously exposed real operations only for ML-KEM-768.
The project now needs a vetted FIPS 204 ML-DSA-65 digital signature integration
that:

- delegates key generation, signing, and verification to a maintained provider
  library rather than implementing lattice arithmetic or encodings in PQC;
- extends the provider-neutral operation vocabulary so signature capabilities can
  be declared honestly without making ML-KEM providers claim them;
- supports signing-key generation, verifying-key export/import validation,
  hedged signing with system randomness, and signature verification;
- protects signing keys with opaque, non-`Clone`, redacted, zeroizing types;
- validates lengths, encodings, context limits, and availability with typed,
  fail-closed errors;
- includes official NIST ACVP vectors with recorded provenance plus negative,
  randomness-failure, and secret-redaction tests;
- keeps `pqc-core` dependency-free and `pqc-engine` free of algorithm-specific
  code; and
- adds no peer-authentication protocol, custody boundary, key storage,
  pre-hash/external-mu interfaces, or production/audit security claim.

Passing known-answer vectors demonstrates functional conformance only. It is
not a security audit, side-channel assessment, FIPS validation, or evidence of
production readiness.

## Provider library evaluation

Candidates were reviewed on 2026-12-31 against the checklist in
[references.md](../references.md): maintenance, advisories, FIPS 204 final
status, license, MSRV, platform support, randomness handling, and FFI/`unsafe`
surface.

| Candidate | Findings at review date | Decision |
| --- | --- | --- |
| `ml-dsa` `=0.1.3` (RustCrypto) | Pure Rust, `no_std`-capable with `alloc`, implements FIPS 204 final ML-DSA, edition 2024, MSRV 1.87, license `Apache-2.0 OR MIT`; maintained in the RustCrypto signatures repository; no `unsafe` in the crate; supports `getrandom` and `zeroize` features. Advisory review found the timing side-channel issue tracked as `RUSTSEC-2025-0144` / `CVE-2026-22705` for affected early releases; this review is not a guarantee against future advisories. The selected `0.1.3` includes the relevant constant-time/rejection-sampling fixes (including the `0.1.2` fallible rejection-sampling and constant-time changes and the `0.1.3` Arm Cortex-M3 constant-time fix). | **Selected.** Pinned exactly (`=0.1.3`); no advisory ignore entry is added. |
| `libcrux-ml-dsa` `0.0.13` (Cryspen) | Maintained implementation with formal-verification work; license `Apache-2.0`; the reviewed release requires MSRV 1.88. The verification scope, assumptions, and platform coverage were not independently assessed here. | Rejected for this slice because it would raise the MSRV above the existing Rust 1.87. A future provider decision may re-evaluate it if a separate MSRV ADR is accepted. |
| `pqcrypto-dilithium` / PQClean or other legacy bindings | Bindings around C implementations with FFI/`unsafe`/build-system surface; available interfaces target older Dilithium parameters/naming rather than final FIPS 204 ML-DSA. | Rejected: avoids legacy-parameter confusion and unreviewed FFI/`unsafe`. |
| Implementing ML-DSA in PQC | Would duplicate specialist cryptography, encodings, and constant-time arithmetic. | Rejected by [ADR-0003](0003-no-custom-cryptography.md). |

### Selected dependency graph and MSRV

- `ml-dsa = "=0.1.3"` with `default-features = false` and features `alloc`,
  `getrandom`, and `zeroize`. `alloc` is needed for key/signature types,
  `getrandom` supplies OS-backed randomness through the provider's fallible
  RNG traits, and `zeroize` enables signing-key memory clearing. `pkcs8` and
  other optional key-format features are deliberately not enabled; no
  production secret-key serialization API is exposed.
- The dependency is confined to `pqc-pqc` (`ml-dsa.workspace = true`).
  `pqc-core` remains dependency-free and `pqc-engine` contains no
  ML-DSA-specific dependency, type, or algorithm code.
- `Cargo.lock` locks the transitive graph, including `module-lattice 0.2.7`
  (unified with the existing ML-KEM graph; no duplicate `module-lattice`
  version), `signature 3.0.0`, `shake 0.1.0`, `digest 0.11.3`, `keccak 0.2.2`,
  `block-buffer 0.12.3`, `sponge-cursor 0.1.0`, and `cpufeatures 0.3.2`.
- **No MSRV change is required.** The workspace already requires Rust 1.87
  under [ADR-0013](0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md), which
  satisfies `ml-dsa 0.1.3`'s declared MSRV. A `cargo +1.87.0 check --workspace
  --all-targets --all-features --locked` passes. Any future dependency that
  raises this minimum requires a new explicit MSRV ADR.
- Local `cargo-deny check` passes with `deny.toml` unchanged and no advisory
  ignores. Advisory checks are point-in-time and limited to the configured
  databases; they do not establish that the graph is vulnerability-free.

## Decision

### 1. Extend the generic operation vocabulary for signatures

The existing five KEM operations keep their names, declaration order, and
labels. Four operations are appended:

- `ProviderOperation::VerifyingKeyImport` (`"verifying-key-import"`)
- `ProviderOperation::VerifyingKeyExport` (`"verifying-key-export"`)
- `ProviderOperation::Signing` (`"signing"`)
- `ProviderOperation::Verification` (`"verification"`)

`ProviderOperation::ALL` now has nine entries in that declaration order.
`ProviderOperations` uses a `u16` bitmask instead of `u8` to hold the nine bits;
its public set API, deterministic iteration/display, and ordering are
otherwise unchanged.

Crucially, the ML-KEM-768 adapter now declares only its five KEM operations
(`KEM_OPERATIONS`) rather than `ProviderOperations::all()`. Metadata-only
providers still declare no operations by default. The ML-DSA-65 adapter
declares `KeyGeneration`, `VerifyingKeyImport`, `VerifyingKeyExport`,
`Signing`, and `Verification`. Capability declarations remain unverified
adapter claims and do not make `pqc-engine` execute operations.

### 2. Isolated ML-DSA-65 adapter in `pqc-pqc::ml_dsa`

1. **Identity and metadata.** The adapter declares algorithm id `ml-dsa-65`,
   provider id `rustcrypto-ml-dsa-65`, family `Signature`, class `PostQuantum`,
   declared category `Category3`, status `Active`, and its five signature
   operations. Public constants record verifying-key length 1952 bytes,
   signature length 3309 bytes, signing-key seed length 32 bytes, and maximum
   FIPS 204 context length 255 bytes.
2. **Availability.** `MlDsa65Provider::new()` is available;
   `unavailable()` and `with_availability(...)` allow explicit unavailability.
   Every operation checks declared availability first and fails closed with
   `MlDsa65Error::ProviderUnavailable`. Declarations remain visible in provider
   descriptors when unavailable so callers can distinguish capability
   declarations from availability.
3. **Operations.** `MlDsa65Provider` exposes:
   - `generate_keypair()` using fallible OS-backed randomness through `SysRng`;
   - `import_verifying_key(&[u8])` and
     `export_verifying_key(&MlDsa65VerifyingKey)`;
   - `sign(&MlDsa65SigningKey, message, context)` using FIPS 204 pure external
     **hedged (randomized)** signing with `SysRng`;
   - `import_signature(&[u8])` and
     `verify(&MlDsa65VerifyingKey, message, context, &MlDsa65Signature)`.
4. **Input types and validation.**
   - `MlDsa65VerifyingKey` requires the exact 1952-byte FIPS 204 encoding.
     Every byte string of that exact length is syntactically valid `pkDecode`;
     a key that does not correspond to the signer is therefore rejected during
     verification rather than at import. Malformed lengths return
     `InvalidVerifyingKeyLength`; export returns canonical bytes.
   - `MlDsa65Signature` requires the exact 3309-byte length and validates FIPS
     204 signature decoding (including hint unpacking and `z` norm bounds) at
     import. Failures return `InvalidSignatureLength` or
     `InvalidSignatureEncoding`.
   - `sign` and `verify` reject context strings longer than 255 bytes with
     `InvalidContextLength` before calling the provider.
   - `verify` returns `Ok(())` when accepted and `InvalidSignature` when the
     key/message/context/signature combination is rejected.
   - Signing RNG failure is distinguished from provider rejection-sampling
     failure with a small private tracking RNG wrapper: RNG errors map to
     `RandomnessUnavailable`, while a provider signing-loop failure maps to
     `SigningFailed`. Key generation RNG failures map to
     `RandomnessUnavailable`.
   - Errors contain no signing-key, seed, message, signature-input, or
     randomness values.
5. **Secret handling.** `MlDsa65SigningKey` wraps the provider's expanded
   signing key rather than a `SigningKey` that retains the seed. It is opaque,
   non-`Clone`, redacted in `Debug`, exposes no seed or expanded-key
   serialization, and zeroizes on drop through `ml-dsa/zeroize`; the wrapper
   also implements the `ZeroizeOnDrop` marker. `MlDsa65KeyPair` is non-`Clone`
   and redacts its signing-key field in `Debug`; `into_parts()` consumes it to
   return secret and public parts. Verifying keys and signatures are public
   byte wrappers with canonical exports and length-only `Debug` output.
6. **Scope boundary.** The adapter supports only FIPS 204 pure external ML-DSA
   (empty or up to 255-byte context) through `ml-dsa`'s public API. It does
   not expose pre-hash ML-DSA, external-mu/internal interfaces, PKCS#8 or
   secret-key import/export, key storage/custody, identity binding, or any
   protocol. No custom signature algorithm, combiner, or deterministic
   production signing path is added.
7. **Deterministic test-only helpers.** A non-default `test-vectors` feature
   exposes `generate_keypair_from_seed` (32-byte seed), `sign_deterministic`,
   and `sign_with_fixed_randomness` (32-byte hedged randomness) solely for
   known-answer tests; their documentation warns that they bypass system
   randomness and must never be used in production. A private unit-test helper
   decodes ACVP expanded signing keys using the provider's deprecated
   `from_expanded` API solely to check official vectors; it is not public and
   not a production secret-key import API. Default builds use randomized key
   generation and hedged signing.
8. **Provider-neutral planning.** ML-DSA types and behavior live only in
   `pqc-pqc::ml_dsa`; `pqc-core` and `pqc-engine` remain generic and
   algorithm-agnostic. `pqc-sdk` re-exports the adapter types and provides a
   runnable `ml_dsa_provider` example. Operation-capability vocabulary changes
   alone do not add signature execution to the engine or to simulation traces.

### 3. Test and vector strategy

1. Four compact NIST ACVP fixtures are committed under
   `crates/pqc-pqc/tests/vectors/` with full source/commit/transformation/hash
   provenance in `PROVENANCE.md`:
   - key generation (`tgId=2`, 25 rows);
   - deterministic pure-external signature generation (`tgId=3`, 15 rows);
   - randomized/hedged pure-external signature generation (`tgId=15`, 15 rows);
   - pure-external signature verification (`tgId=3`, 15 rows with both valid
     and invalid expected outcomes).
2. Adapter tests cover keygen/siggen/sigver vector agreement, valid round trips,
   empty and maximum-length contexts, context overflow, modified
   message/context/key/signature rejection, malformed verifying-key lengths,
   malformed signature lengths and encodings, unavailable-provider fail-closed
   behavior, RNG-failure mapping, secret `Debug` redaction, non-`Clone`
   secret-type compilation expectations, operation ordering, ML-KEM's
   non-claim of signature operations, engine/SDK selection metadata, and
   feature-gated deterministic helpers.
3. Passing these tests demonstrates functional agreement and fail-closed
   handling for tested cases only. It is not a side-channel, fault-injection,
   fuzzing, audit, or production-readiness assessment.

## Consequences

### Positive

- PQC now has a real pinned pure-Rust ML-DSA-65 adapter beside ML-KEM-768 under
  the same provider boundary, with provider-neutral capability metadata
  distinguishing KEM and signature operations.
- Signing keys are opaque, non-`Clone`, redacted, non-serializable, and
  zeroizing; deterministic inputs are isolated behind the non-default
  `test-vectors` feature and private test support.
- Public-key, signature, context, availability, and randomness failures are
  explicit and typed, with no silent fallback or custom cryptography.
- Official NIST ACVP vectors and negative tests provide reproducible
  conformance checks with recorded provenance. No MSRV increase was needed.

### Negative / trade-offs

- The dependency graph grows with `ml-dsa` and its transitive crates, adding
  ongoing advisory, license, and supply-chain review obligations.
- Only the ML-DSA-65 parameter set, pure external mode, and direct adapter API
  are covered; pre-hash, other parameter sets, key parsing/import formats, and
  protocol integration are not.
- The adapter and provider have not been independently audited or side-channel
  reviewed. Zeroization is type-level best effort, not a guarantee against
  allocator copies, swap, core dumps, or memory remanence; no key custody or
  secure-memory locking exists.
- The provider pin `0.1.3` will miss future fixes until a reviewed update is
  made. Declared operation capabilities remain unverified adapter claims.
- Test-only deterministic helpers remain additive Cargo features and could be
  enabled accidentally in a downstream production build; documentation and
  review must discourage this.

## Alternatives considered

- **Use a newer or unpinned `ml-dsa` release.** Rejected: exact pinning matches
  the existing provider policy and makes advisory/version review explicit.
- **Use `libcrux-ml-dsa` and raise the MSRV.** Rejected for this slice to avoid
  an unplanned MSRV change; the reviewed `0.0.13` release requires Rust 1.88,
  and its verification assumptions were not independently assessed here.
- **Wrap legacy Dilithium/PQClean bindings.** Rejected for legacy parameter
  naming, FFI/`unsafe` exposure, and the lack of a clean final FIPS 204
  interface.
- **Add signature operations to the ML-KEM provider's declaration by keeping
  `ProviderOperations::all()`.** Rejected: a provider must declare only the
  operations it implements. The generic type was widened and each adapter now
  declares its own operation subset.
- **Expose pre-hash or external-mu interfaces immediately.** Rejected: they
  widen the misuse surface and are unnecessary for this pure external slice.
- **Expose deterministic production signing API unconditionally.** Rejected:
  default signing must use OS randomness; deterministic and fixed-randomness
  helpers stay behind the non-default `test-vectors` feature.
- **Add signing operation execution to `pqc-engine` or simulation.** Rejected:
  planning layers remain metadata-only and algorithm-neutral; binding and
  execution design is separate future work (PB-309).

## Follow-up

- Refresh the provider evaluation when `ml-dsa` releases change, advisories
  appear, or an MSRV change is proposed; any MSRV increase needs its own ADR.
- Add independent side-channel and cryptographic review before any production
  or protocol claim (PB-602, PB-603).
- Design key custody, storage, rotation, and protocol binding separately
  (PB-403, PB-309, PB-208, PB-210).
- Revisit whether deterministic test helpers belong in a dedicated
  test-support crate or remain feature-gated here.
- Keep `cargo-deny`, license, advisory, MSRV, and multi-platform CI checks
  passing for the pinned dependencies.
