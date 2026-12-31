# pqc-testkit

Deterministic test fixtures and fake providers for PQC crates.

## Contents

- `TestProvider`: an in-memory `Provider` backed by caller-supplied
  `AlgorithmDescriptor` values and optional declared availability. It is
  metadata-only and declares no operation capabilities.
- `descriptor`: a small fixture helper for building descriptors from literal
  data.
- Re-exported `ProviderAvailability` and `ProviderDescriptor` for building
  explicit provider fixtures.

The crate is intended to grow fixtures for temporal schedules, key evolution,
sessions, compromise/recovery scenarios, and adversarial tests as those
components are accepted.

This crate is for tests, examples, and simulations only. It is not a
cryptographic provider, declares no executable operations, and must not be used
in production paths.
