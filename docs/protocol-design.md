# Protocol Design: Pre-Design Constraints

- **Status:** pre-design; no protocol is specified, selected, or implemented
- **Last reviewed:** 2027-01-01
- **Related:** [architecture.md](architecture.md),
  [threat-model.md](threat-model.md),
  [ADR-0004](adr/0004-defer-protocol-implementation.md),
  [ADR-0007](adr/0007-adaptive-cryptographic-orchestration-scope.md),
  [ADR-0008](adr/0008-temporal-coordination-as-public-input.md),
  [ADR-0012](adr/0012-ml-kem-provider-integration.md),
  [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
  [ADR-0015](adr/0015-classical-provider-integration.md),
  [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md)

## Purpose and status

The project brief requires documentation of protocol design. At this stage,
PQC has **no protocol design**. The current foundation implements metadata
selection, metadata state, deterministic temporal coordination, a
metadata-only single-request orchestration pipeline, a direct ML-KEM-768
provider adapter, a direct ML-DSA-65 signature adapter, and direct X25519 and
Ed25519 classical adapters; it has no protocol, session engine, or key custody.

Protocols are one component of a broader vision: adaptive cryptographic
orchestration across classical and post-quantum cryptography, with state and
key evolution, temporal coordination, algorithm agility and policy, session
lifecycle and compromise recovery, and simulation/benchmarking/adversarial
evaluation. A protocol specification must fit that architecture rather than
define it alone. This document records the constraints, questions, and review
gates that any future protocol proposal must satisfy before design or
implementation starts.

It is not a wire-format specification, a cryptographic construction, or a
selection of algorithms. Algorithm and paper names below are references for
evaluation, not endorsements or commitments.

## Why protocol implementation is deferred

Implementing an encryption or key-exchange protocol before the surrounding
work is done would create avoidable risk:

1. **Provider reality is incomplete.** Direct ML-KEM-768 and ML-DSA-65
   adapters are backed by pinned `ml-kem = 0.3.3` and `ml-dsa = 0.1.3`, and
   direct X25519 and Ed25519 adapters are backed by pinned
   `x25519-dalek = 3.0.0` and `ed25519-dalek = 3.0.0`
   ([ADR-0012](adr/0012-ml-kem-provider-integration.md),
   [ADR-0014](adr/0014-ml-dsa-provider-integration.md),
   [ADR-0015](adr/0015-classical-provider-integration.md)), but broader
   provider evaluation is incomplete: no classical symmetric/AEAD or hash/KDF
   adapter, reviewed hybrid combiner, or protocol provider set has been
   selected. X25519 + ML-KEM hybrid composition (for example X-Wing) is
   research/design only in
   [ADR-0016](adr/0016-x25519-ml-kem-hybrid-composition.md); no combiner or
   KDF is implemented. Raw X25519 shared secrets are not protocol keys without
   a reviewed derivation design. Operation boundaries depend on library APIs,
   error semantics, secret handling, and platform support.
2. **Threat model is initial.** Assets, trust boundaries, and failure modes for
   real deployments have not been reviewed by independent experts.
3. **Policy model is minimal.** The current `SecurityContext` and
   `PolicyPosture` vocabulary is enough to test selection, not to capture peer
   capabilities, protocol versioning, or regulatory constraints.
4. **Combiners and negotiation need care.** Hybrid constructions and
   downgrade-resistant negotiation are easy to specify subtly wrong. Published
   analyses of hybrid combiners continue to identify edge cases; no combiner
   should be chosen from a summary or a blog post.
5. **No key custody boundary exists.** A protocol that cannot safely own,
   use, and destroy secret material cannot be implemented responsibly here yet.
6. **Orchestration, session, and temporal models are not designed.** Plans,
   session lifecycles, compromise recovery, key evolution, and temporal
   coordination need reviewed designs (Phase 2, PB-207 to PB-210) so that
   protocol messages and state transitions bind cleanly to them.

[ADR-0004](adr/0004-defer-protocol-implementation.md) records the decision to
defer protocol implementation until explicit gates are met.

## Candidate protocol scopes (undecided)

A future proposal should choose a narrow first scope. Options include:

| Option | Description | Why it might be first | Main open problems |
| --- | --- | --- | --- |
| A. Key establishment only | Establish shared keying material between two parties using classical, PQC, or hybrid KEMs/key agreement | Addresses harvest-now-decrypt-later risk; smaller surface than full transport protocol | Peer authentication, transcript binding, negotiation, hybrid combiner, key derivation, key confirmation |
| B. Signature workflow only | Sign and verify messages or artifacts with PQC and optionally classical signatures | Simpler interaction model; relevant to firmware/software supply chains | Key formats, context/domain separation, pre-hashing rules, stateful vs stateless schemes, trust anchors |
| C. Envelope / hybrid KEM + AEAD | One-shot public-key encryption of a data key using a KEM and AEAD | Self-contained; does not require a handshake state machine | Recipient authentication, metadata binding, KEM failure handling, key derivation |
| D. Full authenticated key exchange | Mutual authentication and session keys | Closest to real transport protocols | Largest design and review surface; avoid duplicating existing standards |

Choosing a scope requires an ADR that states what the protocol is **not**
trying to replace (for example TLS 1.3, IKEv2, or CMS) and why a separate
design is justified.

## Required properties for any future protocol

These are review questions, not current guarantees. A proposal must address
each property explicitly.

### 1. Explicit versioning and domain separation

- Every message, transcript, key-derivation input, and signature input must be
  bound to a protocol name, version, role, and context.
- Version and algorithm identifiers must be authenticated, not merely parsed.
- Cross-protocol and cross-session reuse must be analyzed.

### 2. Downgrade resistance and no silent fallback

- If a policy requires post-quantum or hybrid protection, can an active attacker
  force a classical-only result? The answer must be no, and the mechanism must
  be documented and tested.
- Negotiation must not accept an unauthenticated or ambiguous suite choice.
- Failure to obtain an acceptable algorithm must fail closed with an explicit
  error, never silently select another class or deprecated option.
- The existing engine selection API is not a negotiation protocol and must not
  be presented as one.

### 3. Hybrid constructions

- If hybrid key establishment or signatures are in scope, the combination
  construction must come from a published, analyzed design (for example work
  discussed in [references.md](references.md)) and be reviewed against current
  cryptanalysis.
- The combiner must bind component ciphertexts, public keys, and context, and
  handle component failure without producing a usable key.
- Security claims must state which adversary models were analyzed and which
  were not. A hybrid construction does not automatically provide every
  property under every quantum adversary model.

### 4. Transcript binding and key derivation

- All relevant protocol messages, identities, algorithm identifiers, and
  versions must be bound into the key schedule.
- Key derivation must use established KDFs (for example those specified in
  NIST SP 800-56C and SP 800-108) and separate keys by purpose.
- Key confirmation, if used, must follow a reviewed construction and must not
  substitute for authentication.

### 5. Failure handling

- Decapsulation failure, invalid signatures, malformed encodings, and unexpected
  message ordering must produce explicit, non-secret-dependent errors.
- Error behavior must not create a padding-oracle-style distinguisher or
  downgrade signal.
- Partial success must never yield output keying material.

### 6. Authentication and identity

- The protocol must define how public keys are authenticated and how identity
  is bound to the session.
- It must not implicitly trust a peer-supplied algorithm identifier or key
  without validation.
- Unauthenticated modes, if ever supported, must be named and constrained so
  callers cannot mistake them for authenticated ones.

### 7. Key lifecycle integration

- Protocol operations must reference key records by identifier and validate
  that the record's status permits the operation.
- Retirement, compromise, and rotation must have defined effects on active
  sessions and stored keying material.
- Protocol code must never write secret material into `pqc-state` metadata
  records.

### 8. Testability and interoperability

- Known-answer test vectors must come from the relevant standard or an
  authoritative implementation.
- Negative tests must cover malformed inputs, wrong lengths, downgrade
  attempts, replayed messages, and component failures.
- Wire encodings should be canonical and unambiguous.
- Interoperability with at least one independent implementation should be
  demonstrated before any compatibility claim.

### 9. Implementation and side-channel considerations

- PQC must not implement primitives. All primitive operations must go through
  reviewed adapters over vetted libraries.
- Constant-time behavior for secret-dependent paths is a requirement on the
  adapter and protocol logic; it must be evaluated, not assumed.
- Secret zeroization and ownership must be part of the operation interface.

### 10. Agility and deprecation

- Algorithms must be replaceable without redesigning the entire protocol.
- Classical, post-quantum, and hybrid classes are peer concerns; no class is
  assumed to be the default outside explicit policy.
- Deprecated algorithms must be identifiable and rejectable by policy.
- Migrating away from a broken algorithm must have a documented path.
- Supporting a post-quantum or hybrid algorithm is not a claim of quantum
  resistance.

### 11. Orchestration, session, and temporal integration

- Protocol operations must bind to explicit orchestration plans and selected
  descriptors; an operation may not silently substitute a different algorithm,
  key, or step.
- Session state, rekey, expiry, close, and compromise/recovery transitions must
  use the accepted session lifecycle model and remain free of secret material
  in metadata.
- Time enters protocol logic only as explicit public scheduling input, never as
  entropy or as an unverified freshness oracle. Skew, rollback, and clock
  disagreement assumptions must be stated (ADR-0008).
- Protocol code lives in a reviewed component separate from policy, provider
  adapters, state storage, and custody.

## Open questions

1. **Scope:** Which candidate scope (A–D or another) is worth designing first,
   and what existing standard would it complement rather than replace?
2. **Negotiation model:** Is algorithm choice configured out-of-band, derived
   from a static policy, negotiated in-band, or a combination? How is downgrade
   prevented?
3. **Hybrid policy:** Is `PostQuantumRequired` alone the right target, or are
   hybrid constructions a distinct required mode? The engine models both
   postures but no protocol consumes them yet.
4. **Key agreement vs KEM:** Should the first key-establishment design use KEMs
   (FIPS 203, SP 800-227) only, or also classical Diffie-Hellman for hybrid
   constructions?
5. **Signatures:** Are PQC signatures (ML-DSA, SLH-DSA) needed in the first
   protocol, and if so how are stateful hash-based schemes handled?
6. **Symmetric suite:** Which AEAD, hash, and KDF standards are in scope?
7. **Key custody:** How are private keys generated, represented, stored, and
   destroyed? Is the caller responsible for custody in early versions?
8. **State:** Does the protocol require persistent session state, and if so
   which parts may live in `pqc-state` (metadata only) versus custody?
9. **Replay and rekeying:** What rekey, replay, and session-resumption rules are
   required, or are those out of scope?
10. **Assurance language:** What may the project claim after review? Which
    external audits or validations, if any, are prerequisites for a pilot?
11. **Versioning:** How are protocol versions and algorithm identifiers encoded
    and bound, and what is the migration policy for breaking changes?
12. **Orchestration binding:** Which parts of a protocol exchange are driven by
    orchestration plans versus protocol state, and how are mismatches rejected?
13. **Session and recovery:** Which session states, rekey triggers, expiry
    rules, and compromise/recovery transitions belong to the protocol, the
    proposed session layer, or the caller?
14. **Temporal assumptions:** Which time inputs affect protocol behavior, and
    how are skew, rollback, and cross-node disagreement handled without
    treating time as entropy or freshness proof?

## Explicit non-goals at this stage

- No wire format or message layout.
- No selected combiner, KDF, key schedule, or suite list.
- No pseudo-code that could be mistaken for a specification.
- No security proof or reduction.
- No claim that the engine's selection rules provide protocol security.

## Exit criteria before protocol implementation

At minimum, all of the following must exist before a protocol operation is
merged:

1. **Scope ADR** naming the problem, non-goals, and related standards.
2. **Protocol specification** with message encodings, state machine, error
   handling, versioning, and security considerations.
3. **Reviewed orchestration, session/recovery, temporal, and key-evolution
   designs** sufficient to define how protocol operations bind to plans,
   metadata, opaque custody handles, and explicit time inputs.
4. **Updated threat model** covering the new assets and trust boundaries.
5. **Provider evaluation and ADR** selecting vetted classical/PQC libraries
   and defining secret-handling and error interfaces.
6. **Test plan** including standard known-answer vectors, negative tests,
   downgrade tests, temporal/session/recovery cases, and fuzzing targets.
7. **Independent cryptographic/security review** of the design before treating
   it as suitable for any real deployment.
8. **Documentation** clearly stating what is and is not guaranteed, with no
   quantum-resistance or production-readiness claim.

Until these are met, the workspace remains a metadata, selection, and planning
foundation only; it does not implement protocols or cryptographic operations.
