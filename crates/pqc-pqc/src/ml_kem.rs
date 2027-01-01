//! Vetted ML-KEM-768 provider adapter backed by the `RustCrypto` `ml-kem` crate.
//!
//! The adapter delegates every FIPS 203 primitive operation to
//! `ml-kem = 0.3.3` and exposes only validated public-key/ciphertext types,
//! opaque zeroizing secret types, and typed errors. PQC does not implement
//! ML-KEM primitives, key combiners, or seed/key encodings here.
//!
//! This is a pre-alpha provider integration. It is not independently audited,
//! does not establish production readiness, and does not implement key
//! storage, identity authentication, or a communication protocol.

use std::fmt;

use ml_kem::{
    Decapsulate, DecapsulationKey768, EncapsulationKey768, Generate, KeyExport, MlKem768,
    TryKeyInit,
};
use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    SecurityCategory,
};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

/// Stable algorithm identifier declared by this adapter.
pub const ALGORITHM_ID: &str = "ml-kem-768";

/// Stable provider identifier declared by this adapter.
pub const PROVIDER_ID: &str = "rustcrypto-ml-kem-768";

/// Encapsulation (public) key length in bytes for ML-KEM-768.
pub const ENCAPSULATION_KEY_LENGTH: usize = 1184;

/// Ciphertext length in bytes for ML-KEM-768.
pub const CIPHERTEXT_LENGTH: usize = 1088;

/// Shared secret length in bytes for ML-KEM-768.
pub const SHARED_SECRET_LENGTH: usize = 32;

/// Decapsulation-key seed length in bytes for ML-KEM-768.
pub const DECAPSULATION_KEY_SEED_LENGTH: usize = 64;

/// Typed errors returned by the ML-KEM-768 adapter.
///
/// Errors never contain secret key material, shared secrets, ciphertext
/// contents, or randomness values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MlKem768Error {
    /// An encapsulation key did not have the exact ML-KEM-768 byte length.
    InvalidEncapsulationKeyLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// An encapsulation key had the correct length but failed FIPS 203
    /// encoding validation.
    InvalidEncapsulationKeyEncoding,
    /// A ciphertext did not have the exact ML-KEM-768 byte length.
    InvalidCiphertextLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// The system randomness source failed to supply bytes.
    RandomnessUnavailable,
    /// The provider declared itself unavailable and refused the operation.
    ProviderUnavailable,
}

impl fmt::Display for MlKem768Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEncapsulationKeyLength { expected, actual } => write!(
                f,
                "invalid ML-KEM-768 encapsulation key length: expected {expected} bytes, got {actual}"
            ),
            Self::InvalidEncapsulationKeyEncoding => {
                f.write_str("invalid ML-KEM-768 encapsulation key encoding")
            }
            Self::InvalidCiphertextLength { expected, actual } => write!(
                f,
                "invalid ML-KEM-768 ciphertext length: expected {expected} bytes, got {actual}"
            ),
            Self::RandomnessUnavailable => {
                f.write_str("system randomness is unavailable for ML-KEM-768 operation")
            }
            Self::ProviderUnavailable => f.write_str("ML-KEM-768 provider is unavailable"),
        }
    }
}

impl std::error::Error for MlKem768Error {}

/// A validated ML-KEM-768 encapsulation (public) key.
///
/// Values are created through FIPS 203 encoding validation and can be exported
/// without exposing secret material.
#[derive(Clone)]
pub struct MlKem768EncapsulationKey {
    inner: EncapsulationKey768,
    bytes: [u8; ENCAPSULATION_KEY_LENGTH],
}

impl MlKem768EncapsulationKey {
    /// Validates and imports an ML-KEM-768 encapsulation key from its FIPS 203
    /// byte encoding.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::InvalidEncapsulationKeyLength`] if `bytes` is
    /// not [`ENCAPSULATION_KEY_LENGTH`] bytes, or
    /// [`MlKem768Error::InvalidEncapsulationKeyEncoding`] if the encoded key
    /// fails FIPS 203 validation.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MlKem768Error> {
        if bytes.len() != ENCAPSULATION_KEY_LENGTH {
            return Err(MlKem768Error::InvalidEncapsulationKeyLength {
                expected: ENCAPSULATION_KEY_LENGTH,
                actual: bytes.len(),
            });
        }
        let inner = EncapsulationKey768::new_from_slice(bytes)
            .map_err(|_| MlKem768Error::InvalidEncapsulationKeyEncoding)?;
        let mut encoded = [0u8; ENCAPSULATION_KEY_LENGTH];
        let exported = inner.to_bytes();
        encoded.copy_from_slice(exported.as_slice());
        Ok(Self {
            inner,
            bytes: encoded,
        })
    }

    fn from_inner(inner: EncapsulationKey768) -> Self {
        let mut bytes = [0u8; ENCAPSULATION_KEY_LENGTH];
        let exported = inner.to_bytes();
        bytes.copy_from_slice(exported.as_slice());
        Self { inner, bytes }
    }

    /// Borrows the canonical FIPS 203 encoding of this encapsulation key.
    pub const fn as_bytes(&self) -> &[u8; ENCAPSULATION_KEY_LENGTH] {
        &self.bytes
    }

    /// Returns the canonical FIPS 203 encoding of this encapsulation key.
    pub const fn to_bytes(&self) -> [u8; ENCAPSULATION_KEY_LENGTH] {
        self.bytes
    }
}

impl PartialEq for MlKem768EncapsulationKey {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for MlKem768EncapsulationKey {}

impl fmt::Debug for MlKem768EncapsulationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MlKem768EncapsulationKey({ENCAPSULATION_KEY_LENGTH} public bytes)"
        )
    }
}

/// A validated ML-KEM-768 ciphertext.
///
/// The type enforces the exact FIPS 203 ciphertext length. A ciphertext with a
/// valid length that was modified in transit is handled by ML-KEM's implicit
/// rejection during decapsulation rather than rejected at import.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct MlKem768Ciphertext {
    bytes: [u8; CIPHERTEXT_LENGTH],
}

impl MlKem768Ciphertext {
    /// Imports a ciphertext after validating its exact ML-KEM-768 length.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::InvalidCiphertextLength`] if `bytes` is not
    /// [`CIPHERTEXT_LENGTH`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MlKem768Error> {
        if bytes.len() != CIPHERTEXT_LENGTH {
            return Err(MlKem768Error::InvalidCiphertextLength {
                expected: CIPHERTEXT_LENGTH,
                actual: bytes.len(),
            });
        }
        let mut encoded = [0u8; CIPHERTEXT_LENGTH];
        encoded.copy_from_slice(bytes);
        Ok(Self { bytes: encoded })
    }

    /// Borrows the encoded ciphertext bytes.
    pub const fn as_bytes(&self) -> &[u8; CIPHERTEXT_LENGTH] {
        &self.bytes
    }

    /// Returns the encoded ciphertext bytes.
    pub const fn to_bytes(&self) -> [u8; CIPHERTEXT_LENGTH] {
        self.bytes
    }
}

impl fmt::Debug for MlKem768Ciphertext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MlKem768Ciphertext({CIPHERTEXT_LENGTH} public bytes)")
    }
}

/// An opaque ML-KEM-768 decapsulation (private) key.
///
/// The key is deliberately non-`Clone`, has redacted `Debug` output, and
/// exposes no seed or expanded-key serialization. The backing `ml-kem`
/// decapsulation key is zeroized on drop by the dependency's `zeroize`
/// feature.
pub struct MlKem768DecapsulationKey {
    inner: DecapsulationKey768,
}

impl fmt::Debug for MlKem768DecapsulationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlKem768DecapsulationKey(<redacted>)")
    }
}

impl ZeroizeOnDrop for MlKem768DecapsulationKey {}

/// An opaque ML-KEM-768 shared secret.
///
/// The value is deliberately non-`Clone`, has redacted `Debug` output, and
/// zeroizes its bytes on drop. Callers must retrieve bytes explicitly with
/// [`Self::expose_secret`] and must not log, persist, or reuse them
/// inappropriately.
pub struct MlKem768SharedSecret {
    bytes: [u8; SHARED_SECRET_LENGTH],
}

impl MlKem768SharedSecret {
    /// Exposes the raw shared-secret bytes to the caller.
    pub const fn expose_secret(&self) -> &[u8; SHARED_SECRET_LENGTH] {
        &self.bytes
    }
}

impl fmt::Debug for MlKem768SharedSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlKem768SharedSecret(<redacted>)")
    }
}

impl Drop for MlKem768SharedSecret {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl ZeroizeOnDrop for MlKem768SharedSecret {}

/// A generated ML-KEM-768 key pair.
///
/// The pair is non-`Clone` because it contains an opaque decapsulation key.
/// Its `Debug` output redacts the secret key.
pub struct MlKem768KeyPair {
    decapsulation_key: MlKem768DecapsulationKey,
    encapsulation_key: MlKem768EncapsulationKey,
}

impl MlKem768KeyPair {
    /// Borrows the public encapsulation key.
    pub const fn encapsulation_key(&self) -> &MlKem768EncapsulationKey {
        &self.encapsulation_key
    }

    /// Borrows the private decapsulation key.
    pub const fn decapsulation_key(&self) -> &MlKem768DecapsulationKey {
        &self.decapsulation_key
    }

    /// Consumes the key pair and returns its secret and public parts.
    pub fn into_parts(self) -> (MlKem768DecapsulationKey, MlKem768EncapsulationKey) {
        (self.decapsulation_key, self.encapsulation_key)
    }
}

impl fmt::Debug for MlKem768KeyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MlKem768KeyPair")
            .field("decapsulation_key", &self.decapsulation_key)
            .field("encapsulation_key", &self.encapsulation_key)
            .finish()
    }
}

impl ZeroizeOnDrop for MlKem768KeyPair {}

/// The result of an ML-KEM-768 encapsulation operation.
///
/// Contains the public ciphertext and the sender-side shared secret. The
/// shared secret is redacted from `Debug` output and zeroized on drop.
pub struct MlKem768Encapsulation {
    ciphertext: MlKem768Ciphertext,
    shared_secret: MlKem768SharedSecret,
}

impl MlKem768Encapsulation {
    /// Borrows the ciphertext to transmit to the decapsulator.
    pub const fn ciphertext(&self) -> &MlKem768Ciphertext {
        &self.ciphertext
    }

    /// Borrows the sender-side shared secret.
    pub const fn shared_secret(&self) -> &MlKem768SharedSecret {
        &self.shared_secret
    }

    /// Consumes the result and returns the ciphertext and shared secret.
    pub fn into_parts(self) -> (MlKem768Ciphertext, MlKem768SharedSecret) {
        (self.ciphertext, self.shared_secret)
    }
}

impl fmt::Debug for MlKem768Encapsulation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MlKem768Encapsulation")
            .field("ciphertext", &self.ciphertext)
            .field("shared_secret", &self.shared_secret)
            .finish()
    }
}

impl ZeroizeOnDrop for MlKem768Encapsulation {}

const KEM_OPERATIONS: ProviderOperations = ProviderOperations::none()
    .with(ProviderOperation::KeyGeneration)
    .with(ProviderOperation::EncapsulationKeyImport)
    .with(ProviderOperation::EncapsulationKeyExport)
    .with(ProviderOperation::Encapsulation)
    .with(ProviderOperation::Decapsulation);

/// Vetted ML-KEM-768 provider adapter.
///
/// The adapter declares all five ML-KEM-768 operations for algorithm
/// [`ALGORITHM_ID`] and delegates primitive execution to `ml-kem = 0.3.3`.
/// Availability is explicit; an unavailable adapter retains its declarations
/// but fails every operation closed with [`MlKem768Error::ProviderUnavailable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MlKem768Provider {
    availability: ProviderAvailability,
    descriptors: [AlgorithmDescriptor; 1],
}

impl MlKem768Provider {
    /// Creates an available ML-KEM-768 provider.
    pub fn new() -> Self {
        Self::with_availability(ProviderAvailability::Available)
    }

    /// Creates an unavailable ML-KEM-768 provider whose operations all fail
    /// closed.
    pub fn unavailable() -> Self {
        Self::with_availability(ProviderAvailability::Unavailable)
    }

    /// Creates an ML-KEM-768 provider with an explicit availability
    /// declaration.
    pub fn with_availability(availability: ProviderAvailability) -> Self {
        Self {
            availability,
            descriptors: [ml_kem_768_descriptor()],
        }
    }

    /// Returns this provider's declared availability.
    pub const fn availability(&self) -> ProviderAvailability {
        self.availability
    }

    /// Returns the declared ML-KEM-768 algorithm identifier.
    pub fn algorithm_id() -> AlgorithmId {
        AlgorithmId::new(ALGORITHM_ID)
            .expect("the built-in ML-KEM-768 algorithm identifier is valid")
    }

    fn ensure_available(&self) -> Result<(), MlKem768Error> {
        if self.availability.is_available() {
            Ok(())
        } else {
            Err(MlKem768Error::ProviderUnavailable)
        }
    }

    /// Generates a fresh ML-KEM-768 key pair using system randomness.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable, or
    /// [`MlKem768Error::RandomnessUnavailable`] if the system randomness source
    /// fails.
    pub fn generate_keypair(&self) -> Result<MlKem768KeyPair, MlKem768Error> {
        self.ensure_available()?;
        let decapsulation_key = DecapsulationKey768::try_generate()
            .map_err(|_| MlKem768Error::RandomnessUnavailable)?;
        let encapsulation_key =
            MlKem768EncapsulationKey::from_inner(decapsulation_key.encapsulation_key().clone());
        Ok(MlKem768KeyPair {
            decapsulation_key: MlKem768DecapsulationKey {
                inner: decapsulation_key,
            },
            encapsulation_key,
        })
    }

    /// Validates and imports an ML-KEM-768 encapsulation key.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable, or an
    /// encapsulation-key validation error from
    /// [`MlKem768EncapsulationKey::from_bytes`].
    pub fn import_encapsulation_key(
        &self,
        bytes: &[u8],
    ) -> Result<MlKem768EncapsulationKey, MlKem768Error> {
        self.ensure_available()?;
        MlKem768EncapsulationKey::from_bytes(bytes)
    }

    /// Exports the canonical FIPS 203 encoding of an encapsulation key.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable.
    pub fn export_encapsulation_key(
        &self,
        key: &MlKem768EncapsulationKey,
    ) -> Result<[u8; ENCAPSULATION_KEY_LENGTH], MlKem768Error> {
        self.ensure_available()?;
        Ok(key.to_bytes())
    }

    /// Encapsulates a fresh shared secret to a validated encapsulation key.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable, or
    /// [`MlKem768Error::RandomnessUnavailable`] if the system randomness source
    /// fails.
    pub fn encapsulate(
        &self,
        key: &MlKem768EncapsulationKey,
    ) -> Result<MlKem768Encapsulation, MlKem768Error> {
        self.ensure_available()?;
        let mut randomness =
            ml_kem::B32::try_generate().map_err(|_| MlKem768Error::RandomnessUnavailable)?;
        let (ciphertext, shared) = key.inner.encapsulate_deterministic(&randomness);
        randomness.as_mut_slice().zeroize();
        let encapsulation = encapsulation_from_parts(&ciphertext, shared);
        Ok(encapsulation)
    }

    /// Decapsulates a ciphertext with a decapsulation key.
    ///
    /// A valid-length ciphertext that does not match the key is not rejected;
    /// per FIPS 203 implicit rejection, this returns a deterministic
    /// pseudorandom shared secret that will not match the sender's secret.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable.
    pub fn decapsulate(
        &self,
        key: &MlKem768DecapsulationKey,
        ciphertext: &MlKem768Ciphertext,
    ) -> Result<MlKem768SharedSecret, MlKem768Error> {
        self.ensure_available()?;
        let mut encoded = ml_kem::Ciphertext::<MlKem768>::default();
        encoded.copy_from_slice(ciphertext.as_bytes());
        let mut shared = key.inner.decapsulate(&encoded);
        let mut bytes = [0u8; SHARED_SECRET_LENGTH];
        bytes.copy_from_slice(shared.as_slice());
        shared.as_mut_slice().zeroize();
        Ok(MlKem768SharedSecret { bytes })
    }

    #[cfg(any(test, feature = "test-vectors"))]
    fn keypair_from_seed_bytes(
        &self,
        seed: &[u8; DECAPSULATION_KEY_SEED_LENGTH],
    ) -> Result<MlKem768KeyPair, MlKem768Error> {
        self.ensure_available()?;
        let mut seed_array = ml_kem::Seed::default();
        seed_array.copy_from_slice(seed);
        let decapsulation_key = DecapsulationKey768::from_seed(seed_array);
        seed_array.zeroize();
        let encapsulation_key =
            MlKem768EncapsulationKey::from_inner(decapsulation_key.encapsulation_key().clone());
        Ok(MlKem768KeyPair {
            decapsulation_key: MlKem768DecapsulationKey {
                inner: decapsulation_key,
            },
            encapsulation_key,
        })
    }

    #[cfg(any(test, feature = "test-vectors"))]
    fn encapsulate_deterministic_bytes(
        &self,
        key: &MlKem768EncapsulationKey,
        m: &[u8; SHARED_SECRET_LENGTH],
    ) -> Result<MlKem768Encapsulation, MlKem768Error> {
        self.ensure_available()?;
        let mut randomness = ml_kem::B32::default();
        randomness.copy_from_slice(m);
        let (ciphertext, shared) = key.inner.encapsulate_deterministic(&randomness);
        randomness.as_mut_slice().zeroize();
        Ok(encapsulation_from_parts(&ciphertext, shared))
    }
}

impl Default for MlKem768Provider {
    fn default() -> Self {
        Self::new()
    }
}

impl Provider for MlKem768Provider {
    fn provider_id(&self) -> &str {
        PROVIDER_ID
    }

    fn descriptors(&self) -> &[AlgorithmDescriptor] {
        &self.descriptors
    }

    fn availability(&self) -> ProviderAvailability {
        self.availability
    }

    fn operation_capabilities(&self, algorithm: &AlgorithmId) -> ProviderOperations {
        if algorithm.as_str() == ALGORITHM_ID {
            KEM_OPERATIONS
        } else {
            ProviderOperations::none()
        }
    }
}

fn ml_kem_768_descriptor() -> AlgorithmDescriptor {
    AlgorithmDescriptor::new(
        MlKem768Provider::algorithm_id(),
        AlgorithmFamily::KeyEncapsulation,
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
        AlgorithmStatus::Active,
    )
}

fn encapsulation_from_parts(
    ciphertext: &ml_kem::Ciphertext<MlKem768>,
    mut shared: ml_kem::kem::SharedKey<MlKem768>,
) -> MlKem768Encapsulation {
    let mut ciphertext_bytes = [0u8; CIPHERTEXT_LENGTH];
    ciphertext_bytes.copy_from_slice(ciphertext.as_slice());
    let mut shared_bytes = [0u8; SHARED_SECRET_LENGTH];
    shared_bytes.copy_from_slice(shared.as_slice());
    shared.as_mut_slice().zeroize();
    MlKem768Encapsulation {
        ciphertext: MlKem768Ciphertext {
            bytes: ciphertext_bytes,
        },
        shared_secret: MlKem768SharedSecret {
            bytes: shared_bytes,
        },
    }
}

#[cfg(feature = "test-vectors")]
impl MlKem768Provider {
    /// Deterministically derives an ML-KEM-768 key pair from a 64-byte FIPS 203
    /// seed (`d || z`).
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable.
    pub fn generate_keypair_from_seed(
        &self,
        seed: &[u8; DECAPSULATION_KEY_SEED_LENGTH],
    ) -> Result<MlKem768KeyPair, MlKem768Error> {
        self.keypair_from_seed_bytes(seed)
    }

    /// Deterministically encapsulates with caller-supplied 32-byte randomness
    /// `m`.
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`MlKem768Error::ProviderUnavailable`] if unavailable.
    pub fn encapsulate_deterministic(
        &self,
        key: &MlKem768EncapsulationKey,
        m: &[u8; SHARED_SECRET_LENGTH],
    ) -> Result<MlKem768Encapsulation, MlKem768Error> {
        self.encapsulate_deterministic_bytes(key, m)
    }
}

#[cfg(test)]
mod tests;
