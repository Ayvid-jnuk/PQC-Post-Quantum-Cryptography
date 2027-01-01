# ADR-0016: X25519 + ML-KEM hybrid composition research and design boundary

- **Status:** Accepted (research and design only; no implementation
  authorized by this ADR)
- **Date:** 2027-01-01
- **Deciders:** PQC maintainers (Sprint 4 classical provider slice)
- **Related:** [ADR-0003](0003-no-custom-cryptography.md),
  [ADR-0004](0004-defer-protocol-implementation.md),
  [ADR-0007](0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0012](0012-ml-kem-provider-integration.md),
  [ADR-0014](0014-ml-dsa-provider-integration.md),
  [ADR-0015](0015-classical-provider-integration.md)

## Context

PQC now has direct, vetted adapters for X25519 key agreement and ML-KEM-768
key encapsulation, as well as ML-DSA-65 and Ed25519 signatures. A common
post-quantum migration question is how to combine a classical key-agreement
result with a post-quantum KEM result so that key establishment remains secure
if one component is later broken.

The project rules are strict:

- no custom cryptography, combiner, KDF, or key schedule
  ([ADR-0003](0003-no-custom-cryptography.md));
- no protocol implementation before the Phase 2 design gate
  ([ADR-0004](0004-defer-protocol-implementation.md));
- no invented or unverified construction, and no hybrid construction without
  published analysis and independent review; and
- no quantum-resistance claim from the mere presence of a post-quantum
  algorithm or a hybrid label.

This ADR records the research needed to decide whether a future hybrid
slice is justified. It deliberately does **not** implement a combiner, KDF,
wire format, or hybrid provider. Its purpose is to capture the evaluated
construction, its exact inputs and outputs, its stated analysis and
limitations, and the gates that must be satisfied before implementation.

## Research findings

### Candidate construction: X-Wing

The evaluated design is **X-Wing**, specified in the Internet-Draft
`draft-connolly-cfrg-xwing-kem-11` (dated 2026-09-23; Independent Submission
stream, Informational; "Submission Received", expires 2027-03-27). It is an
Internet-Draft, **not an RFC**, and its status and text must be re-checked
before any implementation. The construction combines X25519 and ML-KEM-768:

- **Seed/key generation:** a 32-byte seed is expanded to the X25519 and
  ML-KEM-768 key pairs using the draft's `DeriveKeyPair` construction, so
  X-Wing exposes a single 32-byte seed rather than independent component
  seeds.
- **Encapsulation key:** 1216 bytes: the ML-KEM-768 encapsulation key
  (1184 bytes) followed by the X25519 public key (32 bytes).
- **Ciphertext:** 1120 bytes: the ML-KEM-768 ciphertext (1088 bytes) followed
  by an ephemeral X25519 public key (32 bytes).
- **Shared secret:** 32 bytes, computed by the X-Wing combiner
  `SHA3-256(ss_M || ss_X || ct_X || pk_X || label)` where `ss_M` is the
  ML-KEM-768 shared secret, `ss_X` is the X25519 shared secret, `ct_X` is the
  X25519 ephemeral ciphertext public key, `pk_X` is the recipient's X25519
  public key, and `label` is the 6-byte constant `\.//^\`
  (hex `5c2e2f2f5e5c`). Ordering and fixed-length parsing are part of the
  construction and must be implemented exactly as specified.
- **Encapsulation/decapsulation failure:** component parsing and
  decapsulation failures must be handled as specified by the draft; an
  implementation must not return partial keying material or silently fall
  back to a single component.

The construction is analyzed in N. Barbosa, D. Connolly, J. Duarte,
A. Kaiser, P. Schwabe, B. Varner, and B. Westerbaan, *X-Wing: The Hybrid KEM
You've Been Looking For* (IACR Cryptology ePrint Archive Report 2024/039).
The paper's security arguments and the draft's binding and domain-separation
requirements must be reviewed against the current literature; this ADR does
not reproduce or certify a proof. In particular, a hybrid KEM is not an
authenticated key exchange: X-Wing does not authenticate peers, bind
identities, or specify a protocol transcript. Future protocol use would still
need reviewed authentication, transcript binding, domain separation, and key
derivation (for example in the spirit of NIST SP 800-56C / HPKE-style
analysis), with independent review.

### Why not compose directly with existing adapters in PQC code

The existing X25519 adapter returns a raw shared secret and the ML-KEM-768
adapter exposes its shared secret through explicit accessors. Concatenating,
hashing, or truncating those values in `pqc-engine`, `pqc-sdk`, or an example
would be an unreviewed custom combiner and violate ADR-0003. A future hybrid
slice would therefore need either:

- a vetted provider crate or reviewed library implementation of an accepted
  hybrid construction, with pinned version, license, advisory review, and
  known-answer tests; or
- a reviewed, independently analyzed adapter that implements the exact
  published construction and its tests, with the combiner's SHA-3 dependency
  and domain separation independently assessed.

`pqc-pqc` currently has no SHA-3/KDF provider dependency. X-Wing's combiner
uses SHA3-256, so any future implementation requires an explicit SHA-3
provider decision and dependency evaluation; using a different hash or label
would be a different, unreviewed construction. X-Wing also uses a
`DeriveKeyPair` expansion from a 32-byte seed that is not currently exposed by
the ML-KEM-768 or X25519 adapters; that expansion must itself be delegated to
a vetted implementation or reviewed specification, not reimplemented ad hoc.

### Alternatives researched but not selected

- **Concatenation KDF chosen ad hoc in PQC.** Rejected: custom construction
  and KDF, no published analysis, and ambiguous failure/binding semantics.
- **Independent X25519 and ML-KEM-768 keys with a simple hash of both
  shared secrets.** Rejected: omits ciphertext/public-key binding and is not
  the analyzed X-Wing construction.
- **Implementing X-Wing directly in `pqc-engine` or `pqc-sdk`.** Rejected:
  planning layers remain algorithm-agnostic metadata-only code; cryptographic
  construction belongs behind a reviewed `pqc-pqc` provider boundary.
- **Treating hybrid support as a claim of quantum resistance.** Rejected:
  hybrid constructions have explicit adversary-model and proof assumptions;
  no blanket claim is permitted.

## Decision

1. **Document, do not implement.** X-Wing is recorded as the candidate
   construction for a future X25519 + ML-KEM-768 hybrid slice, with the exact
   sizes, combiner input order, label, and status noted above. No combiner,
   KDF, hybrid provider, key-expansion API, hybrid descriptor, or protocol code
   is added in this sprint. `AlgorithmClass::Hybrid` remains metadata vocabulary
   only.
2. **Keep existing adapters unchanged.** `pqc-pqc::x25519` and
   `pqc-pqc::ml_kem` continue to expose their component operations only.
   Shared secrets remain opaque values for explicit callers; neither adapter
   claims hybrid capability or a finished key-establishment construction.
3. **Require gates before implementation.** A future implementation requires:
   - a scoped ADR (or amendment) approving a specific published construction
     and pinned vetted implementation, with license, advisory, MSRV, platform,
     and `unsafe`/FFI review;
   - a recorded SHA-3/KDF provider decision if the construction requires
     hashing or derivation not already delegated to a vetted library;
   - exact conformance vectors from the specification or an authoritative
     implementation with provenance, plus negative tests for malformed
     component lengths, non-contributory X25519 keys, decapsulation failures,
     binding/domain-separation changes, and seed expansion;
   - documented security assumptions, adversary models, and proof caveats from
     the literature, reviewed by someone outside the authoring group;
   - a protocol/usage design if the hybrid KEM would be consumed by a
     handshake, including authentication, transcript binding, key derivation,
     key confirmation, and downgrade analysis; and
   - updates to the threat model, invariants, architecture, and backlog.
4. **No production or security claim.** Research notes here are not an
   endorsement of X-Wing for any deployment, not an audit of the draft or
   paper, and not a claim of quantum resistance or production readiness.
   Draft status can change; re-check the current version before relying on
   this record.

## Consequences

### Positive

- The project has a concrete, cited design boundary for classical + PQC key
  establishment without crossing the no-custom-cryptography or
  defer-protocol rules.
- Reviewers can evaluate a specific construction and its required provider,
  hashing, test, and protocol gates rather than rediscovering the options.
- Existing component adapters remain small, honest, and independently usable.

### Negative / trade-offs

- No hybrid key establishment is available yet; callers must not combine raw
  component secrets themselves.
- The record may become stale as the Internet-Draft, paper, or provider
  ecosystem evolves; it requires re-validation before implementation.
- Implementing X-Wing later will add at least a SHA-3/KDF dependency and a
  new reviewed construction surface, increasing supply-chain and review
  obligations.

## Follow-up

- Track `draft-connolly-cfrg-xwing-kem` status and the ePrint 2024/039
  analysis; refresh this ADR if either changes materially.
- Evaluate vetted SHA-3/KDF provider candidates before approving X-Wing
  implementation.
- Decide whether the next slice should add a first classical symmetric/KDF
  provider (for example AEAD + HKDF/SHA-2) or whether to pursue reviewed
  hybrid integration after provider/protocol gates; see the Sprint 4 backlog
  recommendation.
- Keep protocol design and hybrid implementation behind the Phase 2 review
  gate ([protocol-design.md](../protocol-design.md)).
