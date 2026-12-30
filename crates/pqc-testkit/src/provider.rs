use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    SecurityCategory,
};
use pqc_pqc::{Provider, ProviderAvailability};

/// Default identifier used by [`TestProvider::new`].
pub const DEFAULT_PROVIDER_ID: &str = "pqc-testkit";

/// A deterministic, in-memory [`Provider`] backed by caller-supplied fixtures.
///
/// This provider is for tests and examples only. It does not validate catalog
/// uniqueness or cryptographic claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestProvider {
    provider_id: String,
    availability: ProviderAvailability,
    descriptors: Vec<AlgorithmDescriptor>,
}

impl TestProvider {
    /// Creates an available test provider with the default identifier.
    pub fn new(descriptors: impl IntoIterator<Item = AlgorithmDescriptor>) -> Self {
        Self {
            provider_id: DEFAULT_PROVIDER_ID.to_owned(),
            availability: ProviderAvailability::Available,
            descriptors: descriptors.into_iter().collect(),
        }
    }

    /// Creates an unavailable test provider with the default identifier.
    pub fn unavailable(descriptors: impl IntoIterator<Item = AlgorithmDescriptor>) -> Self {
        Self::new(descriptors).with_availability(ProviderAvailability::Unavailable)
    }

    /// Creates an available test provider with an explicit identifier.
    pub fn with_id(
        provider_id: impl Into<String>,
        descriptors: impl IntoIterator<Item = AlgorithmDescriptor>,
    ) -> Self {
        Self {
            provider_id: provider_id.into(),
            availability: ProviderAvailability::Available,
            descriptors: descriptors.into_iter().collect(),
        }
    }

    /// Creates a test provider with an explicit identifier and availability.
    pub fn with_id_and_availability(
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

    /// Sets the declared availability of this fixture provider.
    #[must_use]
    pub const fn with_availability(mut self, availability: ProviderAvailability) -> Self {
        self.availability = availability;
        self
    }
}

impl Provider for TestProvider {
    fn provider_id(&self) -> &str {
        &self.provider_id
    }

    fn descriptors(&self) -> &[AlgorithmDescriptor] {
        &self.descriptors
    }

    fn availability(&self) -> ProviderAvailability {
        self.availability
    }
}

/// Builds an [`AlgorithmDescriptor`] fixture from individual fields.
///
/// # Panics
///
/// Panics if `id` is not a valid canonical algorithm identifier. This helper is
/// intended for tests and examples with literal fixture data.
pub fn descriptor(
    id: &str,
    family: AlgorithmFamily,
    class: AlgorithmClass,
    category: Option<SecurityCategory>,
    status: AlgorithmStatus,
) -> AlgorithmDescriptor {
    let id = AlgorithmId::new(id)
        .expect("fixture algorithm identifier must be a canonical lowercase slug");
    AlgorithmDescriptor::new(id, family, class, category, status)
}
