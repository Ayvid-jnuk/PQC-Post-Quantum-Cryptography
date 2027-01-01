# References

- **Status:** curated reading list for the pre-alpha foundation and broader
  adaptive-orchestration scope
- **Last reviewed:** 2027-01-01

This list is a starting point for design and evaluation across classical
cryptography, post-quantum cryptography, key management, temporal coordination,
and provider ecosystems. Links, versions, and audit statuses change; verify
them before relying on any entry. Inclusion is not an adoption decision,
endorsement, or claim about security.

Post-quantum cryptography is one major capability within the project's scope,
not the whole reference set. Classical symmetric/asymmetric algorithms, key
derivation, and key management are equally in scope.

## Standards and guidance

### Classical algorithms, modes, and key derivation

- **NIST FIPS 197-upd1**, *Advanced Encryption Standard (AES)*, November 2001;
  updated May 9, 2023. <https://doi.org/10.6028/NIST.FIPS.197-upd1>
- **NIST FIPS 180-4**, *Secure Hash Standard (SHS)*, August 2015.
  <https://doi.org/10.6028/NIST.FIPS.180-4>
- **NIST FIPS 202**, *SHA-3 Standard: Permutation-Based Hash and
  Extendable-Output Functions*, August 2015.
  <https://doi.org/10.6028/NIST.FIPS.202>
- **NIST SP 800-38D**, *Recommendation for Block Cipher Modes of Operation:
  Galois/Counter Mode (GCM) and GMAC*, November 2007.
  <https://doi.org/10.6028/NIST.SP.800-38D>
- **NIST SP 800-56A Rev. 3**, *Recommendation for Pair-Wise Key-Establishment
  Schemes Using Discrete Logarithm Cryptography*, April 2018.
  <https://doi.org/10.6028/NIST.SP.800-56Ar3>
- **NIST SP 800-56C Rev. 2**, *Recommendation for Key-Derivation Methods in
  Key-Establishment Schemes*, August 2020.
  <https://doi.org/10.6028/NIST.SP.800-56Cr2>
- **NIST SP 800-108 Rev. 1**, *Recommendation for Key Derivation Using
  Pseudorandom Functions*, August 2022.
  <https://csrc.nist.gov/pubs/sp/800/108/r1/final>
- **NIST SP 800-133 Rev. 2**, *Recommendation for Cryptographic Key
  Generation*, June 2020. <https://csrc.nist.gov/pubs/sp/800/133/r2/final>
- **NIST SP 800-90A Rev. 1**, *Recommendation for Random Number Generation
  Using Deterministic Random Bit Generators*, June 2015.
  <https://doi.org/10.6028/NIST.SP.800-90Ar1>
  Context only: PQC does not implement a DRBG or random number generator.
- **RFC 7748**, *Elliptic Curves for Security* (X25519 and X448), January 2016.
  <https://www.rfc-editor.org/rfc/rfc7748>
  X25519 Sections 5.2 and 6.1 vectors are transcribed under
  `crates/pqc-pqc/tests/vectors/` with provenance in
  [`PROVENANCE.md`](../crates/pqc-pqc/tests/vectors/PROVENANCE.md).
- **RFC 8032**, *Edwards-Curve Digital Signature Algorithm (EdDSA)*, January
  2017. <https://www.rfc-editor.org/rfc/rfc8032>
  Pure Ed25519 Section 7.1 vectors are transcribed under
  `crates/pqc-pqc/tests/vectors/` with provenance in
  [`PROVENANCE.md`](../crates/pqc-pqc/tests/vectors/PROVENANCE.md).

### Post-quantum algorithms

- **NIST FIPS 203**, *Module-Lattice-Based Key-Encapsulation Mechanism Standard*
  (ML-KEM), August 2024. <https://doi.org/10.6028/NIST.FIPS.203>
- **NIST FIPS 204**, *Module-Lattice-Based Digital Signature Standard* (ML-DSA),
  August 2024. <https://doi.org/10.6028/NIST.FIPS.204>
- **NIST FIPS 205**, *Stateless Hash-Based Digital Signature Standard*
  (SLH-DSA), August 2024. <https://doi.org/10.6028/NIST.FIPS.205>
- **NIST SP 800-208**, *Recommendation for Stateful Hash-Based Signature
  Schemes* (LMS/HSS and XMSS), October 2020.
  <https://doi.org/10.6028/NIST.SP.800-208>
- **NIST ACVP-Server** <https://github.com/usnistgov/ACVP-Server>
  ACVP test-vector source used for the compact ML-KEM-768 and ML-DSA-65
  fixtures. Exact commit, source-file hashes, transformations, and NIST notice
  are recorded in
  [`crates/pqc-pqc/tests/vectors/PROVENANCE.md`](../crates/pqc-pqc/tests/vectors/PROVENANCE.md).
  The same file records the RFC 7748 and RFC 8032 classical fixtures. Vector
  conformance is functional evidence for tested cases, not audit or
  production-readiness evidence.
- **`draft-connolly-cfrg-xwing-kem-11`**, *X-Wing: The Hybrid KEM You've Been
  Looking For* (Internet-Draft, Independent Submission stream, Informational,
  2026-09-23; expires 2027-03-27; not an RFC).
  Context only for the design-only research in
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md); re-check status
  and text before any implementation. No X-Wing construction is implemented.

### Using, managing, and migrating cryptography

- **NIST SP 800-227**, *Recommendations for Key-Encapsulation Mechanisms*,
  September 2025. <https://doi.org/10.6028/NIST.SP.800-227>
  Discusses KEM properties, implementation and deployment requirements, key
  confirmation, and guidance for combining post-quantum and classical keying
  material.
- **NIST IR 8547**, *Transition to Post-Quantum Cryptography Standards*, final,
  October 2026. <https://doi.org/10.6028/NIST.IR.8547>
  Supersedes the November 2024 initial public draft. Describes NIST's federal
  transition timeline and deprecation plans; it is not a compliance claim for
  PQC.
- **NIST SP 800-57 Part 1 Rev. 5**, *Recommendation for Key Management: Part 1 –
  General*, May 2020. <https://doi.org/10.6028/NIST.SP.800-57pt1r5>
  Includes cryptoperiods, key states, and lifecycle concepts relevant to key
  evolution and temporal coordination; PQC does not claim compliance.
- **NIST SP 800-131A Rev. 2**, *Transitioning the Use of Cryptographic
  Algorithms and Key Lengths*, March 2019.
  <https://doi.org/10.6028/NIST.SP.800-131Ar2>
- **NIST FIPS 186-5**, *Digital Signature Standard (DSS)*, February 2023.
  <https://doi.org/10.6028/NIST.FIPS.186-5>
- **NIST FIPS 140-3**, *Security Requirements for Cryptographic Modules*,
  March 2019. <https://doi.org/10.6028/NIST.FIPS.140-3>

### Protocol and session context

- **RFC 8446**, *The Transport Layer Security (TLS) Protocol Version 1.3*,
  August 2018. <https://www.rfc-editor.org/rfc/rfc8446>
- **RFC 9180**, *Hybrid Public Key Encryption (HPKE)*, February 2022.
  <https://www.rfc-editor.org/rfc/rfc9180>
- **RFC 9370**, *Multiple Key Exchanges in the Internet Key Exchange Protocol
  Version 2 (IKEv2)*, May 2023. <https://www.rfc-editor.org/rfc/rfc9370>
- **RFC 8784**, *Mixing Preshared Keys in IKEv2 for Post-quantum Security*,
  June 2020. <https://www.rfc-editor.org/rfc/rfc8784>

These standards are context for future protocol, orchestration, session, and
migration work. PQC does not implement, replace, or claim conformance with
them.

## Research and background

- M. Mosca, *Cybersecurity in an era with quantum computers: will we be ready?*
  IACR Cryptology ePrint Archive, Report 2015/1075, 2015.
  <https://eprint.iacr.org/2015/1075>
  Introduces the "x + y > z" framing for security shelf-life, migration time,
  and collapse time; relevant to retention-aware policy thinking.
- P. W. Shor, *Algorithms for quantum computation: discrete logarithms and
  factoring*, Proceedings 35th Annual Symposium on Foundations of Computer
  Science, 1994. <https://doi.org/10.1109/SFCS.1994.365700>
- L. K. Grover, *A fast quantum mechanical algorithm for database search*,
  Proceedings of the 28th Annual ACM Symposium on Theory of Computing, 1996.
  <https://doi.org/10.1145/237814.237866>
- F. Giacon, F. Heuer, and B. Poettering, *KEM Combiners*, PKC 2018.
  <https://eprint.iacr.org/2018/024>,
  <https://doi.org/10.1007/978-3-319-76578-5_7>
- N. Bindel, J. Brendel, M. Fischlin, B. Goncalves, and D. Stebila, *Hybrid Key
  Encapsulation Mechanisms and Authenticated Key Exchange*, PQCrypto 2019.
  <https://eprint.iacr.org/2018/903>,
  <https://doi.org/10.1007/978-3-030-25510-7_12>
- N. Barbosa, D. Connolly, J. Duarte, A. Kaiser, P. Schwabe, B. Varner, and
  B. Westerbaan, *X-Wing: The Hybrid KEM You've Been Looking For*, IACR
  Cryptology ePrint Archive, Report 2024/039, 2024.
  <https://eprint.iacr.org/2024/039>
  Cited in [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md) as
  research for a possible future classical + PQC hybrid slice; not adopted
  for implementation and not an assurance claim.

Hybrid-combiner research is still active, and published analyses have
identified subtle conditions and corrections for specific constructions. PQC
does not select or endorse a combiner. Any future choice must be justified by a
review of current literature and independent cryptographic review. Supporting
a post-quantum or hybrid algorithm is not a claim of quantum resistance.

## Implementation ecosystems

Third-party dependencies are currently confined to `pqc-pqc`: pinned
`ml-kem = 0.3.3`, `ml-dsa = 0.1.3`, `x25519-dalek = 3.0.0`,
`ed25519-dalek = 3.0.0`, `getrandom = 0.4.4`, and `zeroize = 1.9.2` (plus
their locked transitive crates), adopted for the ML-KEM-768, ML-DSA-65,
X25519, and Ed25519 adapters under
[ADR-0012](adr/0012-ml-kem-provider-integration.md),
[ADR-0014](adr/0014-ml-dsa-provider-integration.md), and
[ADR-0015](adr/0015-classical-provider-integration.md), with the transitive
advisory-driven MSRV decision recorded in
[ADR-0013](adr/0013-raise-msrv-to-1.87-for-ml-kem-dependencies.md). No other
crate is adopted, and no hybrid construction or KDF is implemented. The
ecosystems below remain candidates for broader Phase 1 evaluation
under [ADR-0003](adr/0003-no-custom-cryptography.md) and the scope in
[ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md). Evaluate
each on its own merits and current state, across both classical and
post-quantum categories; inclusion in this list is not adoption or endorsement.

### Rust

- **RustCrypto** <https://github.com/RustCrypto>
  Relevant repositories include AEADs <https://github.com/RustCrypto/AEADs>,
  hashes <https://github.com/RustCrypto/hashes>, KDFs
  <https://github.com/RustCrypto/KDFs>, signatures
  <https://github.com/RustCrypto/signatures>, elliptic curves
  <https://github.com/RustCrypto/elliptic-curves>, and KEMs
  <https://github.com/RustCrypto/KEMs>. Crates such as `aes-gcm`,
  `chacha20poly1305`, `sha2`, `hkdf`, `slh-dsa`, and other parameter sets/modes
  remain candidates for future work only. `ml-kem = 0.3.3` is adopted only
  through the `pqc-pqc::ml_kem` adapter
  ([ADR-0012](adr/0012-ml-kem-provider-integration.md)), and
  `ml-dsa = 0.1.3` is adopted only through the `pqc-pqc::ml_dsa` adapter for
  ML-DSA-65 pure external operations
  ([ADR-0014](adr/0014-ml-dsa-provider-integration.md)); crate READMEs,
  advisory history, and audit status must be checked at each pinned version.
- **dalek cryptography** <https://github.com/dalek-cryptography>
  Maintains pure-Rust `curve25519-dalek`, `x25519-dalek`, and `ed25519-dalek`.
  `x25519-dalek = 3.0.0` and `ed25519-dalek = 3.0.0` are adopted only through
  the `pqc-pqc::x25519` and `pqc-pqc::ed25519` adapters for X25519 key
  agreement and pure Ed25519 signatures under
  [ADR-0015](adr/0015-classical-provider-integration.md); their locked
  transitive crates (including `curve25519-dalek 5.1.1` and `ed25519 3.0.0`)
  remain subject to advisory and license review. Audit status and maintenance
  must be re-checked at each pinned version.
- **libcrux** (Cryspen) <https://github.com/cryspen/libcrux>
  Rust implementations with formal-verification work; scope, assumptions, and
  audit status need review.
- **ring** <https://github.com/briansmith/ring>
  Classical cryptographic library with limited algorithm coverage and
  platform-specific assembly; maintenance and audit scope need checking.
- **`zeroize`**, **`subtle`**, and **`getrandom`**
  <https://crates.io/crates/zeroize>, <https://crates.io/crates/subtle>,
  <https://crates.io/crates/getrandom>
  Common auxiliary crates for zeroization, constant-time helpers, and OS
  entropy. `zeroize = 1.9.2` is a direct dependency of `pqc-pqc` under
  ADR-0012/ADR-0014, and `getrandom = 0.4.4` is a direct dependency in
  `pqc-pqc` under ADR-0015 for fallible OS randomness; `subtle` is currently
  only transitive through the dalek providers and is not a direct dependency.
  None is a substitute for provider evaluation or permission to implement
  custom cryptography.

### C / bindings / alternative providers

- **Open Quantum Safe / liboqs** <https://openquantumsafe.org/>,
  <https://github.com/open-quantum-safe/liboqs>
  C library and ecosystem of PQC implementations, with an OpenSSL provider
  (<https://github.com/open-quantum-safe/oqs-provider>). Build, FFI, and
  `unsafe` review would be required for Rust bindings.
- **AWS-LC** and **aws-lc-rs** <https://github.com/aws/aws-lc>,
  <https://github.com/aws/aws-lc-rs>
  Maintained C cryptographic library and its Rust wrapper covering classical
  and some post-quantum algorithms; validation scope and exact algorithm
  coverage need verification.
- **PQClean** <https://github.com/PQClean/PQClean>
  Clean implementations of post-quantum schemes intended for research and
  integration; not a drop-in production dependency without evaluation.
- **OpenSSL** <https://github.com/openssl/openssl>
  General-purpose cryptographic toolkit with classical algorithms and recent
  post-quantum additions; provider coverage, version requirements, and
  validation scope need checking.

### Assurance references

- **NIST CMVP** <https://csrc.nist.gov/projects/cryptographic-module-validation-program>
  Use to check whether a specific module/version holds a validation. PQC itself
  holds no validation, and using a validated dependency would not make PQC
  validated.

## Provider evaluation checklist

Before a library is adopted, document:

1. Maintenance activity, release cadence, and issue responsiveness.
2. Provenance, license, repository history, and release signing.
3. Independent audit status, scope, and findings; do not rely on marketing
   summaries.
4. Constant-time claims, `unsafe` usage, FFI surface, and soundness history.
5. Secret handling: zeroization, ownership, non-cloneable types, error leakage.
6. Algorithm coverage across classical, symmetric, KDF, and post-quantum
   categories; available parameter sets and known-answer test availability.
7. Failure semantics: malformed input handling, implicit rejection, error types.
8. Randomness handling: source, failure behavior, and whether time or other
   public inputs can influence generation; review how the provider treats
   nonces and IVs.
9. Platform support, MSRV, `no_std` or allocator requirements, and build system.
10. Validation or certification scope, if any, and what it excludes.
11. Track record and process for security advisories.

Provider evaluation answers what libraries are acceptable. It does not remove
the need for reviewed adapters, conformance tests, orchestration and session
designs, or independent review.
