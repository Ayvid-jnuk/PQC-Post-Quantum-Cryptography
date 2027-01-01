# pqc-pqc

Provider boundary between PQC and vetted cryptographic libraries.

Despite its name, this crate is **not PQC-only**. It is the current provider
boundary, metadata catalog, and adapter home for all algorithm classes PQC
intends to integrate: classical symmetric and asymmetric algorithms, key
derivation, post-quantum algorithms, and approved hybrid constructions.
Post-quantum cryptography is a major capability within the project, not the
whole project.

## Current scope

- `Provider` catalog trait with provider identity, descriptors, explicit
  `ProviderAvailability`, and a non-secret `ProviderDescriptor` snapshot.
- Generic operation-capability declarations: `ProviderOperation`,
  `ProviderOperations`, and `AlgorithmOperationCapabilities`. Descriptors and
  providers declare which operations an algorithm supports; declarations are
  metadata claims, not runtime verification or security guarantees.
  Metadata-only providers declare no operations.
- A direct ML-KEM-768 adapter in `pqc_pqc::ml_kem` backed by pinned
  `ml-kem = 0.3.3` under
  [ADR-0012](../../docs/adr/0012-ml-kem-provider-integration.md):
  - provider identity `rustcrypto-ml-kem-768` declaring algorithm `ml-kem-768`;
  - key-pair generation, encapsulation-key import/export validation,
    encapsulation, ciphertext validation, and decapsulation;
  - validated public encapsulation keys and ciphertexts, plus opaque
    non-`Clone` decapsulation-key and shared-secret types whose `Debug` output
    is redacted and which zeroize on drop;
  - typed errors that never contain secret values, including fail-closed
    `ProviderUnavailable` and `RandomnessUnavailable` variants;
  - FIPS 203 validation and implicit rejection delegated to the provider crate;
  - compact NIST ACVP test fixtures with recorded provenance in
    `tests/vectors/`, exercised by unit and integration tests;
  - non-default `test-vectors` feature exposing deterministic seed/fixed-`m`
    helpers for known-answer tests only. Do not enable it in production builds.
- A direct ML-DSA-65 signature adapter in `pqc_pqc::ml_dsa` backed by pinned
  `ml-dsa = 0.1.3` under
  [ADR-0014](../../docs/adr/0014-ml-dsa-provider-integration.md):
  - provider identity `rustcrypto-ml-dsa-65` declaring algorithm `ml-dsa-65`;
  - FIPS 204 pure external signing-key generation, verifying-key import/export
    validation, hedged (randomized) signing with an optional context up to 255
    bytes, signature import validation, and verification;
  - validated verifying keys (1952 bytes) and signatures (3309 bytes including
    FIPS 204 decoding), plus an opaque non-`Clone` signing-key type wrapping
    only the expanded key, a non-`Clone` redacted keypair, and redacted
    `Debug` output that zeroizes on drop;
  - typed errors with no secret values, including fail-closed
    `ProviderUnavailable`, `RandomnessUnavailable` distinct from
    `SigningFailed`, and signature/context validation failures;
  - compact NIST ACVP keygen, deterministic/randomized siggen, and sigver test
    fixtures with recorded provenance, exercised by unit and integration
    tests;
  - non-default `test-vectors` feature exposing deterministic seed/signing and
    fixed-hedged-randomness helpers for known-answer tests only. Do not enable
    it in production builds. The expanded-key decoder used for ACVP vectors is
    private test-only support, not a public secret-key import API.

The ML-KEM adapter provides KEM operations only, and the ML-DSA adapter
provides pure external ML-DSA-65 signature operations only. Neither provides
key derivation, hybrid combination, transcript binding, peer authentication,
trust/identity binding, pre-hash/external-mu signatures, key serialization or
storage, custody, or a communication protocol.

## Dependencies

`pqc-pqc` depends on `pqc-core` plus pinned third-party crates declared in the
workspace and recorded in `Cargo.lock`:

- `ml-kem = 0.3.3` (FIPS 203 ML-KEM, features `alloc`, `getrandom`, `hazmat`,
  `zeroize`);
- `ml-dsa = 0.1.3` (FIPS 204 ML-DSA, features `alloc`, `getrandom`,
  `zeroize`; no `pkcs8`);
- `zeroize = 1.9.2`.

Locked transitive crates include the security-patched `ctutils = 0.4.9`,
Whose Rust 1.87 requirement raised the workspace MSRV from 1.85 under
[ADR-0013](../../docs/adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md).
The ML-DSA integration did not change the MSRV
([ADR-0014](../../docs/adr/0014-ml-dsa-provider-integration.md)).
No third-party dependency may move into `pqc-core` or `pqc-engine`, and any
additional provider dependency requires an ADR and `cargo-deny` review.

## Planned scope

Further classical, hash/KDF, other post-quantum/parameter-set, and additional
signature-mode adapters, a possible provider-neutral rename/split
(`pqc-provider` or neutral contract plus class-specific adapters), and
operation-level trait design remain future work
([ADR-0009](../../docs/adr/0009-proposed-component-additions.md),
[ADR-0012](../../docs/adr/0012-ml-kem-provider-integration.md),
[ADR-0014](../../docs/adr/0014-ml-dsa-provider-integration.md)). Candidate
libraries and evaluation criteria are tracked in
[docs/references.md](../../docs/references.md).

## Status

Pre-alpha engineering work. The ML-KEM and ML-DSA adapters pass official NIST
ACVP conformance vectors and negative tests, but neither the adapters nor their
dependencies have been independently audited for side channels, zeroization,
or protocol security. Not production-ready and not a claim of quantum
resistance or security.
