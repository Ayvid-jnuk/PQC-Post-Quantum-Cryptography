# pqc-sdk

Public facade for PQC — Post-Quantum Cryptography.

The SDK re-exports the current domain model, deterministic policy selection
engine, temporal coordination types, provider boundary, and metadata state
types from the workspace crates. It adds no cryptographic operations and no
behavior of its own.

PQC's broader scope is adaptive cryptographic orchestration across classical
and post-quantum cryptography, with state and key evolution, temporal
coordination, algorithm agility and security policy, session lifecycle and
compromise recovery, and simulation/benchmarking/adversarial evaluation. As new
components are accepted, the SDK is intended to become the stable application
entry point over them; none of the proposed components exist today.

## Usage

Run the selection example:

```sh
cargo run -p pqc-sdk --example adaptive_selection --locked
```

Run the temporal adaptive orchestration example (includes a static baseline
without temporal coordination):

```sh
cargo run -p pqc-sdk --example temporal_orchestration --locked
```

Run the cryptographic orchestration pipeline and simulation examples:

```sh
cargo run -p pqc-sdk --example orchestration_pipeline --locked
cargo run -p pqc-sdk --example orchestration_simulation --locked
```

Or import the common surface:

```rust
use pqc_sdk::prelude::*;
```

## Stability

The API is pre-1.0 and may change between minor releases. The SDK is part of
the pre-alpha engineering foundation; it does not encrypt, sign, negotiate,
manage sessions, or protect data. Temporal evaluation is delegated to
`pqc-time` and operates only on explicitly supplied timestamps. See the
[root README](../../README.md).
