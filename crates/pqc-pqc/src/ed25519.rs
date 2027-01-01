//! Vetted Ed25519 provider adapter backed by the `dalek` `ed25519-dalek` crate.
//!
//! The adapter delegates RFC 8032 Ed25519 key generation, verifying-key
//! decoding, pure signing, and strict verification to `ed25519-dalek = 3.0.0`
//! and exposes validated public-key/signature types, opaque zeroizing signing
//! keys, and typed errors. PQC does not implement Ed25519 primitives, encodings,
//! or randomness here.
//!
//! This is a pre-alpha provider integration. It is not independently audited,
//! does not establish production readiness, and does not implement key storage,
//! identity authentication, pre-hash or context variants, or a communication
//! protocol.

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

/// Stable algorithm identifier declared by this adapter.
pub const ALGORITHM_ID: &str = "ed25519";

/// Stable provider identifier declared by this adapter.
pub const PROVIDER_ID: &str = "dalek-ed25519";

/// Verifying (public) key length in bytes for Ed25519.
pub const VERIFYING_KEY_LENGTH: usize = 32;

/// Signature length in bytes for Ed25519.
pub const SIGNATURE_LENGTH: usize = 64;

/// Signing-key seed length in bytes for Ed25519.
pub const SIGNING_KEY_SEED_LENGTH: usize = 32;

const SIGNATURE_OPERATIONS: ProviderOperations = ProviderOperations::none()
    .with(ProviderOperation::KeyGeneration)
    .with(ProviderOperation::VerifyingKeyImport)
    .with(ProviderOperation::VerifyingKeyExport)
    .with(ProviderOperation::Signing)
    .with(ProviderOperation::Verification);

/// Typed errors returned by the Ed25519 adapter.
///
/// Errors never contain secret key material, seeds, message contents, or
/// randomness values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Ed25519Error {
    /// A verifying key did not have the exact Ed25519 byte length.
    InvalidVerifyingKeyLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// A verifying key had the correct length but was not a valid compressed
    /// Edwards point encoding.
    InvalidVerifyingKeyEncoding,
    /// A signature did not have the exact Ed25519 byte length.
    InvalidSignatureLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// The strict verification algorithm rejected the signature.
    ///
    /// This includes a wrong signature, wrong message, wrong key, weak or
    /// small-order verifying key, small-order signature `R`, and non-canonical
    /// signature scalar `S`.
    InvalidSignature,
    /// The signing algorithm failed to produce a signature.
    SigningFailed,
    /// The system randomness source failed to supply bytes.
    RandomnessUnavailable,
    /// The provider declared itself unavailable and refused the operation.
    ProviderUnavailable,
}

impl fmt::Display for Ed25519Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVerifyingKeyLength { expected, actual } => write!(
                f,
                "invalid Ed25519 verifying key length: expected {expected} bytes, got {actual}"
            ),
            Self::InvalidVerifyingKeyEncoding => {
                f.write_str("invalid Ed25519 verifying key encoding")
            }
            Self::InvalidSignatureLength { expected, actual } => write!(
                f,
                "invalid Ed25519 signature length: expected {expected} bytes, got {actual}"
            ),
            Self::InvalidSignature => f.write_str("Ed25519 signature verification failed"),
            Self::SigningFailed => f.write_str("Ed25519 signature generation failed"),
            Self::RandomnessUnavailable => {
                f.write_str("system randomness is unavailable for Ed25519 operation")
            }
            Self::ProviderUnavailable => f.write_str("Ed25519 provider is unavailable"),
        }
    }
}

impl std::error::Error for Ed25519Error {}

/// A validated Ed25519 verifying (public) key.
///
/// Import checks the exact byte length and that the encoding decodes to a
/// compressed Edwards point. Small-order and other weak keys are rejected by
/// the strict verification algorithm during verification rather than by
/// import.
#[derive(Clone)]
pub struct Ed25519VerifyingKey {
    inner: VerifyingKey,
    bytes: [u8; VERIFYING_KEY_LENGTH],
}

impl Ed25519VerifyingKey {
    /// Validates and imports an Ed25519 verifying key from its 32-byte
    /// encoding.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::InvalidVerifyingKeyLength`] if `bytes` is not
    /// [`VERIFYING_KEY_LENGTH`] bytes, or
    /// [`Ed25519Error::InvalidVerifyingKeyEncoding`] if the bytes are not a
    /// valid compressed Edwards point encoding.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Ed25519Error> {
        let Ok(array) = <[u8; VERIFYING_KEY_LENGTH]>::try_from(bytes) else {
            return Err(Ed25519Error::InvalidVerifyingKeyLength {
                expected: VERIFYING_KEY_LENGTH,
                actual: bytes.len(),
            });
        };
        let inner = VerifyingKey::from_bytes(&array)
            .map_err(|_| Ed25519Error::InvalidVerifyingKeyEncoding)?;
        let mut canonical = [0u8; VERIFYING_KEY_LENGTH];
        canonical.copy_from_slice(inner.as_bytes());
        Ok(Self {
            inner,
            bytes: canonical,
        })
    }

    fn from_inner(inner: VerifyingKey) -> Self {
        Self {
            bytes: inner.to_bytes(),
            inner,
        }
    }

    /// Borrows the 32-byte encoding of this verifying key.
    pub const fn as_bytes(&self) -> &[u8; VERIFYING_KEY_LENGTH] {
        &self.bytes
    }

    /// Returns the 32-byte encoding of this verifying key.
    pub const fn to_bytes(&self) -> [u8; VERIFYING_KEY_LENGTH] {
        self.bytes
    }
}

impl PartialEq for Ed25519VerifyingKey {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for Ed25519VerifyingKey {}

impl std::hash::Hash for Ed25519VerifyingKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl fmt::Debug for Ed25519VerifyingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Ed25519VerifyingKey({VERIFYING_KEY_LENGTH} public bytes)"
        )
    }
}

/// A structurally validated Ed25519 signature.
///
/// The type enforces the exact RFC 8032 signature length (64 bytes). It does
/// not reject non-canonical scalar `S` or small-order `R` at import; strict
/// verification in [`Ed25519Provider::verify`] enforces canonical scalar and
/// non-small-order checks and is the authoritative validity check.
#[derive(Clone)]
pub struct Ed25519Signature {
    inner: Signature,
    bytes: [u8; SIGNATURE_LENGTH],
}

impl Ed25519Signature {
    /// Imports an Ed25519 signature after checking its exact length.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::InvalidSignatureLength`] if `bytes` is not
    /// [`SIGNATURE_LENGTH`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Ed25519Error> {
        let Ok(array) = <[u8; SIGNATURE_LENGTH]>::try_from(bytes) else {
            return Err(Ed25519Error::InvalidSignatureLength {
                expected: SIGNATURE_LENGTH,
                actual: bytes.len(),
            });
        };
        Ok(Self {
            inner: Signature::from_bytes(&array),
            bytes: array,
        })
    }

    fn from_inner(inner: Signature) -> Self {
        Self {
            bytes: inner.to_bytes(),
            inner,
        }
    }

    /// Borrows the 64-byte encoding of this signature.
    pub const fn as_bytes(&self) -> &[u8; SIGNATURE_LENGTH] {
        &self.bytes
    }

    /// Returns the 64-byte encoding of this signature.
    pub const fn to_bytes(&self) -> [u8; SIGNATURE_LENGTH] {
        self.bytes
    }
}

impl PartialEq for Ed25519Signature {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for Ed25519Signature {}

impl std::hash::Hash for Ed25519Signature {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl fmt::Debug for Ed25519Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ed25519Signature({SIGNATURE_LENGTH} public bytes)")
    }
}

/// An opaque Ed25519 signing (private) key.
///
/// The key is deliberately non-`Clone`, has redacted `Debug` output, and
/// exposes no seed or expanded-key serialization. The backing signing key is
/// zeroized on drop by the dependency's `zeroize` feature, and the wrapper
/// also implements the `ZeroizeOnDrop` marker.
pub struct Ed25519SigningKey {
    inner: SigningKey,
}

impl fmt::Debug for Ed25519SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ed25519SigningKey(<redacted>)")
    }
}

impl ZeroizeOnDrop for Ed25519SigningKey {}

/// A generated Ed25519 key pair.
///
/// The pair is non-`Clone` because it contains an opaque signing key. Its
/// `Debug` output redacts the signing key.
pub struct Ed25519KeyPair {
    signing_key: Ed25519SigningKey,
    verifying_key: Ed25519VerifyingKey,
}

impl Ed25519KeyPair {
    /// Borrows the public verifying key.
    pub const fn verifying_key(&self) -> &Ed25519VerifyingKey {
        &self.verifying_key
    }

    /// Borrows the private signing key.
    pub const fn signing_key(&self) -> &Ed25519SigningKey {
        &self.signing_key
    }

    /// Consumes the key pair and returns its secret and public parts.
    pub fn into_parts(self) -> (Ed25519SigningKey, Ed25519VerifyingKey) {
        (self.signing_key, self.verifying_key)
    }
}

impl fmt::Debug for Ed25519KeyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ed25519KeyPair")
            .field("signing_key", &self.signing_key)
            .field("verifying_key", &self.verifying_key)
            .finish()
    }
}

impl ZeroizeOnDrop for Ed25519KeyPair {}

/// Vetted Ed25519 provider adapter.
///
/// The adapter declares Ed25519 signature operations for algorithm
/// [`ALGORITHM_ID`] and delegates primitive execution to
/// `ed25519-dalek = 3.0.0`. Availability is explicit; an unavailable adapter
/// retains its declarations but fails every operation closed with
/// [`Ed25519Error::ProviderUnavailable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ed25519Provider {
    availability: ProviderAvailability,
    descriptors: [AlgorithmDescriptor; 1],
}

impl Ed25519Provider {
    /// Creates an available Ed25519 provider.
    pub fn new() -> Self {
        Self::with_availability(ProviderAvailability::Available)
    }

    /// Creates an unavailable Ed25519 provider whose operations all fail
    /// closed.
    pub fn unavailable() -> Self {
        Self::with_availability(ProviderAvailability::Unavailable)
    }

    /// Creates an Ed25519 provider with an explicit availability declaration.
    pub fn with_availability(availability: ProviderAvailability) -> Self {
        Self {
            availability,
            descriptors: [ed25519_descriptor()],
        }
    }

    /// Returns this provider's declared availability.
    pub const fn availability(&self) -> ProviderAvailability {
        self.availability
    }

    /// Returns the declared Ed25519 algorithm identifier.
    pub fn algorithm_id() -> AlgorithmId {
        AlgorithmId::new(ALGORITHM_ID).expect("the built-in Ed25519 algorithm identifier is valid")
    }

    fn ensure_available(&self) -> Result<(), Ed25519Error> {
        if self.availability.is_available() {
            Ok(())
        } else {
            Err(Ed25519Error::ProviderUnavailable)
        }
    }

    fn keypair_from_seed_bytes_inner(seed: &[u8; SIGNING_KEY_SEED_LENGTH]) -> Ed25519KeyPair {
        let signing_key = SigningKey::from_bytes(seed);
        let verifying_key = Ed25519VerifyingKey::from_inner(signing_key.verifying_key());
        Ed25519KeyPair {
            signing_key: Ed25519SigningKey { inner: signing_key },
            verifying_key,
        }
    }

    fn generate_keypair_with<F>(fill: F) -> Result<Ed25519KeyPair, Ed25519Error>
    where
        F: FnOnce(&mut [u8; SIGNING_KEY_SEED_LENGTH]) -> Result<(), getrandom::Error>,
    {
        let mut seed = [0u8; SIGNING_KEY_SEED_LENGTH];
        let result = fill(&mut seed);
        if result.is_err() {
            seed.zeroize();
            return Err(Ed25519Error::RandomnessUnavailable);
        }
        let keypair = Self::keypair_from_seed_bytes_inner(&seed);
        seed.zeroize();
        Ok(keypair)
    }

    /// Generates a fresh Ed25519 key pair using system randomness.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable, or
    /// [`Ed25519Error::RandomnessUnavailable`] if the system randomness source
    /// fails.
    pub fn generate_keypair(&self) -> Result<Ed25519KeyPair, Ed25519Error> {
        self.ensure_available()?;
        Self::generate_keypair_with(|bytes| getrandom::fill(bytes))
    }

    /// Validates and imports an Ed25519 verifying key.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable, or a
    /// verifying-key validation error from
    /// [`Ed25519VerifyingKey::from_bytes`].
    pub fn import_verifying_key(&self, bytes: &[u8]) -> Result<Ed25519VerifyingKey, Ed25519Error> {
        self.ensure_available()?;
        Ed25519VerifyingKey::from_bytes(bytes)
    }

    /// Exports the 32-byte encoding of an Ed25519 verifying key.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable.
    pub fn export_verifying_key(
        &self,
        key: &Ed25519VerifyingKey,
    ) -> Result<[u8; VERIFYING_KEY_LENGTH], Ed25519Error> {
        self.ensure_available()?;
        Ok(key.to_bytes())
    }

    /// Produces a pure Ed25519 signature over `message`.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable, or
    /// [`Ed25519Error::SigningFailed`] if the provider fails to produce a
    /// signature.
    pub fn sign(
        &self,
        key: &Ed25519SigningKey,
        message: &[u8],
    ) -> Result<Ed25519Signature, Ed25519Error> {
        self.ensure_available()?;
        let signature = key
            .inner
            .try_sign(message)
            .map_err(|_| Ed25519Error::SigningFailed)?;
        Ok(Ed25519Signature::from_inner(signature))
    }

    /// Validates and imports an Ed25519 signature.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable, or
    /// [`Ed25519Error::InvalidSignatureLength`] if `bytes` is not 64 bytes.
    pub fn import_signature(&self, bytes: &[u8]) -> Result<Ed25519Signature, Ed25519Error> {
        self.ensure_available()?;
        Ed25519Signature::from_bytes(bytes)
    }

    /// Verifies an Ed25519 signature over `message` using strict verification.
    ///
    /// Strict verification rejects small-order verifying keys and signature
    /// `R` values as well as non-canonical scalar `S` encodings in addition to
    /// checking the signature equation.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable, or
    /// [`Ed25519Error::InvalidSignature`] if the signature is not accepted for
    /// the key and message.
    pub fn verify(
        &self,
        key: &Ed25519VerifyingKey,
        message: &[u8],
        signature: &Ed25519Signature,
    ) -> Result<(), Ed25519Error> {
        self.ensure_available()?;
        key.inner
            .verify_strict(message, &signature.inner)
            .map_err(|_| Ed25519Error::InvalidSignature)
    }
}

impl Default for Ed25519Provider {
    fn default() -> Self {
        Self::new()
    }
}

impl Provider for Ed25519Provider {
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
            SIGNATURE_OPERATIONS
        } else {
            ProviderOperations::none()
        }
    }
}

fn ed25519_descriptor() -> AlgorithmDescriptor {
    AlgorithmDescriptor::new(
        Ed25519Provider::algorithm_id(),
        AlgorithmFamily::Signature,
        AlgorithmClass::Classical,
        None,
        AlgorithmStatus::Active,
    )
}

#[cfg(feature = "test-vectors")]
impl Ed25519Provider {
    /// Deterministically derives an Ed25519 key pair from caller-supplied
    /// 32-byte seed material.
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`Ed25519Error::ProviderUnavailable`] if unavailable.
    pub fn generate_keypair_from_seed(
        &self,
        seed: &[u8; SIGNING_KEY_SEED_LENGTH],
    ) -> Result<Ed25519KeyPair, Ed25519Error> {
        self.ensure_available()?;
        Ok(Self::keypair_from_seed_bytes_inner(seed))
    }
}

#[cfg(test)]
mod tests;
