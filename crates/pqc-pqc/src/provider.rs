use pqc_core::{AlgorithmDescriptor, AlgorithmId};

/// Read-only catalog of algorithms declared by a provider adapter.
///
/// A provider adapter is the only place where PQC will eventually call into a
/// cryptographic library. In this initial foundation, a provider exposes only
/// metadata; no cryptographic operation is defined or performed.
///
/// Every descriptor is an unverified declaration made by the adapter. PQC does
/// not confirm that an algorithm exists, that parameters match a standard, or
/// that an implementation is correct, constant-time, or independently audited.
///
/// Implementations must not declare the same [`AlgorithmId`] more than once and
/// should return the same catalog for the lifetime of the value.
pub trait Provider: Send + Sync {
    /// Returns a stable, non-empty identifier for this provider adapter.
    fn provider_id(&self) -> &str;

    /// Returns every algorithm descriptor declared by this adapter.
    fn descriptors(&self) -> &[AlgorithmDescriptor];

    /// Returns the declared descriptor for `id`, if present.
    fn descriptor(&self, id: &AlgorithmId) -> Option<&AlgorithmDescriptor> {
        self.descriptors()
            .iter()
            .find(|descriptor| descriptor.id() == id)
    }
}
