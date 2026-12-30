# ace-pqc

Provider boundary between ACE and vetted cryptographic libraries.

## Current scope

The initial foundation exposes only the `Provider` catalog trait. It declares
algorithm metadata and contains **no cryptographic primitives and no protocol
operations**.

Operation-level traits and adapters will be added only after:

1. Provider candidates are evaluated under the dependency policy.
2. A protocol design has been reviewed and accepted through an ADR.
3. Test vectors, failure semantics, and secret-handling requirements are
   defined.

Candidate libraries and selection criteria are tracked in
[docs/references.md](../../docs/references.md) and
[docs/adr/0003-no-custom-cryptography.md](../../docs/adr/0003-no-custom-cryptography.md).
Listing a library is not an endorsement or adoption decision.

## Status

Pre-alpha engineering foundation. Not audited and not production-ready.
