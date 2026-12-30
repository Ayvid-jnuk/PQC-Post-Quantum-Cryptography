use std::fmt;
use std::str::FromStr;

use crate::CoreError;

/// A stable, canonical identifier for a cryptographic algorithm or construction.
///
/// Identifiers are lowercase ASCII slugs of at most 64 bytes using letters,
/// digits, and hyphens, for example `ml-kem-768` or `x25519`. They are labels
/// only: an identifier does not establish that an implementation exists, is
/// correct, or is approved for a particular use.
///
/// ```
/// use pqc_core::AlgorithmId;
///
/// let id = AlgorithmId::new("ml-kem-768")?;
/// assert_eq!(id.as_str(), "ml-kem-768");
/// assert!(AlgorithmId::new("ML-KEM-768").is_err());
/// # Ok::<(), pqc_core::CoreError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AlgorithmId(String);

impl AlgorithmId {
    /// Maximum accepted identifier length in bytes.
    pub const MAX_LEN: usize = 64;

    /// Creates a canonical algorithm identifier.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidAlgorithmId`] if `value` is empty, longer
    /// than [`Self::MAX_LEN`] bytes, or contains anything other than lowercase
    /// ASCII letters, digits, and hyphens.
    pub fn new(value: impl Into<String>) -> Result<Self, CoreError> {
        let value = value.into();
        let reason = if value.is_empty() {
            Some("must not be empty")
        } else if value.len() > Self::MAX_LEN {
            Some("must be at most 64 bytes")
        } else if !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            Some("must contain only ASCII lowercase letters, digits, and hyphens")
        } else {
            None
        };

        if let Some(reason) = reason {
            return Err(CoreError::InvalidAlgorithmId { value, reason });
        }
        Ok(Self(value))
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AlgorithmId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for AlgorithmId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for AlgorithmId {
    type Err = CoreError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl TryFrom<&str> for AlgorithmId {
    type Error = CoreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// The cryptographic role an algorithm is intended to fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum AlgorithmFamily {
    /// A key-encapsulation mechanism (KEM).
    KeyEncapsulation,
    /// A Diffie-Hellman-style key-agreement operation.
    KeyAgreement,
    /// A digital signature scheme.
    Signature,
    /// A cryptographic hash function.
    Hash,
    /// An authenticated encryption with associated data (AEAD) scheme.
    Aead,
}

impl fmt::Display for AlgorithmFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::KeyEncapsulation => "key-encapsulation",
            Self::KeyAgreement => "key-agreement",
            Self::Signature => "signature",
            Self::Hash => "hash",
            Self::Aead => "aead",
        };
        f.write_str(name)
    }
}

/// The cryptographic assumption class of an algorithm or construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum AlgorithmClass {
    /// Relies on a classical assumption such as factoring or elliptic-curve
    /// discrete logarithms and is not expected to resist a large-scale
    /// quantum computer.
    Classical,
    /// A post-quantum algorithm or construction.
    PostQuantum,
    /// A construction that combines classical and post-quantum components.
    Hybrid,
}

impl fmt::Display for AlgorithmClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Classical => "classical",
            Self::PostQuantum => "post-quantum",
            Self::Hybrid => "hybrid",
        };
        f.write_str(name)
    }
}

/// A NIST post-quantum security category.
///
/// Categories are declared metadata taken from the relevant standard or from
/// a provider adapter. They are not a measurement performed by PQC and are not
/// a certification or an assurance claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum SecurityCategory {
    /// NIST category 1.
    Category1 = 1,
    /// NIST category 2.
    Category2 = 2,
    /// NIST category 3.
    Category3 = 3,
    /// NIST category 4.
    Category4 = 4,
    /// NIST category 5.
    Category5 = 5,
}

impl SecurityCategory {
    /// All defined categories in ascending order.
    pub const ALL: [Self; 5] = [
        Self::Category1,
        Self::Category2,
        Self::Category3,
        Self::Category4,
        Self::Category5,
    ];

    /// Returns the numeric category level from 1 to 5.
    pub const fn level(self) -> u8 {
        self as u8
    }
}

impl TryFrom<u8> for SecurityCategory {
    type Error = CoreError;

    fn try_from(level: u8) -> Result<Self, Self::Error> {
        match level {
            1 => Ok(Self::Category1),
            2 => Ok(Self::Category2),
            3 => Ok(Self::Category3),
            4 => Ok(Self::Category4),
            5 => Ok(Self::Category5),
            other => Err(CoreError::InvalidSecurityCategory(other)),
        }
    }
}

impl fmt::Display for SecurityCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "category-{}", self.level())
    }
}

/// The declared lifecycle status of an algorithm in a provider catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum AlgorithmStatus {
    /// Declared by a provider for evaluation but not enabled for selection.
    Candidate,
    /// Enabled for selection under a matching policy posture.
    Active,
    /// Retained for identification and migration work; never newly selected.
    Deprecated,
}

impl AlgorithmStatus {
    /// Returns `true` only for [`Self::Active`].
    pub const fn is_selectable(self) -> bool {
        matches!(self, Self::Active)
    }
}

impl fmt::Display for AlgorithmStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Candidate => "candidate",
            Self::Active => "active",
            Self::Deprecated => "deprecated",
        };
        f.write_str(name)
    }
}

/// Declared metadata about one algorithm or construction.
///
/// A descriptor is a provider's claim about what an entry represents. PQC does
/// not verify parameters, implementations, or security claims represented here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmDescriptor {
    id: AlgorithmId,
    family: AlgorithmFamily,
    class: AlgorithmClass,
    category: Option<SecurityCategory>,
    status: AlgorithmStatus,
}

impl AlgorithmDescriptor {
    /// Creates a descriptor from its declared metadata.
    pub const fn new(
        id: AlgorithmId,
        family: AlgorithmFamily,
        class: AlgorithmClass,
        category: Option<SecurityCategory>,
        status: AlgorithmStatus,
    ) -> Self {
        Self {
            id,
            family,
            class,
            category,
            status,
        }
    }

    /// Returns the canonical algorithm identifier.
    pub const fn id(&self) -> &AlgorithmId {
        &self.id
    }

    /// Returns the cryptographic role the algorithm fills.
    pub const fn family(&self) -> AlgorithmFamily {
        self.family
    }

    /// Returns the declared assumption class.
    pub const fn class(&self) -> AlgorithmClass {
        self.class
    }

    /// Returns the declared NIST post-quantum category, if applicable.
    pub const fn category(&self) -> Option<SecurityCategory> {
        self.category
    }

    /// Returns the declared lifecycle status.
    pub const fn status(&self) -> AlgorithmStatus {
        self.status
    }
}
