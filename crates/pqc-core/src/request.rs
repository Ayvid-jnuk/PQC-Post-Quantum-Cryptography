use crate::{AlgorithmClass, AlgorithmFamily, PolicyPosture, SecurityCategory, SecurityContext};

/// Caller-supplied security requirements for one cryptographic request.
///
/// Requirements are policy inputs, not security guarantees. A posture controls
/// which declared algorithm classes are eligible and how they are ranked; an
/// optional minimum category requires a matching or higher provider-declared
/// NIST category. PQC never verifies those declarations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SecurityRequirements {
    posture: PolicyPosture,
    minimum_category: Option<SecurityCategory>,
}

impl SecurityRequirements {
    /// Creates security requirements from a posture and an optional minimum
    /// declared security category.
    pub const fn new(posture: PolicyPosture, minimum_category: Option<SecurityCategory>) -> Self {
        Self {
            posture,
            minimum_category,
        }
    }

    /// Returns the requested algorithm-class posture.
    pub const fn posture(&self) -> PolicyPosture {
        self.posture
    }

    /// Returns the minimum required declared NIST category, if any.
    pub const fn minimum_category(&self) -> Option<SecurityCategory> {
        self.minimum_category
    }
}

/// The algorithm capabilities a caller declares that it can support.
///
/// Capabilities are expressed as algorithm classes. They constrain eligibility
/// in addition to the request's policy posture; for example, a caller that
/// supports only classical algorithms cannot receive a post-quantum selection
/// even under a post-quantum-preferred posture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportedCapabilities {
    classes: Vec<AlgorithmClass>,
}

impl SupportedCapabilities {
    /// Returns capabilities that support every defined algorithm class.
    pub fn all() -> Self {
        Self::only([
            AlgorithmClass::Classical,
            AlgorithmClass::PostQuantum,
            AlgorithmClass::Hybrid,
        ])
    }

    /// Returns capabilities that support only the supplied classes.
    ///
    /// Duplicate classes are removed and the stored order is canonical.
    pub fn only(classes: impl IntoIterator<Item = AlgorithmClass>) -> Self {
        let mut classes: Vec<AlgorithmClass> = classes.into_iter().collect();
        classes.sort_unstable();
        classes.dedup();
        Self { classes }
    }

    /// Returns the supported classes in canonical order.
    pub fn classes(&self) -> &[AlgorithmClass] {
        &self.classes
    }

    /// Returns whether `class` is supported by the caller.
    pub fn supports(&self, class: AlgorithmClass) -> bool {
        self.classes.contains(&class)
    }

    /// Returns `true` when no class is supported.
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }
}

/// A caller-facing cryptographic request evaluated by the orchestration
/// pipeline.
///
/// A request combines the requested algorithm family, security requirements,
/// caller data sensitivity and retention context, and the algorithm
/// capabilities the caller can support. It is non-secret planning input: it
/// never contains keys, plaintext, ciphertext, or other secret material, and
/// evaluating it performs no cryptographic operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CryptographicRequest {
    family: AlgorithmFamily,
    context: SecurityContext,
    security_requirements: SecurityRequirements,
    supported_capabilities: SupportedCapabilities,
}

impl CryptographicRequest {
    /// Creates a request from its family, security context, requirements, and
    /// supported capabilities.
    pub fn new(
        family: AlgorithmFamily,
        context: SecurityContext,
        security_requirements: SecurityRequirements,
        supported_capabilities: SupportedCapabilities,
    ) -> Self {
        Self {
            family,
            context,
            security_requirements,
            supported_capabilities,
        }
    }

    /// Returns the requested algorithm family.
    pub const fn family(&self) -> AlgorithmFamily {
        self.family
    }

    /// Returns the caller-supplied security context.
    pub const fn context(&self) -> &SecurityContext {
        &self.context
    }

    /// Returns the caller-supplied data sensitivity classification.
    pub const fn classification(&self) -> crate::DataClassification {
        self.context.classification()
    }

    /// Returns the caller-supplied retention horizon.
    pub const fn retention(&self) -> crate::RetentionHorizon {
        self.context.retention()
    }

    /// Returns the requested security requirements.
    pub const fn security_requirements(&self) -> SecurityRequirements {
        self.security_requirements
    }

    /// Returns the capabilities the caller declares that it supports.
    pub const fn supported_capabilities(&self) -> &SupportedCapabilities {
        &self.supported_capabilities
    }
}
