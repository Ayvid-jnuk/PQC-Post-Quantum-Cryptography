# ace-core

Dependency-free domain vocabulary for ACE: algorithm identifiers and metadata,
security context, policy postures, and validation errors.

## Responsibilities

- Canonical `AlgorithmId` values.
- Metadata types such as `AlgorithmDescriptor`, `AlgorithmFamily`,
  `AlgorithmClass`, `SecurityCategory`, and `AlgorithmStatus`.
- Caller-supplied `SecurityContext` values.
- `PolicyPosture` and its permitted algorithm classes.

## Non-responsibilities

- No cryptographic operations, protocol logic, I/O, randomness, clocks, or
  third-party dependencies.
- No verification that declared algorithm metadata is accurate.

## Status

Part of the pre-alpha engineering foundation. Not independently reviewed and
not production-ready. See the [root README](../../README.md) and
[architecture documentation](../../docs/architecture.md).
