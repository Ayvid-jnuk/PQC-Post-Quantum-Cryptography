use std::fmt;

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

/// A provider operation vocabulary entry.
///
/// Operations describe capability categories that a provider adapter may
/// declare for an algorithm. A declaration is metadata supplied by the adapter:
/// PQC does not independently verify that an implementation is correct,
/// constant-time, or present at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ProviderOperation {
    /// Generate an algorithm key pair using provider-managed randomness.
    KeyGeneration,
    /// Validate and import a serialized public key or encapsulation key.
    EncapsulationKeyImport,
    /// Export a validated public key or encapsulation key.
    EncapsulationKeyExport,
    /// Encapsulate a fresh shared secret to a public key, producing a
    /// ciphertext and the sender's shared secret.
    Encapsulation,
    /// Decapsulate a ciphertext with a private key to recover a shared secret.
    Decapsulation,
    /// Validate and import a serialized verifying (public) key.
    VerifyingKeyImport,
    /// Export a validated verifying (public) key.
    VerifyingKeyExport,
    /// Produce a signature over a message with a signing (private) key.
    Signing,
    /// Verify a signature over a message with a verifying (public) key.
    Verification,
    /// Validate and import a serialized key-agreement public key.
    KeyAgreementPublicKeyImport,
    /// Export a validated key-agreement public key.
    KeyAgreementPublicKeyExport,
    /// Derive a shared secret from a key-agreement private key and peer public key.
    SharedSecretDerivation,
}

impl ProviderOperation {
    /// Every operation in deterministic declaration order.
    pub const ALL: [Self; 12] = [
        Self::KeyGeneration,
        Self::EncapsulationKeyImport,
        Self::EncapsulationKeyExport,
        Self::Encapsulation,
        Self::Decapsulation,
        Self::VerifyingKeyImport,
        Self::VerifyingKeyExport,
        Self::Signing,
        Self::Verification,
        Self::KeyAgreementPublicKeyImport,
        Self::KeyAgreementPublicKeyExport,
        Self::SharedSecretDerivation,
    ];

    /// Returns the stable lowercase hyphenated label for this operation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::KeyGeneration => "key-generation",
            Self::EncapsulationKeyImport => "encapsulation-key-import",
            Self::EncapsulationKeyExport => "encapsulation-key-export",
            Self::Encapsulation => "encapsulation",
            Self::Decapsulation => "decapsulation",
            Self::VerifyingKeyImport => "verifying-key-import",
            Self::VerifyingKeyExport => "verifying-key-export",
            Self::Signing => "signing",
            Self::Verification => "verification",
            Self::KeyAgreementPublicKeyImport => "key-agreement-public-key-import",
            Self::KeyAgreementPublicKeyExport => "key-agreement-public-key-export",
            Self::SharedSecretDerivation => "shared-secret-derivation",
        }
    }

    const fn bit(self) -> u16 {
        match self {
            Self::KeyGeneration => 0b0_0000_0001,
            Self::EncapsulationKeyImport => 0b0_0000_0010,
            Self::EncapsulationKeyExport => 0b0_0000_0100,
            Self::Encapsulation => 0b0_0000_1000,
            Self::Decapsulation => 0b0_0001_0000,
            Self::VerifyingKeyImport => 0b0_0010_0000,
            Self::VerifyingKeyExport => 0b0_0100_0000,
            Self::Signing => 0b0_1000_0000,
            Self::Verification => 0b1_0000_0000,
            Self::KeyAgreementPublicKeyImport => 0b1_0000_0000_0000,
            Self::KeyAgreementPublicKeyExport => 0b10_0000_0000_0000,
            Self::SharedSecretDerivation => 0b100_0000_0000_0000,
        }
    }
}

impl fmt::Display for ProviderOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A set of declared [`ProviderOperation`] values.
///
/// Operation sets are declared metadata. An empty set means the adapter
/// declares no executable operations for the associated algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ProviderOperations(u16);

impl ProviderOperations {
    /// The empty operation set.
    pub const NONE: Self = Self(0);

    /// Returns the empty operation set.
    pub const fn none() -> Self {
        Self::NONE
    }

    /// Returns a set containing every known operation.
    pub const fn all() -> Self {
        let mut bits = 0;
        let mut index = 0;
        while index < ProviderOperation::ALL.len() {
            bits |= ProviderOperation::ALL[index].bit();
            index += 1;
        }
        Self(bits)
    }

    /// Returns a set containing only `operation`.
    pub const fn from_operation(operation: ProviderOperation) -> Self {
        Self(operation.bit())
    }

    /// Returns a copy of this set with `operation` included.
    #[must_use]
    pub const fn with(self, operation: ProviderOperation) -> Self {
        Self(self.0 | operation.bit())
    }

    /// Returns the union of two operation sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `true` if `operation` is included in this set.
    pub const fn contains(self, operation: ProviderOperation) -> bool {
        self.0 & operation.bit() == operation.bit()
    }

    /// Returns `true` if no operation is included.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Iterates included operations in deterministic declaration order.
    pub fn iter(self) -> impl Iterator<Item = ProviderOperation> {
        ProviderOperation::ALL
            .into_iter()
            .filter(move |operation| self.contains(*operation))
    }
}

impl fmt::Display for ProviderOperations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("none");
        }
        for (index, operation) in self.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            f.write_str(operation.as_str())?;
        }
        Ok(())
    }
}

/// Declared operation capabilities for one algorithm on one provider.
///
/// The entry associates an algorithm identifier with the operations the
/// provider adapter declares it can perform. It does not assert that a call
/// succeeds or that the implementation is secure.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlgorithmOperationCapabilities {
    algorithm: AlgorithmId,
    operations: ProviderOperations,
}

impl AlgorithmOperationCapabilities {
    /// Associates `operations` with `algorithm`.
    pub const fn new(algorithm: AlgorithmId, operations: ProviderOperations) -> Self {
        Self {
            algorithm,
            operations,
        }
    }

    /// Returns the algorithm identifier.
    pub const fn algorithm(&self) -> &AlgorithmId {
        &self.algorithm
    }

    /// Returns the declared operation set.
    pub const fn operations(&self) -> ProviderOperations {
        self.operations
    }
}

/// Explicit provider metadata discovered from a provider adapter or supplied
/// directly by a caller or simulator.
///
/// A provider descriptor contains only non-secret metadata: a provider
/// identifier, declared availability, declared algorithm descriptors, and
/// declared operation capabilities. It does not imply that the provider
/// implements an algorithm correctly or securely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderDescriptor {
    provider_id: String,
    availability: ProviderAvailability,
    descriptors: Vec<AlgorithmDescriptor>,
    operation_capabilities: Vec<AlgorithmOperationCapabilities>,
}

impl ProviderDescriptor {
    /// Creates an explicit provider descriptor from caller-supplied metadata.
    ///
    /// `new` starts with an empty operation-capability declaration for backward
    /// compatibility. Use [`Self::with_operation_capabilities`] or
    /// [`Self::with_algorithm_operations`] to attach declared operations.
    pub fn new(
        provider_id: impl Into<String>,
        availability: ProviderAvailability,
        descriptors: impl IntoIterator<Item = AlgorithmDescriptor>,
    ) -> Self {
        Self {
            provider_id: provider_id.into(),
            availability,
            descriptors: descriptors.into_iter().collect(),
            operation_capabilities: Vec::new(),
        }
    }

    /// Replaces the declared per-algorithm operation capabilities.
    #[must_use]
    pub fn with_operation_capabilities(
        mut self,
        capabilities: impl IntoIterator<Item = AlgorithmOperationCapabilities>,
    ) -> Self {
        self.operation_capabilities = capabilities.into_iter().collect();
        self
    }

    /// Sets the declared operations for `algorithm`, replacing any existing
    /// entry for the same algorithm.
    #[must_use]
    pub fn with_algorithm_operations(
        mut self,
        algorithm: AlgorithmId,
        operations: ProviderOperations,
    ) -> Self {
        if let Some(existing) = self
            .operation_capabilities
            .iter_mut()
            .find(|entry| entry.algorithm == algorithm)
        {
            existing.operations = operations;
        } else {
            self.operation_capabilities
                .push(AlgorithmOperationCapabilities::new(algorithm, operations));
        }
        self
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

    /// Returns the provider's declared per-algorithm operation capabilities.
    pub fn operation_capabilities(&self) -> &[AlgorithmOperationCapabilities] {
        &self.operation_capabilities
    }

    /// Returns the declared operations for `id`, or [`ProviderOperations::NONE`]
    /// when no capability entry exists.
    pub fn operations_for(&self, id: &AlgorithmId) -> ProviderOperations {
        self.operation_capabilities
            .iter()
            .find(|entry| entry.algorithm() == id)
            .map_or(
                ProviderOperations::NONE,
                AlgorithmOperationCapabilities::operations,
            )
    }

    /// Returns the declared descriptor for `id`, if present.
    pub fn descriptor(&self, id: &AlgorithmId) -> Option<&AlgorithmDescriptor> {
        self.descriptors
            .iter()
            .find(|descriptor| descriptor.id() == id)
    }
}

/// Read-only catalog of algorithms and declared operations provided by a
/// provider adapter.
///
/// A provider adapter is the only place where PQC calls into a cryptographic
/// library. The trait itself exposes only non-secret metadata; concrete
/// adapters may additionally expose typed cryptographic methods.
///
/// Every descriptor and operation capability is an unverified declaration made
/// by the adapter. PQC does not confirm that an algorithm exists, that
/// parameters match a standard, or that an implementation is correct,
/// constant-time, or independently audited.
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

    /// Returns the operations declared for `algorithm`.
    ///
    /// The default returns [`ProviderOperations::NONE`] so metadata-only
    /// providers and fixtures never claim executable operations.
    fn operation_capabilities(&self, _algorithm: &AlgorithmId) -> ProviderOperations {
        ProviderOperations::NONE
    }

    /// Returns an explicit snapshot descriptor for this provider.
    fn provider_descriptor(&self) -> ProviderDescriptor {
        let operation_capabilities = self.descriptors().iter().filter_map(|descriptor| {
            let operations = self.operation_capabilities(descriptor.id());
            (!operations.is_empty())
                .then(|| AlgorithmOperationCapabilities::new(descriptor.id().clone(), operations))
        });
        ProviderDescriptor::new(
            self.provider_id(),
            self.availability(),
            self.descriptors().iter().cloned(),
        )
        .with_operation_capabilities(operation_capabilities)
    }

    /// Returns the declared descriptor for `id`, if present.
    fn descriptor(&self, id: &AlgorithmId) -> Option<&AlgorithmDescriptor> {
        self.descriptors()
            .iter()
            .find(|descriptor| descriptor.id() == id)
    }
}
