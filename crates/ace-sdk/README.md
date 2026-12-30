# ace-sdk

Public facade for the Adaptive Cryptographic Engine (ACE).

The SDK re-exports the domain model, deterministic policy selection engine,
provider boundary, and metadata state types from the workspace crates. It adds
no cryptographic operations and no behavior of its own.

## Usage

Run the selection example:

```sh
cargo run -p ace-sdk --example adaptive_selection
```

Or import the common surface:

```rust
use ace_sdk::prelude::*;
```

## Stability

The API is pre-1.0 and may change between minor releases. The SDK is part of
the pre-alpha engineering foundation; it does not encrypt, sign, negotiate, or
protect data. See the [root README](../../README.md).
