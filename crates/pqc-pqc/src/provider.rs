use pqc_core::{AlgorithmDescriptor, AlgorithmId};

/// Declared runtime availability of a provider adapter.
///
/// Availability is an explicit declaration supplied by the caller or adapter.
/// It is not probed by PQC and does not imply that any operation would succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ProviderAvailability {
    /// The provider declares that its catalog is available for planning.
    Available,
    /// The provider declares that it is unavailable; none of its algorithms
    /// may be selected.
    Unavailable,
}

impl ProviderAvailability {
    /// Returns `true` only for [`Self::Available`].
    pub const fn is_available(self) -> bool {
        matches!(self, Self::Available)
    }
}

/// Explicit provider metadata discovered from a provider adapter or supplied
/// directly by a caller or simulator.
///
/// A provider descriptor contains only non-secret metadata: a provider
/// identifier, declared availability, and declared algorithm descriptors. It
/// does not imply that the provider implements an algorithm correctly or
/// securely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderDescriptor {
    provider_id: String,
    availability: ProviderAvailability,
    descriptors: Vec<AlgorithmDescriptor>,
}

impl ProviderDescriptor {
    /// Creates an explicit provider descriptor from caller-supplied metadata.
    pub fn new(
        provider_id: impl Into<String>,
        availability: ProviderAvailability,
        descriptors: impl IntoIterator<Item = AlgorithmDescriptor>,
    ) -> Self {
        Self {
            provider_id: provider_id.into(),
            availability,
            descriptors: descriptors.into_iter().collect(),
        }
    }

    /// Returns the provider identifier.
    pub fn provider_id(&self) -> &str {
        &self.provider_id
    }

    /// Returns the provider's declared availability.
    pub const fn availability(&self) -> ProviderAvailability {
        self.availability
    }

    /// Returns the provider's declared algorithm descriptors.
    pub fn descriptors(&self) -> &[AlgorithmDescriptor] {
        &self.descriptors
    }

    /// Returns the declared descriptor for `id`, if present.
    pub fn descriptor(&self, id: &AlgorithmId) -> Option<&AlgorithmDescriptor> {
        self.descriptors
            .iter()
            .find(|descriptor| descriptor.id() == id)
    }
}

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

    /// Returns the provider's declared availability.
    ///
    /// The default is [`ProviderAvailability::Available`] so existing
    /// metadata-only fixtures remain available unless they explicitly declare
    /// otherwise.
    fn availability(&self) -> ProviderAvailability {
        ProviderAvailability::Available
    }

    /// Returns an explicit snapshot descriptor for this provider.
    fn provider_descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor::new(
            self.provider_id(),
            self.availability(),
            self.descriptors().iter().cloned(),
        )
    }

    /// Returns the declared descriptor for `id`, if present.
    fn descriptor(&self, id: &AlgorithmId) -> Option<&AlgorithmDescriptor> {
        self.descriptors()
            .iter()
            .find(|descriptor| descriptor.id() == id)
    }
}
