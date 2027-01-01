//! Vetted ML-DSA-65 provider adapter backed by the `RustCrypto` `ml-dsa` crate.
//!
//! The adapter delegates FIPS 204 ML-DSA-65 key generation, pure external
//! signing, and pure external verification to `ml-dsa = 0.1.3` and exposes
//! only validated public-key/signature types, opaque zeroizing signing-key
//! types, and typed errors. PQC does not implement ML-DSA primitives, encodings,
//! or randomness here.
//!
//! This is a pre-alpha provider integration. It is not independently audited,
//! does not establish production readiness, and does not implement key storage,
//! identity authentication, pre-hash or external-mu interfaces, or a
//! communication protocol.

use std::fmt;

#[cfg(any(test, feature = "test-vectors"))]
use ml_dsa::Seed;
use ml_dsa::common::getrandom::SysRng;
use ml_dsa::common::rand_core::{TryCryptoRng, TryRng};
use ml_dsa::{
    EncodedVerifyingKey, ExpandedSigningKey, Generate, Keypair, MlDsa65, Signature, SigningKey,
    VerifyingKey,
};
use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    SecurityCategory,
};
use zeroize::ZeroizeOnDrop;

use crate::{Provider, ProviderAvailability, ProviderOperation, ProviderOperations};

/// Stable algorithm identifier declared by this adapter.
pub const ALGORITHM_ID: &str = "ml-dsa-65";

/// Stable provider identifier declared by this adapter.
pub const PROVIDER_ID: &str = "rustcrypto-ml-dsa-65";

/// Verifying (public) key length in bytes for ML-DSA-65.
pub const VERIFYING_KEY_LENGTH: usize = 1952;

/// Signature length in bytes for ML-DSA-65.
pub const SIGNATURE_LENGTH: usize = 3309;

/// Signing-key seed length in bytes for ML-DSA-65.
pub const SIGNING_KEY_SEED_LENGTH: usize = 32;

/// Maximum context-string length in bytes for FIPS 204 ML-DSA.
pub const MAX_CONTEXT_LENGTH: usize = 255;

const SIGNATURE_OPERATIONS: ProviderOperations = ProviderOperations::none()
    .with(ProviderOperation::KeyGeneration)
    .with(ProviderOperation::VerifyingKeyImport)
    .with(ProviderOperation::VerifyingKeyExport)
    .with(ProviderOperation::Signing)
    .with(ProviderOperation::Verification);

/// Typed errors returned by the ML-DSA-65 adapter.
///
/// Errors never contain secret key material, seed values, message contents, or
/// randomness values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MlDsa65Error {
    /// A verifying key did not have the exact ML-DSA-65 byte length.
    InvalidVerifyingKeyLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// A signature did not have the exact ML-DSA-65 byte length.
    InvalidSignatureLength {
        /// Required byte length.
        expected: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// A signature had the correct length but failed FIPS 204 signature
    /// decoding validation.
    InvalidSignatureEncoding,
    /// A context string exceeded the FIPS 204 limit of 255 bytes.
    InvalidContextLength {
        /// Maximum accepted byte length.
        maximum: usize,
        /// Supplied byte length.
        actual: usize,
    },
    /// The verification algorithm rejected the signature.
    InvalidSignature,
    /// The signing algorithm failed to produce a valid signature.
    SigningFailed,
    /// The system randomness source failed to supply bytes.
    RandomnessUnavailable,
    /// The provider declared itself unavailable and refused the operation.
    ProviderUnavailable,
}

impl fmt::Display for MlDsa65Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVerifyingKeyLength { expected, actual } => write!(
                f,
                "invalid ML-DSA-65 verifying key length: expected {expected} bytes, got {actual}"
            ),
            Self::InvalidSignatureLength { expected, actual } => write!(
                f,
                "invalid ML-DSA-65 signature length: expected {expected} bytes, got {actual}"
            ),
            Self::InvalidSignatureEncoding => f.write_str("invalid ML-DSA-65 signature encoding"),
            Self::InvalidContextLength { maximum, actual } => write!(
                f,
                "invalid ML-DSA context length: maximum {maximum} bytes, got {actual}"
            ),
            Self::InvalidSignature => f.write_str("ML-DSA-65 signature verification failed"),
            Self::SigningFailed => f.write_str("ML-DSA-65 signature generation failed"),
            Self::RandomnessUnavailable => {
                f.write_str("system randomness is unavailable for ML-DSA-65 operation")
            }
            Self::ProviderUnavailable => f.write_str("ML-DSA-65 provider is unavailable"),
        }
    }
}

impl std::error::Error for MlDsa65Error {}

/// A validated ML-DSA-65 verifying (public) key.
///
/// Values are created from the exact FIPS 204 public-key byte length and can be
/// exported without exposing secret material. Every byte string of that exact
/// length is a syntactically valid `pkDecode` input; a key that does not match
/// a signature is rejected during verification.
#[derive(Clone)]
pub struct MlDsa65VerifyingKey {
    inner: VerifyingKey<MlDsa65>,
    bytes: [u8; VERIFYING_KEY_LENGTH],
}

impl MlDsa65VerifyingKey {
    /// Validates and imports an ML-DSA-65 verifying key from its FIPS 204 byte
    /// encoding.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::InvalidVerifyingKeyLength`] if `bytes` is not
    /// [`VERIFYING_KEY_LENGTH`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MlDsa65Error> {
        if bytes.len() != VERIFYING_KEY_LENGTH {
            return Err(MlDsa65Error::InvalidVerifyingKeyLength {
                expected: VERIFYING_KEY_LENGTH,
                actual: bytes.len(),
            });
        }
        let mut encoded = EncodedVerifyingKey::<MlDsa65>::default();
        encoded.copy_from_slice(bytes);
        let inner = VerifyingKey::<MlDsa65>::decode(&encoded);
        let mut canonical = [0u8; VERIFYING_KEY_LENGTH];
        canonical.copy_from_slice(inner.encode().as_slice());
        Ok(Self {
            inner,
            bytes: canonical,
        })
    }

    fn from_inner(inner: VerifyingKey<MlDsa65>) -> Self {
        let mut bytes = [0u8; VERIFYING_KEY_LENGTH];
        bytes.copy_from_slice(inner.encode().as_slice());
        Self { inner, bytes }
    }

    /// Borrows the canonical FIPS 204 encoding of this verifying key.
    pub const fn as_bytes(&self) -> &[u8; VERIFYING_KEY_LENGTH] {
        &self.bytes
    }

    /// Returns the canonical FIPS 204 encoding of this verifying key.
    pub const fn to_bytes(&self) -> [u8; VERIFYING_KEY_LENGTH] {
        self.bytes
    }
}

impl PartialEq for MlDsa65VerifyingKey {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for MlDsa65VerifyingKey {}

impl fmt::Debug for MlDsa65VerifyingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MlDsa65VerifyingKey({VERIFYING_KEY_LENGTH} public bytes)"
        )
    }
}

/// A validated ML-DSA-65 signature.
///
/// The type enforces the exact FIPS 204 signature length and validates the
/// signature encoding (hint unpacking and `z` norm bounds) at import.
#[derive(Clone)]
pub struct MlDsa65Signature {
    inner: Signature<MlDsa65>,
    bytes: [u8; SIGNATURE_LENGTH],
}

impl PartialEq for MlDsa65Signature {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for MlDsa65Signature {}

impl std::hash::Hash for MlDsa65Signature {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.bytes.hash(state);
    }
}

impl MlDsa65Signature {
    /// Imports a signature after validating its exact ML-DSA-65 length and
    /// encoding.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::InvalidSignatureLength`] if `bytes` is not
    /// [`SIGNATURE_LENGTH`] bytes, or
    /// [`MlDsa65Error::InvalidSignatureEncoding`] if the encoded signature
    /// fails FIPS 204 decoding validation.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MlDsa65Error> {
        if bytes.len() != SIGNATURE_LENGTH {
            return Err(MlDsa65Error::InvalidSignatureLength {
                expected: SIGNATURE_LENGTH,
                actual: bytes.len(),
            });
        }
        let inner = Signature::<MlDsa65>::try_from(bytes)
            .map_err(|_| MlDsa65Error::InvalidSignatureEncoding)?;
        let mut canonical = [0u8; SIGNATURE_LENGTH];
        canonical.copy_from_slice(inner.encode().as_slice());
        Ok(Self {
            inner,
            bytes: canonical,
        })
    }

    fn from_inner(inner: Signature<MlDsa65>) -> Self {
        let mut bytes = [0u8; SIGNATURE_LENGTH];
        bytes.copy_from_slice(inner.encode().as_slice());
        Self { inner, bytes }
    }

    /// Borrows the canonical FIPS 204 encoding of this signature.
    pub const fn as_bytes(&self) -> &[u8; SIGNATURE_LENGTH] {
        &self.bytes
    }

    /// Returns the canonical FIPS 204 encoding of this signature.
    pub const fn to_bytes(&self) -> [u8; SIGNATURE_LENGTH] {
        self.bytes
    }
}

impl fmt::Debug for MlDsa65Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MlDsa65Signature({SIGNATURE_LENGTH} public bytes)")
    }
}

/// An opaque ML-DSA-65 signing (private) key.
///
/// The key is deliberately non-`Clone`, has redacted `Debug` output, and
/// exposes no seed or expanded-key serialization. The backing `ml-dsa`
/// expanded signing key is zeroized on drop by the dependency's `zeroize`
/// feature, and the wrapper also implements the `ZeroizeOnDrop` marker.
pub struct MlDsa65SigningKey {
    inner: ExpandedSigningKey<MlDsa65>,
}

impl fmt::Debug for MlDsa65SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa65SigningKey(<redacted>)")
    }
}

impl ZeroizeOnDrop for MlDsa65SigningKey {}

/// A generated ML-DSA-65 key pair.
///
/// The pair is non-`Clone` because it contains an opaque signing key. Its
/// `Debug` output redacts the signing key.
pub struct MlDsa65KeyPair {
    signing_key: MlDsa65SigningKey,
    verifying_key: MlDsa65VerifyingKey,
}

impl MlDsa65KeyPair {
    /// Borrows the public verifying key.
    pub const fn verifying_key(&self) -> &MlDsa65VerifyingKey {
        &self.verifying_key
    }

    /// Borrows the private signing key.
    pub const fn signing_key(&self) -> &MlDsa65SigningKey {
        &self.signing_key
    }

    /// Consumes the key pair and returns its secret and public parts.
    pub fn into_parts(self) -> (MlDsa65SigningKey, MlDsa65VerifyingKey) {
        (self.signing_key, self.verifying_key)
    }
}

impl fmt::Debug for MlDsa65KeyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MlDsa65KeyPair")
            .field("signing_key", &self.signing_key)
            .field("verifying_key", &self.verifying_key)
            .finish()
    }
}

impl ZeroizeOnDrop for MlDsa65KeyPair {}

/// Vetted ML-DSA-65 provider adapter.
///
/// The adapter declares all ML-DSA-65 operations for algorithm
/// [`ALGORITHM_ID`] and delegates primitive execution to `ml-dsa = 0.1.3`.
/// Availability is explicit; an unavailable adapter retains its declarations
/// but fails every operation closed with [`MlDsa65Error::ProviderUnavailable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MlDsa65Provider {
    availability: ProviderAvailability,
    descriptors: [AlgorithmDescriptor; 1],
}

impl MlDsa65Provider {
    /// Creates an available ML-DSA-65 provider.
    pub fn new() -> Self {
        Self::with_availability(ProviderAvailability::Available)
    }

    /// Creates an unavailable ML-DSA-65 provider whose operations all fail
    /// closed.
    pub fn unavailable() -> Self {
        Self::with_availability(ProviderAvailability::Unavailable)
    }

    /// Creates an ML-DSA-65 provider with an explicit availability
    /// declaration.
    pub fn with_availability(availability: ProviderAvailability) -> Self {
        Self {
            availability,
            descriptors: [ml_dsa_65_descriptor()],
        }
    }

    /// Returns this provider's declared availability.
    pub const fn availability(&self) -> ProviderAvailability {
        self.availability
    }

    /// Returns the declared ML-DSA-65 algorithm identifier.
    pub fn algorithm_id() -> AlgorithmId {
        AlgorithmId::new(ALGORITHM_ID)
            .expect("the built-in ML-DSA-65 algorithm identifier is valid")
    }

    fn ensure_available(&self) -> Result<(), MlDsa65Error> {
        if self.availability.is_available() {
            Ok(())
        } else {
            Err(MlDsa65Error::ProviderUnavailable)
        }
    }

    fn keypair_from_rng<R: TryCryptoRng>(rng: &mut R) -> Result<MlDsa65KeyPair, MlDsa65Error> {
        let signing_key = SigningKey::<MlDsa65>::try_generate_from_rng(rng)
            .map_err(|_| MlDsa65Error::RandomnessUnavailable)?;
        let verifying_key = MlDsa65VerifyingKey::from_inner(signing_key.verifying_key());
        let signing_key = MlDsa65SigningKey {
            inner: signing_key.expanded_key().clone(),
        };
        Ok(MlDsa65KeyPair {
            signing_key,
            verifying_key,
        })
    }

    /// Generates a fresh ML-DSA-65 key pair using system randomness.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable, or
    /// [`MlDsa65Error::RandomnessUnavailable`] if the system randomness source
    /// fails.
    pub fn generate_keypair(&self) -> Result<MlDsa65KeyPair, MlDsa65Error> {
        self.ensure_available()?;
        let mut rng = SysRng;
        Self::keypair_from_rng(&mut rng)
    }

    /// Validates and imports an ML-DSA-65 verifying key.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable, or a
    /// verifying-key validation error from
    /// [`MlDsa65VerifyingKey::from_bytes`].
    pub fn import_verifying_key(&self, bytes: &[u8]) -> Result<MlDsa65VerifyingKey, MlDsa65Error> {
        self.ensure_available()?;
        MlDsa65VerifyingKey::from_bytes(bytes)
    }

    /// Exports the canonical FIPS 204 encoding of a verifying key.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable.
    pub fn export_verifying_key(
        &self,
        key: &MlDsa65VerifyingKey,
    ) -> Result<[u8; VERIFYING_KEY_LENGTH], MlDsa65Error> {
        self.ensure_available()?;
        Ok(key.to_bytes())
    }

    /// Produces a pure external ML-DSA-65 signature using hedged (randomized)
    /// signing and system randomness.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable,
    /// [`MlDsa65Error::InvalidContextLength`] if `context` exceeds
    /// [`MAX_CONTEXT_LENGTH`] bytes, [`MlDsa65Error::RandomnessUnavailable`] if
    /// the system randomness source fails, or [`MlDsa65Error::SigningFailed`]
    /// if the provider's rejection-sampling loop fails.
    pub fn sign(
        &self,
        key: &MlDsa65SigningKey,
        message: &[u8],
        context: &[u8],
    ) -> Result<MlDsa65Signature, MlDsa65Error> {
        self.ensure_available()?;
        ensure_context_length(context)?;
        let mut rng = SysRng;
        sign_randomized_with_rng(key, message, context, &mut rng)
    }

    /// Validates and imports an ML-DSA-65 signature.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable, or a
    /// signature validation error from [`MlDsa65Signature::from_bytes`].
    pub fn import_signature(&self, bytes: &[u8]) -> Result<MlDsa65Signature, MlDsa65Error> {
        self.ensure_available()?;
        MlDsa65Signature::from_bytes(bytes)
    }

    /// Verifies a pure external ML-DSA-65 signature over `message` and
    /// `context`.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable,
    /// [`MlDsa65Error::InvalidContextLength`] if `context` exceeds
    /// [`MAX_CONTEXT_LENGTH`] bytes, or [`MlDsa65Error::InvalidSignature`] if
    /// the signature is not accepted for the key, message, and context.
    pub fn verify(
        &self,
        key: &MlDsa65VerifyingKey,
        message: &[u8],
        context: &[u8],
        signature: &MlDsa65Signature,
    ) -> Result<(), MlDsa65Error> {
        self.ensure_available()?;
        ensure_context_length(context)?;
        if key
            .inner
            .verify_with_context(message, context, &signature.inner)
        {
            Ok(())
        } else {
            Err(MlDsa65Error::InvalidSignature)
        }
    }

    #[cfg(any(test, feature = "test-vectors"))]
    fn keypair_from_seed_bytes(
        &self,
        seed: &[u8; SIGNING_KEY_SEED_LENGTH],
    ) -> Result<MlDsa65KeyPair, MlDsa65Error> {
        self.ensure_available()?;
        let seed = seed_array(seed);
        let expanded = ExpandedSigningKey::<MlDsa65>::from_seed(&seed);
        let verifying_key = MlDsa65VerifyingKey::from_inner(expanded.verifying_key());
        Ok(MlDsa65KeyPair {
            signing_key: MlDsa65SigningKey { inner: expanded },
            verifying_key,
        })
    }

    #[cfg(any(test, feature = "test-vectors"))]
    fn sign_deterministic_bytes(
        &self,
        key: &MlDsa65SigningKey,
        message: &[u8],
        context: &[u8],
    ) -> Result<MlDsa65Signature, MlDsa65Error> {
        self.ensure_available()?;
        ensure_context_length(context)?;
        let signature = key
            .inner
            .sign_deterministic(message, context)
            .map_err(|_| MlDsa65Error::SigningFailed)?;
        Ok(MlDsa65Signature::from_inner(signature))
    }

    #[cfg(any(test, feature = "test-vectors"))]
    fn sign_with_fixed_randomness_bytes(
        &self,
        key: &MlDsa65SigningKey,
        message: &[u8],
        context: &[u8],
        randomness: &[u8; 32],
    ) -> Result<MlDsa65Signature, MlDsa65Error> {
        self.ensure_available()?;
        ensure_context_length(context)?;
        let mut rng = FixedRandomness::new(randomness);
        let signature = key
            .inner
            .sign_randomized(message, context, &mut rng)
            .map_err(|_| MlDsa65Error::SigningFailed)?;
        Ok(MlDsa65Signature::from_inner(signature))
    }
}

impl Default for MlDsa65Provider {
    fn default() -> Self {
        Self::new()
    }
}

impl Provider for MlDsa65Provider {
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

fn ml_dsa_65_descriptor() -> AlgorithmDescriptor {
    AlgorithmDescriptor::new(
        MlDsa65Provider::algorithm_id(),
        AlgorithmFamily::Signature,
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
        AlgorithmStatus::Active,
    )
}

fn ensure_context_length(context: &[u8]) -> Result<(), MlDsa65Error> {
    if context.len() > MAX_CONTEXT_LENGTH {
        Err(MlDsa65Error::InvalidContextLength {
            maximum: MAX_CONTEXT_LENGTH,
            actual: context.len(),
        })
    } else {
        Ok(())
    }
}

#[cfg(any(test, feature = "test-vectors"))]
fn seed_array(seed: &[u8; SIGNING_KEY_SEED_LENGTH]) -> Seed {
    let mut array = Seed::default();
    array.copy_from_slice(seed);
    array
}

struct TrackingRng<R> {
    inner: R,
    failed: bool,
}

impl<R> TrackingRng<R> {
    const fn new(inner: R) -> Self {
        Self {
            inner,
            failed: false,
        }
    }
}

impl<R: TryRng> TryRng for TrackingRng<R> {
    type Error = R::Error;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        self.inner.try_next_u32().inspect_err(|_| {
            self.failed = true;
        })
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        self.inner.try_next_u64().inspect_err(|_| {
            self.failed = true;
        })
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        self.inner.try_fill_bytes(dst).inspect_err(|_| {
            self.failed = true;
        })
    }
}

impl<R: TryCryptoRng> TryCryptoRng for TrackingRng<R> {}

fn sign_randomized_with_rng<R: TryCryptoRng>(
    key: &MlDsa65SigningKey,
    message: &[u8],
    context: &[u8],
    rng: &mut R,
) -> Result<MlDsa65Signature, MlDsa65Error> {
    let mut tracked = TrackingRng::new(rng);
    match key.inner.sign_randomized(message, context, &mut tracked) {
        Ok(signature) => Ok(MlDsa65Signature::from_inner(signature)),
        Err(_) if tracked.failed => Err(MlDsa65Error::RandomnessUnavailable),
        Err(_) => Err(MlDsa65Error::SigningFailed),
    }
}

#[cfg(any(test, feature = "test-vectors"))]
struct FixedRandomness<'a> {
    bytes: &'a [u8; 32],
    offset: usize,
}

#[cfg(any(test, feature = "test-vectors"))]
impl<'a> FixedRandomness<'a> {
    const fn new(bytes: &'a [u8; 32]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn fill(&mut self, dst: &mut [u8]) -> Result<(), FixedRandomnessError> {
        let end = self
            .offset
            .checked_add(dst.len())
            .ok_or(FixedRandomnessError)?;
        let source = self
            .bytes
            .get(self.offset..end)
            .ok_or(FixedRandomnessError)?;
        dst.copy_from_slice(source);
        self.offset = end;
        Ok(())
    }
}

#[cfg(any(test, feature = "test-vectors"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FixedRandomnessError;

#[cfg(any(test, feature = "test-vectors"))]
impl fmt::Display for FixedRandomnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("fixed test randomness exhausted")
    }
}

#[cfg(any(test, feature = "test-vectors"))]
impl std::error::Error for FixedRandomnessError {}

#[cfg(any(test, feature = "test-vectors"))]
impl TryRng for FixedRandomness<'_> {
    type Error = FixedRandomnessError;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        let mut bytes = [0u8; 4];
        self.fill(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        let mut bytes = [0u8; 8];
        self.fill(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        self.fill(dst)
    }
}

#[cfg(any(test, feature = "test-vectors"))]
impl TryCryptoRng for FixedRandomness<'_> {}

#[cfg(feature = "test-vectors")]
impl MlDsa65Provider {
    /// Deterministically derives an ML-DSA-65 key pair from a 32-byte FIPS 204
    /// seed.
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable.
    pub fn generate_keypair_from_seed(
        &self,
        seed: &[u8; SIGNING_KEY_SEED_LENGTH],
    ) -> Result<MlDsa65KeyPair, MlDsa65Error> {
        self.keypair_from_seed_bytes(seed)
    }

    /// Deterministically signs `message` and `context` with the FIPS 204
    /// deterministic variant.
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable,
    /// [`MlDsa65Error::InvalidContextLength`] if `context` is too long, or
    /// [`MlDsa65Error::SigningFailed`] if the provider fails to produce a
    /// signature.
    pub fn sign_deterministic(
        &self,
        key: &MlDsa65SigningKey,
        message: &[u8],
        context: &[u8],
    ) -> Result<MlDsa65Signature, MlDsa65Error> {
        self.sign_deterministic_bytes(key, message, context)
    }

    /// Signs `message` and `context` using caller-supplied 32-byte randomness
    /// for known-answer tests of the hedged ML-DSA variant.
    ///
    /// This helper exists only for known-answer tests behind the
    /// `test-vectors` feature. It bypasses system randomness and must never be
    /// used in production.
    ///
    /// # Errors
    ///
    /// Returns [`MlDsa65Error::ProviderUnavailable`] if unavailable,
    /// [`MlDsa65Error::InvalidContextLength`] if `context` is too long, or
    /// [`MlDsa65Error::SigningFailed`] if the provider fails to produce a
    /// signature.
    pub fn sign_with_fixed_randomness(
        &self,
        key: &MlDsa65SigningKey,
        message: &[u8],
        context: &[u8],
        randomness: &[u8; 32],
    ) -> Result<MlDsa65Signature, MlDsa65Error> {
        self.sign_with_fixed_randomness_bytes(key, message, context, randomness)
    }
}

#[cfg(test)]
mod tests;
