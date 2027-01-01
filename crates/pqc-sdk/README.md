# pqc-sdk

Public facade for PQC — Post-Quantum Cryptography.

The SDK re-exports the current domain model, deterministic policy selection
engine, temporal coordination types, provider boundary and operation-capability
vocabulary, metadata state types, and the `pqc-pqc::ml_kem` and
`pqc-pqc::ml_dsa` adapters from the workspace crates. It adds no logic or
behavior of its own. The engine and simulator remain metadata planning layers;
the ML-KEM-768 and ML-DSA-65 adapters can be invoked directly through the
facade.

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

Run the ML-KEM-768 provider adapter and capability-distinction example:

```sh
cargo run -p pqc-sdk --example ml_kem_provider --locked
```

Run the ML-DSA-65 signature provider adapter example:

```sh
cargo run -p pqc-sdk --example ml_dsa_provider --locked
```

Or import the common surface:

```rust
use pqc_sdk::prelude::*;
```

## Stability

The API is pre-1.0 and may change between minor releases. The SDK is part of
the pre-alpha engineering foundation; it does not implement primitives,
encryption protocols, peer authentication, key custody, sessions, or data
protection. The ML-KEM-768 and ML-DSA-65 adapters are pre-alpha, unaudited
provider integrations for direct KEM operations and pure external ML-DSA-65
signature operations only; no protocol or authentication claim follows from
them. Temporal evaluation is delegated to `pqc-time` and operates only on
explicitly supplied timestamps. See the [root README](../../README.md),
[ADR-0012](../../docs/adr/0012-ml-kem-provider-integration.md), and
[ADR-0014](../../docs/adr/0014-ml-dsa-provider-integration.md).
