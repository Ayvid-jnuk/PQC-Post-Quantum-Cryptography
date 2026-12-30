# ace-testkit

Deterministic test fixtures and fake providers for ACE crates.

## Contents

- `TestProvider`: an in-memory `Provider` backed by caller-supplied
  `AlgorithmDescriptor` values.
- `descriptor`: a small fixture helper for building descriptors from literal
  data.

This crate is for tests, examples, and simulations only. It is not a
cryptographic provider and must not be used in production paths.
