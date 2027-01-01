//! Vetted X25519 provider adapter backed by the `dalek` `x25519-dalek` crate.
//!
//! The adapter delegates RFC 7748 X25519 key generation, public-key derivation,
//! and Diffie-Hellman shared-secret derivation to `x25519-dalek = 3.0.0` and
//! exposes validated public keys, opaque zeroizing secret material, and typed
//! errors. PQC does not implement field arithmetic, clamping, or a key
//! combiner here.
//!
//! This is a pre-alpha provider integration. It is not independently audited,
//! does not establish production readiness, and does not implement a key
//! derivation function, protocol transcript, or hybrid construction.

use std::fmt;

use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
};
use x25519_dalek::{PublicKey, SharedSecret, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

/// Stable algorithm identifier declared by this adapter.
pub const ALGORITHM_ID: &str = "x25519";

/// Stable provider identifier declared by this adapter.
pub const PROVIDER_ID: &str = "dalek-x25519";

/// Public-key length in bytes for X25519.
pub const PUBLIC_KEY_LENGTH: usize = 32;

/// Secret-key length in bytes for X25519.
pub const SECRET_KEY_LENGTH: usize = 32;

/// Shared-secret length in bytes for X25519.
pub const SHARED_SECRET_LENGTH: usize = 32;

const KEY_AGREEMENT_OPERATIONS: ProviderOperations = ProviderOperations::none()
    .with(ProviderOperation::KeyGeneration)
    .with(ProviderOperation::KeyAgreementPublicKeyImport)
    .with(ProviderOperation::KeyAgreementPublicKeyExport)
    .with(ProviderOperation::SharedSecretDerivation);

/// Typed errors returned by the X25519 adapter.
///
/// Errors never contain secret key material, shared secrets, or randomness
/// values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum X25519Error {
    /// A public key did not have the exact X25519 byte length.
    InvalidPublicKeyLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// The key agreement produced a non-contributory (all-zero) shared secret.
    ///
    /// This occurs when the peer public key is a low-order point. The adapter
    /// fails closed rather than exposing the predictable shared secret.
    NonContributorySharedSecret,
    /// The system randomness source failed to supply bytes.
    RandomnessUnavailable,
    /// The provider declared itself unavailable and refused the operation.
    ProviderUnavailable,
}

impl fmt::Display for X25519Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPublicKeyLength { expected, actual } => write!(
                f,
                "invalid X25519 public key length: expected {expected} bytes, got {actual}"
            ),
            Self::NonContributorySharedSecret => {
                f.write_str("X25519 key agreement produced a non-contributory shared secret")
            }
            Self::RandomnessUnavailable => {
                f.write_str("system randomness is unavailable for X25519 operation")
            }
            Self::ProviderUnavailable => f.write_str("X25519 provider is unavailable"),
        }
    }
}

impl std::error::Error for X25519Error {}

/// An X25519 public key.
///
/// Import accepts any byte string of exactly [`PUBLIC_KEY_LENGTH`] bytes, as
/// X25519 public keys are not validated beyond their encoding length at import.
/// Low-order or otherwise non-contributory peer keys are rejected fail-closed
/// during [`X25519Provider::derive_shared_secret`].
#[derive(Clone)]
pub struct X25519PublicKey {
    inner: PublicKey,
    bytes: [u8; PUBLIC_KEY_LENGTH],
}

impl X25519PublicKey {
    /// Validates and imports an X25519 public key from its 32-byte encoding.
    ///
    /// # Errors
    ///
    /// Returns [`X25519Error::InvalidPublicKeyLength`] if `bytes` is not
    /// [`PUBLIC_KEY_LENGTH`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, X25519Error> {
        let Ok(array) = <[u8; PUBLIC_KEY_LENGTH]>::try_from(bytes) else {
            return Err(X25519Error::InvalidPublicKeyLength {
                expected: PUBLIC_KEY_LENGTH,
                actual: bytes.len(),
            });
        };
        Ok(Self {
            inner: PublicKey::from(array),
            bytes: array,
        })
    }

    fn from_inner(inner: PublicKey) -> Self {
        Self {
            bytes: inner.to_bytes(),
            inner,
        }
    }

    /// Borrows the 32-byte encoding of this public key.
    pub const fn as_bytes(&self) -> &[u8; PUBLIC_KEY_LENGTH] {
        &self.bytes
    }

    /// Returns the 32-byte encoding of this public key.
    pub const fn to_bytes(&self) -> [u8; PUBLIC_KEY_LENGTH] {
        self.bytes
    }
}

impl PartialEq for X25519PublicKey {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for X25519PublicKey {}

impl std::hash::Hash for X25519PublicKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl fmt::Debug for X25519PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "X25519PublicKey({PUBLIC_KEY_LENGTH} public bytes)")
    }
}

/// An opaque X25519 secret key.
///
/// The key is deliberately non-`Clone`, has redacted `Debug` output, and
/// exposes no byte-serialization API. The backing `x25519-dalek` static secret
/// is zeroized on drop, and the wrapper also implements the `ZeroizeOnDrop`
/// marker.
pub struct X25519SecretKey {
    inner: StaticSecret,
}

impl fmt::Debug for X25519SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("X25519SecretKey(<redacted>)")
    }
}

impl ZeroizeOnDrop for X25519SecretKey {}

/// An opaque X25519 shared secret derived by key agreement.
///
/// The value is non-`Clone`, has redacted `Debug` output, zeroizes its bytes on
/// drop, and exposes the bytes only through the explicitly named
/// [`Self::expose_secret`] accessor. It is not a symmetric key and must be
/// passed through an appropriate key derivation function before use.
pub struct X25519SharedSecret {
    bytes: [u8; SHARED_SECRET_LENGTH],
}

impl X25519SharedSecret {
    fn from_bytes(bytes: [u8; SHARED_SECRET_LENGTH]) -> Self {
        Self { bytes }
    }

    /// Explicitly borrows the raw 32-byte shared secret.
    ///
    /// Callers are responsible for using this value only as input to an
    /// appropriate key derivation function and for avoiding accidental
    /// disclosure or logging.
    pub const fn expose_secret(&self) -> &[u8; SHARED_SECRET_LENGTH] {
        &self.bytes
    }
}

impl Drop for X25519SharedSecret {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl ZeroizeOnDrop for X25519SharedSecret {}

impl fmt::Debug for X25519SharedSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("X25519SharedSecret(<redacted>)")
    }
}

/// A generated X25519 key pair.
///
/// The pair is non-`Clone` because it contains an opaque secret key. Its
/// `Debug` output redacts the secret key.
pub struct X25519KeyPair {
    secret_key: X25519SecretKey,
    public_key: X25519PublicKey,
}

impl X25519KeyPair {
    /// Borrows the public key.
    pub const fn public_key(&self) -> &X25519PublicKey {
        &self.public_key
    }

    /// Borrows the private secret key.
    pub const fn secret_key(&self) -> &X25519SecretKey {
        &self.secret_key
    }

    /// Consumes the key pair and returns its secret and public parts.
    pub fn into_parts(self) -> (X25519SecretKey, X25519PublicKey) {
        (self.secret_key, self.public_key)
    }
}

impl fmt::Debug for X25519KeyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("X25519KeyPair")
            .field("secret_key", &self.secret_key)
            .field("public_key", &self.public_key)
            .finish()
    }
}

impl ZeroizeOnDrop for X25519KeyPair {}

/// Vetted X25519 provider adapter.
///
/// The adapter declares X25519 key-agreement operations for algorithm
/// [`ALGORITHM_ID`] and delegates primitive execution to `x25519-dalek = 3.0.0`.
/// Availability is explicit; an unavailable adapter retains its declarations
/// but fails every operation closed with [`X25519Error::ProviderUnavailable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct X25519Provider {
    availability: ProviderAvailability,
    descriptors: [AlgorithmDescriptor; 1],
}

impl X25519Provider {
    /// Creates an available X25519 provider.
    pub fn new() -> Self {
        Self::with_availability(ProviderAvailability::Available)
    }

    /// Creates an unavailable X25519 provider whose operations all fail closed.
    pub fn unavailable() -> Self {
        Self::with_availability(ProviderAvailability::Unavailable)
    }

    /// Creates an X25519 provider with an explicit availability declaration.
    pub fn with_availability(availability: ProviderAvailability) -> Self {
        Self {
            availability,
            descriptors: [x25519_descriptor()],
        }
    }

    /// Returns this provider's declared availability.
    pub const fn availability(&self) -> ProviderAvailability {
        self.availability
    }

    /// Returns the declared X25519 algorithm identifier.
    pub fn algorithm_id() -> AlgorithmId {
        AlgorithmId::new(ALGORITHM_ID).expect("the built-in X25519 algorithm identifier is valid")
    }

    fn ensure_available(&self) -> Result<(), X25519Error> {
        if self.availability.is_available() {
            Ok(())
        } else {
            Err(X25519Error::ProviderUnavailable)
        }
    }

    fn keypair_from_secret_bytes_inner(bytes: &[u8; SECRET_KEY_LENGTH]) -> X25519KeyPair {
        let secret = StaticSecret::from(*bytes);
        let public = PublicKey::from(&secret);
        X25519KeyPair {
            secret_key: X25519SecretKey { inner: secret },
            public_key: X25519PublicKey::from_inner(public),
        }
    }

    fn generate_keypair_with<F>(fill: F) -> Result<X25519KeyPair, X25519Error>
    where
        F: FnOnce(&mut [u8; SECRET_KEY_LENGTH]) -> Result<(), getrandom::Error>,
    {
        let mut bytes = [0u8; SECRET_KEY_LENGTH];
        let result = fill(&mut bytes);
        if result.is_err() {
            bytes.zeroize();
            return Err(X25519Error::RandomnessUnavailable);
        }
        let keypair = Self::keypair_from_secret_bytes_inner(&bytes);
        bytes.zeroize();
        Ok(keypair)
    }

    /// Generates a fresh X25519 key pair using system randomness.
    ///
    /// # Errors
    ///
    /// Returns [`X25519Error::ProviderUnavailable`] if unavailable, or
    /// [`X25519Error::RandomnessUnavailable`] if the system randomness source
    /// fails.
    pub fn generate_keypair(&self) -> Result<X25519KeyPair, X25519Error> {
        self.ensure_available()?;
        Self::generate_keypair_with(|bytes| getrandom::fill(bytes))
    }

    /// Validates and imports an X25519 public key.
    ///
    /// # Errors
    ///
    /// Returns [`X25519Error::ProviderUnavailable`] if unavailable, or
    /// [`X25519Error::InvalidPublicKeyLength`] if `bytes` is not 32 bytes.
    pub fn import_public_key(&self, bytes: &[u8]) -> Result<X25519PublicKey, X25519Error> {
        self.ensure_available()?;
        X25519PublicKey::from_bytes(bytes)
    }

    /// Exports the 32-byte encoding of an X25519 public key.
    ///
    /// # Errors
    ///
    /// Returns [`X25519Error::ProviderUnavailable`] if unavailable.
    pub fn export_public_key(
        &self,
        key: &X25519PublicKey,
    ) -> Result<[u8; PUBLIC_KEY_LENGTH], X25519Error> {
        self.ensure_available()?;
        Ok(key.to_bytes())
    }

    /// Derives an X25519 shared secret from a local secret key and a peer
    /// public key.
    ///
    /// The result is checked for contributory behaviour and rejected
    /// fail-closed with [`X25519Error::NonContributorySharedSecret`] when the
    /// derivation yields the all-zero value (for example, for a low-order peer
    /// key).
    ///
    /// # Errors
    ///
    /// Returns [`X25519Error::ProviderUnavailable`] if unavailable, or
    /// [`X25519Error::NonContributorySharedSecret`] if the derivation is not
    /// contributory.
    pub fn derive_shared_secret(
        &self,
        secret_key: &X25519SecretKey,
        peer_public_key: &X25519PublicKey,
    ) -> Result<X25519SharedSecret, X25519Error> {
        self.ensure_available()?;
        let shared: SharedSecret = secret_key.inner.diffie_hellman(&peer_public_key.inner);
        let mut bytes = shared.to_bytes();
        let all_zero = bytes.iter().fold(0u8, |acc, byte| acc | byte) == 0;
        if !shared.was_contributory() || all_zero {
            bytes.zeroize();
            return Err(X25519Error::NonContributorySharedSecret);
        }
        Ok(X25519SharedSecret::from_bytes(bytes))
    }
}

impl Default for X25519Provider {
    fn default() -> Self {
        Self::new()
    }
}

impl Provider for X25519Provider {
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
            KEY_AGREEMENT_OPERATIONS
        } else {
            ProviderOperations::none()
        }
    }
}

fn x25519_descriptor() -> AlgorithmDescriptor {
    AlgorithmDescriptor::new(
        X25519Provider::algorithm_id(),
        AlgorithmFamily::KeyAgreement,
        AlgorithmClass::Classical,
        None,
        AlgorithmStatus::Active,
    )
}

#[cfg(feature = "test-vectors")]
impl X25519Provider {
    /// Deterministically derives an X25519 key pair from caller-supplied
    /// 32-byte secret key material.
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`X25519Error::ProviderUnavailable`] if unavailable.
    pub fn keypair_from_secret_bytes(
        &self,
        bytes: &[u8; SECRET_KEY_LENGTH],
    ) -> Result<X25519KeyPair, X25519Error> {
        self.ensure_available()?;
        Ok(Self::keypair_from_secret_bytes_inner(bytes))
    }
}

#[cfg(test)]
mod tests;
