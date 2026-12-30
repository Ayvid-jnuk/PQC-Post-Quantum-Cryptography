# ace-sdk

Public facade for the Adaptive Cryptographic Engine (ACE).

The SDK re-exports the current domain model, deterministic policy selection
engine, provider boundary, and metadata state types from the workspace crates.
It adds no cryptographic operations and no behavior of its own.

ACE's broader scope is adaptive cryptographic orchestration across classical
and post-quantum cryptography, with state and key evolution, temporal
coordination, algorithm agility and security policy, session lifecycle and
compromise recovery, and simulation/benchmarking/adversarial evaluation. As new
components are accepted, the SDK is intended to become the stable application
entry point over them; none of the proposed components exist today.

## Usage

Run the selection example:

```sh
cargo run -p ace-sdk --example adaptive_selection --locked
```

Or import the common surface:

```rust
use ace_sdk::prelude::*;
```

## Stability

The API is pre-1.0 and may change between minor releases. The SDK is part of
the pre-alpha engineering foundation; it does not encrypt, sign, negotiate,
evaluate schedules, manage sessions, or protect data. See the
[root README](../../README.md).
