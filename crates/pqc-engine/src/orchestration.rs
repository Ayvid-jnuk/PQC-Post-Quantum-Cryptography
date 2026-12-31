//! Deterministic single-request orchestration pipeline over declared metadata.

use std::fmt;

use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus,
    CryptographicRequest, PolicyPosture, SecurityCategory, SupportedCapabilities,
};
use pqc_pqc::{Provider, ProviderDescriptor, ProviderOperations};

/// The policy decision applied to a request.
///
/// It records the effective posture, optional minimum declared category, and
/// caller-supported capabilities. A decision is deterministic and derived only
/// from the request; it is not a security guarantee.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDecision {
    posture: PolicyPosture,
    minimum_category: Option<SecurityCategory>,
    supported_capabilities: SupportedCapabilities,
}

impl PolicyDecision {
    /// Derives the policy decision for `request`.
    pub fn from_request(request: &CryptographicRequest) -> Self {
        let requirements = request.security_requirements();
        Self {
            posture: requirements.posture(),
            minimum_category: requirements.minimum_category(),
            supported_capabilities: request.supported_capabilities().clone(),
        }
    }

    /// Returns the effective algorithm-class posture.
    pub const fn posture(&self) -> PolicyPosture {
        self.posture
    }

    /// Returns the minimum required declared NIST category, if any.
    pub const fn minimum_category(&self) -> Option<SecurityCategory> {
        self.minimum_category
    }

    /// Returns the caller-supported capabilities included in this decision.
    pub const fn supported_capabilities(&self) -> &SupportedCapabilities {
        &self.supported_capabilities
    }
}

/// A structured explanation of why a configuration was rejected.
///
/// Rejections are metadata observations only. They describe declared provider
/// metadata and policy eligibility, not runtime verification of cryptographic
/// implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RejectionReason {
    /// The orchestrator has no registered providers.
    NoProvidersRegistered,
    /// The same provider identifier was supplied more than once, making the
    /// choice between those entries ambiguous.
    DuplicateProviderId {
        /// The duplicated provider identifier.
        provider_id: String,
    },
    /// A provider declared itself unavailable, so none of its algorithms were
    /// considered.
    ProviderUnavailable {
        /// The unavailable provider identifier.
        provider_id: String,
    },
    /// An available provider declared no algorithm for the requested family.
    UnsupportedFamily {
        /// The available provider identifier.
        provider_id: String,
        /// The requested algorithm family.
        family: AlgorithmFamily,
    },
    /// A matching algorithm is declared deprecated and cannot be newly
    /// selected.
    AlgorithmDeprecated {
        /// The provider identifier.
        provider_id: String,
        /// The deprecated algorithm identifier.
        algorithm: AlgorithmId,
    },
    /// A matching algorithm is declared as a candidate and is not selectable.
    AlgorithmCandidate {
        /// The provider identifier.
        provider_id: String,
        /// The candidate algorithm identifier.
        algorithm: AlgorithmId,
    },
    /// A matching algorithm has a status that is not selectable.
    AlgorithmStatusNotSelectable {
        /// The provider identifier.
        provider_id: String,
        /// The non-selectable algorithm identifier.
        algorithm: AlgorithmId,
        /// The declared non-selectable status.
        status: AlgorithmStatus,
    },
    /// The policy posture does not permit the algorithm's declared class.
    ClassRejectedByPosture {
        /// The provider identifier.
        provider_id: String,
        /// The algorithm identifier.
        algorithm: AlgorithmId,
        /// The algorithm's declared class.
        class: AlgorithmClass,
        /// The requested policy posture.
        posture: PolicyPosture,
    },
    /// The caller's declared capabilities do not include the algorithm's class.
    ClassUnsupportedByCaller {
        /// The provider identifier.
        provider_id: String,
        /// The algorithm identifier.
        algorithm: AlgorithmId,
        /// The unsupported algorithm class.
        class: AlgorithmClass,
    },
    /// The algorithm does not declare a category that meets the request's
    /// minimum declared category.
    InsufficientSecurityCategory {
        /// The provider identifier.
        provider_id: String,
        /// The algorithm identifier.
        algorithm: AlgorithmId,
        /// The minimum declared category required by the request.
        required: SecurityCategory,
        /// The category declared by the provider, if any.
        declared: Option<SecurityCategory>,
    },
}

impl fmt::Display for RejectionReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProvidersRegistered => f.write_str("no providers are registered"),
            Self::DuplicateProviderId { provider_id } => {
                write!(f, "provider `{provider_id}` is registered more than once")
            }
            Self::ProviderUnavailable { provider_id } => {
                write!(f, "provider `{provider_id}` is unavailable")
            }
            Self::UnsupportedFamily {
                provider_id,
                family,
            } => write!(f, "provider `{provider_id}` declares no {family} algorithm"),
            Self::AlgorithmDeprecated {
                provider_id,
                algorithm,
            } => write!(
                f,
                "provider `{provider_id}` algorithm `{algorithm}` is deprecated"
            ),
            Self::AlgorithmCandidate {
                provider_id,
                algorithm,
            } => write!(
                f,
                "provider `{provider_id}` algorithm `{algorithm}` is a candidate"
            ),
            Self::AlgorithmStatusNotSelectable {
                provider_id,
                algorithm,
                status,
            } => write!(
                f,
                "provider `{provider_id}` algorithm `{algorithm}` has non-selectable status {status}"
            ),
            Self::ClassRejectedByPosture {
                provider_id,
                algorithm,
                class,
                posture,
            } => write!(
                f,
                "provider `{provider_id}` algorithm `{algorithm}` has class {class}, which posture {posture} does not permit"
            ),
            Self::ClassUnsupportedByCaller {
                provider_id,
                algorithm,
                class,
            } => write!(
                f,
                "provider `{provider_id}` algorithm `{algorithm}` has class {class}, which the caller does not support"
            ),
            Self::InsufficientSecurityCategory {
                provider_id,
                algorithm,
                required,
                declared,
            } => {
                let declared = match declared {
                    Some(category) => category.to_string(),
                    None => "no category".to_owned(),
                };
                write!(
                    f,
                    "provider `{provider_id}` algorithm `{algorithm}` declares {declared}, below required {required}"
                )
            }
        }
    }
}

/// Error returned when no eligible configuration can be planned.
///
/// Every reason that prevented selection is recorded in deterministic order
/// (provider identifier order, then declared algorithm identifier order).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OrchestrationError {
    /// No declared configuration satisfied the request.
    NoEligibleConfiguration {
        /// The requested algorithm family.
        family: AlgorithmFamily,
        /// The requested policy posture.
        posture: PolicyPosture,
        /// Explicit rejection reasons for unavailable providers, ineligible
        /// algorithms, and unmet requirements.
        reasons: Vec<RejectionReason>,
    },
}

impl OrchestrationError {
    /// Returns the explicit rejection reasons recorded for this error.
    pub fn reasons(&self) -> &[RejectionReason] {
        match self {
            Self::NoEligibleConfiguration { reasons, .. } => reasons,
        }
    }
}

impl fmt::Display for OrchestrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoEligibleConfiguration {
                family,
                posture,
                reasons,
            } => {
                write!(
                    f,
                    "no eligible {family} configuration satisfies posture {posture}"
                )?;
                if reasons.is_empty() {
                    f.write_str(": no rejection details recorded")
                } else {
                    let details = reasons
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("; ");
                    write!(f, ": {details}")
                }
            }
        }
    }
}

impl std::error::Error for OrchestrationError {}

/// A deterministic, metadata-only execution plan for one request.
///
/// A plan binds the selected algorithm configuration to the provider that
/// declared it and records the policy decision, the operations that the
/// selected available provider declares executable for the configuration, and
/// the explanation. It is a planning artifact only: no cryptographic operation
/// has been performed, and selection does not prove that the provider
/// implementation or parameters are sound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionPlan {
    request: CryptographicRequest,
    provider_id: String,
    configuration: AlgorithmDescriptor,
    policy_decision: PolicyDecision,
    executable_operations: ProviderOperations,
    explanation: String,
}

impl ExecutionPlan {
    /// Returns the request this plan answers.
    pub const fn request(&self) -> &CryptographicRequest {
        &self.request
    }

    /// Returns the identifier of the provider that declared the selected
    /// configuration.
    pub fn provider_id(&self) -> &str {
        &self.provider_id
    }

    /// Returns the selected algorithm descriptor (the configuration).
    pub const fn configuration(&self) -> &AlgorithmDescriptor {
        &self.configuration
    }

    /// Returns the policy decision applied to the request.
    pub const fn policy_decision(&self) -> &PolicyDecision {
        &self.policy_decision
    }

    /// Returns the operations declared executable for the selected
    /// configuration by its available provider.
    ///
    /// This set is derived only from the selected provider's declared
    /// capabilities. It is empty for metadata-only providers. A non-empty set
    /// is an adapter declaration, not runtime verification that an operation
    /// will succeed or is secure.
    pub const fn executable_operations(&self) -> ProviderOperations {
        self.executable_operations
    }

    /// Returns the deterministic explanation of the selection.
    pub fn explanation(&self) -> &str {
        &self.explanation
    }
}

/// Deterministic single-request orchestration pipeline over explicit provider
/// metadata.
///
/// The orchestrator discovers provider capabilities from [`Provider`] adapters
/// or explicit [`ProviderDescriptor`] values, evaluates availability,
/// algorithm status, policy posture, caller-supported capabilities, and
/// optional minimum declared category, then selects one configuration by the
/// documented ranking. Plans expose only the selected available provider's
/// declared executable operations; metadata-only providers declare none. The
/// orchestrator never executes cryptographic operations, negotiates with peers,
/// reads clocks, or holds secret material.
///
/// # Selection contract
///
/// Eligible configurations are `Active` descriptors for the requested family
/// from available providers whose class is permitted by the request's posture
/// and supported capabilities, and whose declared category meets the request's
/// minimum category when one is set. Eligible configurations are ranked by:
///
/// 1. descending posture class rank (`PostQuantum` > `Hybrid` > `Classical`
///    for `PostQuantumPreferred`; `Hybrid` > `PostQuantum` > `Classical` for
///    `HybridPreferred`; other postures allow one class);
/// 2. descending declared security category, with an absent category below
///    category 1;
/// 3. ascending [`AlgorithmId`]; then
/// 4. ascending provider identifier.
///
/// The result depends only on the declared metadata and request, not on the
/// registration or catalog order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Orchestrator {
    providers: Vec<ProviderDescriptor>,
}

impl Orchestrator {
    /// Creates an orchestrator with no registered providers.
    pub const fn new() -> Self {
        Self {
            providers: Vec::new(),
        }
    }

    /// Registers a provider adapter by capturing its explicit descriptor.
    #[must_use]
    pub fn with_provider<P: Provider + ?Sized>(mut self, provider: &P) -> Self {
        self.providers.push(provider.provider_descriptor());
        self
    }

    /// Registers an explicit provider descriptor.
    #[must_use]
    pub fn with_provider_descriptor(mut self, descriptor: ProviderDescriptor) -> Self {
        self.providers.push(descriptor);
        self
    }

    /// Registers several explicit provider descriptors.
    #[must_use]
    pub fn with_providers(
        mut self,
        descriptors: impl IntoIterator<Item = ProviderDescriptor>,
    ) -> Self {
        self.providers.extend(descriptors);
        self
    }

    /// Captures and registers a provider adapter's explicit descriptor.
    pub fn register_provider<P: Provider + ?Sized>(&mut self, provider: &P) {
        self.providers.push(provider.provider_descriptor());
    }

    /// Registers an explicit provider descriptor.
    pub fn register_provider_descriptor(&mut self, descriptor: ProviderDescriptor) {
        self.providers.push(descriptor);
    }

    /// Discovers provider capabilities in deterministic canonical order.
    ///
    /// Providers are ordered by provider identifier and each provider's
    /// descriptors are ordered by algorithm identifier. The returned values are
    /// cloned metadata snapshots; duplicate provider identifiers are preserved
    /// here so [`Self::plan`] can reject them explicitly.
    pub fn discover_capabilities(&self) -> Vec<ProviderDescriptor> {
        let mut discovered: Vec<ProviderDescriptor> =
            self.providers.iter().map(canonical_provider).collect();
        discovered.sort_by(|left, right| left.provider_id().cmp(right.provider_id()));
        discovered
    }

    /// Plans a cryptographic configuration for `request`.
    ///
    /// # Errors
    ///
    /// Returns [`OrchestrationError::NoEligibleConfiguration`] with one
    /// [`RejectionReason`] per unavailable provider or ineligible algorithm
    /// when no safe configuration is available.
    pub fn plan(
        &self,
        request: &CryptographicRequest,
    ) -> Result<ExecutionPlan, OrchestrationError> {
        let decision = PolicyDecision::from_request(request);
        let posture = decision.posture();
        let providers = self.discover_capabilities();
        let mut reasons = Vec::new();

        if providers.is_empty() {
            reasons.push(RejectionReason::NoProvidersRegistered);
            return Err(OrchestrationError::NoEligibleConfiguration {
                family: request.family(),
                posture,
                reasons,
            });
        }

        for pair in providers.windows(2) {
            if pair[0].provider_id() == pair[1].provider_id() {
                reasons.push(RejectionReason::DuplicateProviderId {
                    provider_id: pair[0].provider_id().to_owned(),
                });
            }
        }
        if !reasons.is_empty() {
            reasons.dedup();
            return Err(OrchestrationError::NoEligibleConfiguration {
                family: request.family(),
                posture,
                reasons,
            });
        }

        let mut candidates = Vec::new();
        for provider in &providers {
            evaluate_provider(provider, request, &decision, &mut candidates, &mut reasons);
        }

        candidates.sort_by(|left, right| {
            class_rank(posture, right.descriptor.class())
                .cmp(&class_rank(posture, left.descriptor.class()))
                .then_with(|| {
                    category_rank(&right.descriptor).cmp(&category_rank(&left.descriptor))
                })
                .then_with(|| left.descriptor.id().cmp(right.descriptor.id()))
                .then_with(|| left.provider_id.cmp(&right.provider_id))
        });

        let Some(selected) = candidates.first() else {
            return Err(OrchestrationError::NoEligibleConfiguration {
                family: request.family(),
                posture,
                reasons,
            });
        };

        let explanation = explain_selection(request, &decision, selected);
        Ok(ExecutionPlan {
            request: request.clone(),
            provider_id: selected.provider_id.clone(),
            configuration: selected.descriptor.clone(),
            policy_decision: decision,
            executable_operations: selected.operations,
            explanation,
        })
    }
}

struct Candidate {
    provider_id: String,
    descriptor: AlgorithmDescriptor,
    operations: ProviderOperations,
}

fn evaluate_provider(
    provider: &ProviderDescriptor,
    request: &CryptographicRequest,
    decision: &PolicyDecision,
    candidates: &mut Vec<Candidate>,
    reasons: &mut Vec<RejectionReason>,
) {
    let provider_id = provider.provider_id();
    if !provider.availability().is_available() {
        reasons.push(RejectionReason::ProviderUnavailable {
            provider_id: provider_id.to_owned(),
        });
        return;
    }

    let posture = decision.posture();
    let mut family_declared = false;
    for descriptor in provider.descriptors() {
        if descriptor.family() != request.family() {
            continue;
        }
        family_declared = true;
        if let Some(reason) = rejection_for(
            provider_id,
            descriptor,
            posture,
            decision.supported_capabilities(),
            decision.minimum_category(),
        ) {
            reasons.push(reason);
            continue;
        }
        candidates.push(Candidate {
            provider_id: provider_id.to_owned(),
            descriptor: descriptor.clone(),
            operations: provider.operations_for(descriptor.id()),
        });
    }

    if !family_declared {
        reasons.push(RejectionReason::UnsupportedFamily {
            provider_id: provider_id.to_owned(),
            family: request.family(),
        });
    }
}

fn rejection_for(
    provider_id: &str,
    descriptor: &AlgorithmDescriptor,
    posture: PolicyPosture,
    capabilities: &SupportedCapabilities,
    minimum_category: Option<SecurityCategory>,
) -> Option<RejectionReason> {
    let provider_id = provider_id.to_owned();
    let algorithm = descriptor.id().clone();
    match descriptor.status() {
        AlgorithmStatus::Active => {}
        AlgorithmStatus::Deprecated => {
            return Some(RejectionReason::AlgorithmDeprecated {
                provider_id,
                algorithm,
            });
        }
        AlgorithmStatus::Candidate => {
            return Some(RejectionReason::AlgorithmCandidate {
                provider_id,
                algorithm,
            });
        }
        status => {
            return Some(RejectionReason::AlgorithmStatusNotSelectable {
                provider_id,
                algorithm,
                status,
            });
        }
    }

    if !posture.allows(descriptor.class()) {
        return Some(RejectionReason::ClassRejectedByPosture {
            provider_id,
            algorithm,
            class: descriptor.class(),
            posture,
        });
    }

    if !capabilities.supports(descriptor.class()) {
        return Some(RejectionReason::ClassUnsupportedByCaller {
            provider_id,
            algorithm,
            class: descriptor.class(),
        });
    }

    if let Some(required) = minimum_category {
        let declared_level = descriptor.category().map_or(0, SecurityCategory::level);
        if declared_level < required.level() {
            return Some(RejectionReason::InsufficientSecurityCategory {
                provider_id,
                algorithm,
                required,
                declared: descriptor.category(),
            });
        }
    }

    None
}

fn canonical_provider(provider: &ProviderDescriptor) -> ProviderDescriptor {
    let mut descriptors: Vec<AlgorithmDescriptor> = provider.descriptors().to_vec();
    descriptors.sort_by(|left, right| left.id().cmp(right.id()));
    let mut capabilities = provider.operation_capabilities().to_vec();
    capabilities.sort_by(|left, right| left.algorithm().cmp(right.algorithm()));
    ProviderDescriptor::new(provider.provider_id(), provider.availability(), descriptors)
        .with_operation_capabilities(capabilities)
}

const fn class_rank(posture: PolicyPosture, class: AlgorithmClass) -> u8 {
    match posture {
        PolicyPosture::PostQuantumPreferred => match class {
            AlgorithmClass::PostQuantum => 3,
            AlgorithmClass::Hybrid => 2,
            AlgorithmClass::Classical => 1,
            _ => 0,
        },
        PolicyPosture::HybridPreferred => match class {
            AlgorithmClass::Hybrid => 3,
            AlgorithmClass::PostQuantum => 2,
            AlgorithmClass::Classical => 1,
            _ => 0,
        },
        _ => 1,
    }
}

const fn category_rank(descriptor: &AlgorithmDescriptor) -> u8 {
    match descriptor.category() {
        Some(category) => category.level(),
        None => 0,
    }
}

fn explain_selection(
    request: &CryptographicRequest,
    decision: &PolicyDecision,
    selected: &Candidate,
) -> String {
    let descriptor = &selected.descriptor;
    let category = match descriptor.category() {
        Some(category) => format!("declared {category}"),
        None => "no declared category".to_owned(),
    };
    let minimum = match decision.minimum_category() {
        Some(category) => format!("minimum declared category {category} satisfied"),
        None => "no minimum declared category requested".to_owned(),
    };
    let capabilities = decision
        .supported_capabilities()
        .classes()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let operations = if selected.operations.is_empty() {
        "no executable operations".to_owned()
    } else {
        format!("[{}]", selected.operations)
    };
    format!(
        "provider `{}` is available and declares active {} algorithm `{}` of class {} with {category}; posture {} permits {}; caller-supported classes [{capabilities}] include {}; {minimum} (classification {:?}, retention {:?}). Executable operations declared by the available selected provider: {operations}. This is a metadata plan only and does not establish cryptographic security or imply that a cryptographic operation was performed.",
        selected.provider_id,
        request.family(),
        descriptor.id(),
        descriptor.class(),
        decision.posture(),
        descriptor.class(),
        descriptor.class(),
        request.classification(),
        request.retention(),
    )
}
