# References

- **Status:** curated reading list for the pre-alpha foundation
- **Last reviewed:** 2026-12-30

This list is a starting point for design and evaluation. Links, versions, and
audit statuses change; verify them before relying on any entry. Inclusion is
not an adoption decision, endorsement, or claim about security.

## Standards and guidance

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

### Using and migrating cryptography

- **NIST SP 800-227**, *Recommendations for Key-Encapsulation Mechanisms*,
  September 2025. <https://doi.org/10.6028/NIST.SP.800-227>  
  Discusses KEM properties, implementation and deployment requirements, key
  confirmation, and guidance for combining post-quantum and classical keying
  material.
- **NIST IR 8547**, *Transition to Post-Quantum Cryptography Standards*, final,
  October 2026. <https://doi.org/10.6028/NIST.IR.8547>  
  Supersedes the November 2024 initial public draft. Describes NIST's federal
  transition timeline and deprecation plans; it is not a compliance claim for
  ACE.
- **NIST SP 800-57 Part 1 Rev. 5**, *Recommendation for Key Management: Part 1 –
  General*, May 2020. <https://doi.org/10.6028/NIST.SP.800-57pt1r5>
- **NIST SP 800-56C Rev. 2**, *Recommendation for Key-Derivation Methods in
  Key-Establishment Schemes*, August 2020.
  <https://doi.org/10.6028/NIST.SP.800-56Cr2>
- **NIST SP 800-108 Rev. 1**, *Recommendation for Key Derivation Using
  Pseudorandom Functions*, August 2022.
  <https://csrc.nist.gov/pubs/sp/800/108/r1/final>
- **NIST SP 800-131A Rev. 2**, *Transitioning the Use of Cryptographic
  Algorithms and Key Lengths*, March 2019.
  <https://doi.org/10.6028/NIST.SP.800-131Ar2>
- **NIST FIPS 186-5**, *Digital Signature Standard (DSS)*, February 2023.
  <https://doi.org/10.6028/NIST.FIPS.186-5>
- **NIST FIPS 140-3**, *Security Requirements for Cryptographic Modules*,
  March 2019. <https://doi.org/10.6028/NIST.FIPS.140-3>

### Protocol context

- **RFC 8446**, *The Transport Layer Security (TLS) Protocol Version 1.3*,
  August 2018. <https://www.rfc-editor.org/rfc/rfc8446>
- **RFC 9370**, *Multiple Key Exchanges in the Internet Key Exchange Protocol
  Version 2 (IKEv2)*, May 2023. <https://www.rfc-editor.org/rfc/rfc9370>
- **RFC 8784**, *Mixing Preshared Keys in IKEv2 for Post-quantum Security*,
  June 2020. <https://www.rfc-editor.org/rfc/rfc8784>

These standards are context for future protocol work. ACE does not implement,
replace, or claim conformance with them.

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

Hybrid-combiner research is still active, and published analyses have
identified subtle conditions and corrections for specific constructions. ACE
does not select or endorse a combiner. Any future choice must be justified by a
review of current literature and independent cryptographic review.

## Implementation ecosystems to evaluate (not adopted)

No third-party crate is currently a dependency. The ecosystems below are
candidates for Phase 1 evaluation under
[ADR-0003](adr/0003-no-custom-cryptography.md). Evaluate each on its own
merits and current state.

### Rust

- **RustCrypto** <https://github.com/RustCrypto>  
  Relevant repositories include KEMs <https://github.com/RustCrypto/KEMs> and
  signatures <https://github.com/RustCrypto/signatures>. Crates such as
  `ml-kem`, `ml-dsa`, and `slh-dsa` implement the FIPS standards, but crate
  READMEs and audit status must be checked at the pinned version: availability
  is not assurance.
- **libcrux** (Cryspen) <https://github.com/cryspen/libcrux>  
  Rust implementations with formal-verification work; scope, assumptions, and
  audit status need review.
- **`zeroize`**, **`subtle`**, and **`getrandom`** <https://crates.io/crates/zeroize>,
  <https://crates.io/crates/subtle>, <https://crates.io/crates/getrandom>  
  Common auxiliary crates for zeroization, constant-time helpers, and OS
  entropy. They are not adopted yet and must not be treated as a substitute for
  provider evaluation.

### C / bindings / alternative providers

- **Open Quantum Safe / liboqs** <https://openquantumsafe.org/>,
  <https://github.com/open-quantum-safe/liboqs>  
  C library and ecosystem of PQC implementations, with an OpenSSL provider
  (<https://github.com/open-quantum-safe/oqs-provider>). Build, FFI, and
  `unsafe` review would be required for Rust bindings.
- **AWS-LC** and **aws-lc-rs** <https://github.com/aws/aws-lc>,
  <https://github.com/aws/aws-lc-rs>  
  Maintained C cryptographic library and its Rust wrapper; validation scope
  and exact algorithm coverage need verification.
- **PQClean** <https://github.com/PQClean/PQClean>  
  Clean implementations of post-quantum schemes intended for research and
  integration; not a drop-in production dependency without evaluation.
- **OpenSSL** <https://github.com/openssl/openssl>  
  General-purpose cryptographic toolkit with recent post-quantum additions;
  provider coverage, version requirements, and validation scope need checking.

### Assurance references

- **NIST CMVP** <https://csrc.nist.gov/projects/cryptographic-module-validation-program>  
  Use to check whether a specific module/version holds a validation. ACE itself
  holds no validation, and using a validated dependency would not make ACE
  validated.

## Provider evaluation checklist

Before a library is adopted, document:

1. Maintenance activity, release cadence, and issue responsiveness.
2. Provenance, license, repository history, and release signing.
3. Independent audit status, scope, and findings; do not rely on marketing
   summaries.
4. Constant-time claims, `unsafe` usage, FFI surface, and soundness history.
5. Secret handling: zeroization, ownership, non-cloneable types, error leakage.
6. Algorithm coverage, parameter sets, and known-answer test availability.
7. Failure semantics: malformed input handling, implicit rejection, error types.
8. Platform support, MSRV, `no_std` or allocator requirements, build system.
9. Validation or certification scope, if any, and what it excludes.
10. Track record and process for security advisories.
