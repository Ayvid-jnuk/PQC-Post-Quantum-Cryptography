//! Integration tests for the deterministic orchestration pipeline.

use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, CryptographicRequest, DataClassification,
    PolicyPosture, RetentionHorizon, SecurityCategory, SecurityContext, SecurityRequirements,
    SupportedCapabilities,
};
use pqc_engine::{OrchestrationError, Orchestrator, RejectionReason};
use pqc_pqc::ml_dsa::MlDsa65Provider;
use pqc_pqc::ml_kem::MlKem768Provider;
use pqc_pqc::{Provider, ProviderDescriptor, ProviderOperation, ProviderOperations};
use pqc_testkit::{TestProvider, descriptor};

fn kem(id: &str, class: AlgorithmClass, category: Option<SecurityCategory>) -> AlgorithmDescriptor {
    descriptor(
        id,
        AlgorithmFamily::KeyEncapsulation,
        class,
        category,
        pqc_core::AlgorithmStatus::Active,
    )
}

fn request(
    family: AlgorithmFamily,
    posture: PolicyPosture,
    minimum_category: Option<SecurityCategory>,
    capabilities: SupportedCapabilities,
) -> CryptographicRequest {
    CryptographicRequest::new(
        family,
        SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm),
        SecurityRequirements::new(posture, minimum_category),
        capabilities,
    )
}

fn kem_request(posture: PolicyPosture) -> CryptographicRequest {
    request(
        AlgorithmFamily::KeyEncapsulation,
        posture,
        None,
        SupportedCapabilities::all(),
    )
}

fn mixed_orchestrator() -> Orchestrator {
    let provider = TestProvider::with_id(
        "provider-a",
        [
            kem("classical-kem", AlgorithmClass::Classical, None),
            kem(
                "ml-kem-768",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
            kem(
                "hybrid-x25519-ml-kem-768",
                AlgorithmClass::Hybrid,
                Some(SecurityCategory::Category3),
            ),
            descriptor(
                "deprecated-kem",
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::Classical,
                Some(SecurityCategory::Category5),
                pqc_core::AlgorithmStatus::Deprecated,
            ),
            descriptor(
                "candidate-kem",
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category5),
                pqc_core::AlgorithmStatus::Candidate,
            ),
        ],
    );
    Orchestrator::new().with_provider(&provider)
}

#[test]
fn classical_request_produces_structured_plan() {
    let orchestrator = mixed_orchestrator();
    let request = request(
        AlgorithmFamily::KeyEncapsulation,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );

    let plan = orchestrator.plan(&request).unwrap();
    assert_eq!(plan.request(), &request);
    assert_eq!(plan.provider_id(), "provider-a");
    assert_eq!(plan.configuration().id().as_str(), "classical-kem");
    assert_eq!(
        plan.configuration().family(),
        AlgorithmFamily::KeyEncapsulation
    );
    assert_eq!(plan.configuration().class(), AlgorithmClass::Classical);
    assert_eq!(
        plan.policy_decision().posture(),
        PolicyPosture::ClassicalOnly
    );
    assert_eq!(plan.policy_decision().minimum_category(), None);
    assert!(
        plan.policy_decision()
            .supported_capabilities()
            .supports(AlgorithmClass::Classical)
    );

    assert!(plan.executable_operations().is_empty());

    let explanation = plan.explanation();
    assert!(explanation.contains("provider `provider-a`"));
    assert!(explanation.contains("active key-encapsulation algorithm `classical-kem`"));
    assert!(explanation.contains("posture classical-only"));
    assert!(explanation.contains("no executable operations"));
    assert!(explanation.contains("does not establish cryptographic security"));
}

#[test]
fn real_provider_plan_exposes_declared_executable_operations() {
    let provider = MlKem768Provider::new();
    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&kem_request(PolicyPosture::PostQuantumPreferred))
        .unwrap();

    assert_eq!(plan.provider_id(), provider.provider_id());
    assert_eq!(plan.configuration().id().as_str(), "ml-kem-768");
    assert_eq!(
        plan.executable_operations(),
        ProviderOperations::none()
            .with(ProviderOperation::KeyGeneration)
            .with(ProviderOperation::EncapsulationKeyImport)
            .with(ProviderOperation::EncapsulationKeyExport)
            .with(ProviderOperation::Encapsulation)
            .with(ProviderOperation::Decapsulation)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::KeyGeneration)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Decapsulation)
    );
    let explanation = plan.explanation();
    assert!(explanation.contains("key-generation"));
    assert!(explanation.contains("decapsulation"));
    assert!(!explanation.contains("no executable operations"));
}

#[test]
fn real_ml_dsa_provider_plan_exposes_signature_operations() {
    let provider = MlDsa65Provider::new();
    let request = request(
        AlgorithmFamily::Signature,
        PolicyPosture::PostQuantumRequired,
        Some(SecurityCategory::Category3),
        SupportedCapabilities::all(),
    );
    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&request)
        .unwrap();

    assert_eq!(plan.provider_id(), "rustcrypto-ml-dsa-65");
    assert_eq!(plan.configuration().id().as_str(), "ml-dsa-65");
    assert_eq!(plan.configuration().family(), AlgorithmFamily::Signature);
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Signing)
    );
    assert!(
        plan.executable_operations()
            .contains(ProviderOperation::Verification)
    );
    assert!(
        !plan
            .executable_operations()
            .contains(ProviderOperation::Encapsulation)
    );
    let explanation = plan.explanation();
    assert!(explanation.contains("signing"));
    assert!(explanation.contains("verification"));
    assert!(!explanation.contains("no executable operations"));
}

#[test]
fn unavailable_real_provider_is_rejected_even_with_declared_operations() {
    let provider = MlKem768Provider::unavailable();
    let error = Orchestrator::new()
        .with_provider(&provider)
        .plan(&kem_request(PolicyPosture::PostQuantumPreferred))
        .unwrap_err();
    assert_eq!(
        error.reasons(),
        &[RejectionReason::ProviderUnavailable {
            provider_id: provider.provider_id().to_owned(),
        }]
    );
}

#[test]
fn capability_discovery_preserves_and_orders_operation_capabilities() {
    let algorithm_z = pqc_core::AlgorithmId::new("z-kem").unwrap();
    let algorithm_a = pqc_core::AlgorithmId::new("a-kem").unwrap();
    let descriptor = ProviderDescriptor::new(
        "provider-a",
        pqc_pqc::ProviderAvailability::Available,
        [
            kem(
                "z-kem",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
            kem(
                "a-kem",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
        ],
    )
    .with_operation_capabilities([
        pqc_pqc::AlgorithmOperationCapabilities::new(
            algorithm_z.clone(),
            ProviderOperations::from_operation(ProviderOperation::KeyGeneration),
        ),
        pqc_pqc::AlgorithmOperationCapabilities::new(
            algorithm_a.clone(),
            ProviderOperations::all(),
        ),
    ]);
    let orchestrator = Orchestrator::new().with_provider_descriptor(descriptor);
    let discovered = orchestrator.discover_capabilities();
    let capabilities = discovered[0].operation_capabilities();
    assert_eq!(capabilities.len(), 2);
    assert_eq!(capabilities[0].algorithm(), &algorithm_a);
    assert_eq!(capabilities[0].operations(), ProviderOperations::all());
    assert_eq!(capabilities[1].algorithm(), &algorithm_z);
    assert_eq!(
        capabilities[1].operations(),
        ProviderOperations::from_operation(ProviderOperation::KeyGeneration)
    );

    let plan = orchestrator
        .plan(&kem_request(PolicyPosture::PostQuantumRequired))
        .unwrap();
    assert_eq!(plan.configuration().id().as_str(), "a-kem");
    assert_eq!(plan.executable_operations(), ProviderOperations::all());
}

#[test]
fn post_quantum_preferred_ranks_post_quantum_ahead_of_hybrid_and_classical() {
    let orchestrator = mixed_orchestrator();
    let plan = orchestrator
        .plan(&kem_request(PolicyPosture::PostQuantumPreferred))
        .unwrap();

    assert_eq!(plan.configuration().id().as_str(), "ml-kem-768");
    assert_eq!(
        plan.policy_decision().posture(),
        PolicyPosture::PostQuantumPreferred
    );
    assert!(plan.explanation().contains("declared category-3"));
}

#[test]
fn hybrid_preferred_selects_declared_hybrid_metadata() {
    let orchestrator = mixed_orchestrator();
    let plan = orchestrator
        .plan(&kem_request(PolicyPosture::HybridPreferred))
        .unwrap();

    assert_eq!(
        plan.configuration().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(plan.configuration().class(), AlgorithmClass::Hybrid);
    assert_eq!(
        plan.policy_decision().posture(),
        PolicyPosture::HybridPreferred
    );
}

#[test]
fn hybrid_preferred_does_not_invent_hybrid_without_declared_metadata() {
    let orchestrator = Orchestrator::new().with_provider(&TestProvider::with_id(
        "provider-a",
        [
            kem("classical-kem", AlgorithmClass::Classical, None),
            kem(
                "ml-kem-768",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
        ],
    ));

    let plan = orchestrator
        .plan(&kem_request(PolicyPosture::HybridPreferred))
        .unwrap();
    assert_eq!(plan.configuration().id().as_str(), "ml-kem-768");
    assert_eq!(plan.configuration().class(), AlgorithmClass::PostQuantum);

    let error = orchestrator
        .plan(&kem_request(PolicyPosture::HybridRequired))
        .unwrap_err();
    assert!(error.reasons().iter().any(|reason| matches!(
        reason,
        RejectionReason::ClassRejectedByPosture {
            class: AlgorithmClass::PostQuantum,
            posture: PolicyPosture::HybridRequired,
            ..
        }
    )));
    assert!(error.reasons().iter().any(|reason| matches!(
        reason,
        RejectionReason::ClassRejectedByPosture {
            class: AlgorithmClass::Classical,
            posture: PolicyPosture::HybridRequired,
            ..
        }
    )));
}

#[test]
fn unavailable_provider_is_rejected_with_explicit_reason() {
    let provider = TestProvider::with_id_and_availability(
        "provider-offline",
        pqc_pqc::ProviderAvailability::Unavailable,
        [kem(
            "ml-kem-768",
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
        )],
    );
    let orchestrator = Orchestrator::new().with_provider(&provider);

    let error = orchestrator
        .plan(&kem_request(PolicyPosture::PostQuantumPreferred))
        .unwrap_err();
    assert_eq!(
        error.reasons(),
        &[RejectionReason::ProviderUnavailable {
            provider_id: "provider-offline".to_owned()
        }]
    );
    assert!(
        error
            .to_string()
            .contains("provider `provider-offline` is unavailable")
    );
}

#[test]
fn deprecated_and_candidate_algorithms_are_rejected_with_explicit_reasons() {
    let provider = TestProvider::with_id(
        "provider-legacy",
        [
            descriptor(
                "legacy-kem",
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::Classical,
                None,
                pqc_core::AlgorithmStatus::Deprecated,
            ),
            descriptor(
                "candidate-kem",
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category5),
                pqc_core::AlgorithmStatus::Candidate,
            ),
        ],
    );
    let orchestrator = Orchestrator::new().with_provider(&provider);

    let error = orchestrator
        .plan(&kem_request(PolicyPosture::PostQuantumPreferred))
        .unwrap_err();
    assert_eq!(
        error.reasons(),
        &[
            RejectionReason::AlgorithmCandidate {
                provider_id: "provider-legacy".to_owned(),
                algorithm: pqc_core::AlgorithmId::new("candidate-kem").unwrap(),
            },
            RejectionReason::AlgorithmDeprecated {
                provider_id: "provider-legacy".to_owned(),
                algorithm: pqc_core::AlgorithmId::new("legacy-kem").unwrap(),
            },
        ]
    );
    assert!(error.to_string().contains("`legacy-kem` is deprecated"));
}

#[test]
fn no_eligible_configuration_reports_every_rejection() {
    let orchestrator = Orchestrator::new().with_provider(&TestProvider::with_id(
        "provider-a",
        [
            descriptor(
                "legacy-kem",
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::Classical,
                None,
                pqc_core::AlgorithmStatus::Deprecated,
            ),
            descriptor(
                "ml-kem-1024",
                AlgorithmFamily::KeyEncapsulation,
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category5),
                pqc_core::AlgorithmStatus::Candidate,
            ),
        ],
    ));

    let error = orchestrator
        .plan(&kem_request(PolicyPosture::HybridRequired))
        .unwrap_err();
    assert_eq!(
        error,
        OrchestrationError::NoEligibleConfiguration {
            family: AlgorithmFamily::KeyEncapsulation,
            posture: PolicyPosture::HybridRequired,
            reasons: vec![
                RejectionReason::AlgorithmDeprecated {
                    provider_id: "provider-a".to_owned(),
                    algorithm: pqc_core::AlgorithmId::new("legacy-kem").unwrap(),
                },
                RejectionReason::AlgorithmCandidate {
                    provider_id: "provider-a".to_owned(),
                    algorithm: pqc_core::AlgorithmId::new("ml-kem-1024").unwrap(),
                },
            ],
        }
    );
}

#[test]
fn unsupported_family_and_empty_registry_are_rejected() {
    let empty = Orchestrator::new();
    let error = empty
        .plan(&kem_request(PolicyPosture::PostQuantumPreferred))
        .unwrap_err();
    assert_eq!(error.reasons(), &[RejectionReason::NoProvidersRegistered]);

    let orchestrator = mixed_orchestrator();
    let hash_request = request(
        AlgorithmFamily::Hash,
        PolicyPosture::PostQuantumPreferred,
        None,
        SupportedCapabilities::all(),
    );
    let error = orchestrator.plan(&hash_request).unwrap_err();
    assert_eq!(
        error.reasons(),
        &[RejectionReason::UnsupportedFamily {
            provider_id: "provider-a".to_owned(),
            family: AlgorithmFamily::Hash,
        }]
    );
}

#[test]
fn caller_capabilities_and_minimum_category_constrain_eligibility() {
    let orchestrator = mixed_orchestrator();

    let classical_only_capabilities = request(
        AlgorithmFamily::KeyEncapsulation,
        PolicyPosture::PostQuantumPreferred,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let plan = orchestrator.plan(&classical_only_capabilities).unwrap();
    assert_eq!(plan.configuration().id().as_str(), "classical-kem");
    assert_eq!(
        plan.policy_decision().posture(),
        PolicyPosture::PostQuantumPreferred
    );

    let no_supported_capabilities = request(
        AlgorithmFamily::KeyEncapsulation,
        PolicyPosture::PostQuantumPreferred,
        None,
        SupportedCapabilities::only([]),
    );
    let error = orchestrator.plan(&no_supported_capabilities).unwrap_err();
    assert!(
        error
            .reasons()
            .iter()
            .any(|reason| matches!(reason, RejectionReason::ClassUnsupportedByCaller { .. }))
    );
    assert!(error.reasons().iter().any(|reason| matches!(
        reason,
        RejectionReason::AlgorithmDeprecated { .. } | RejectionReason::AlgorithmCandidate { .. }
    )));

    let category_five = request(
        AlgorithmFamily::KeyEncapsulation,
        PolicyPosture::PostQuantumRequired,
        Some(SecurityCategory::Category5),
        SupportedCapabilities::all(),
    );
    let error = orchestrator.plan(&category_five).unwrap_err();
    assert!(
        error
            .reasons()
            .contains(&RejectionReason::InsufficientSecurityCategory {
                provider_id: "provider-a".to_owned(),
                algorithm: pqc_core::AlgorithmId::new("ml-kem-768").unwrap(),
                required: SecurityCategory::Category5,
                declared: Some(SecurityCategory::Category3),
            })
    );
    assert!(error.reasons().iter().any(|reason| matches!(
        reason,
        RejectionReason::ClassRejectedByPosture {
            class: AlgorithmClass::Classical,
            posture: PolicyPosture::PostQuantumRequired,
            ..
        }
    )));
}

#[test]
fn missing_declared_category_fails_a_minimum_category_requirement() {
    let orchestrator = Orchestrator::new().with_provider(&TestProvider::with_id(
        "provider-a",
        [kem("classical-kem", AlgorithmClass::Classical, None)],
    ));
    let request = request(
        AlgorithmFamily::KeyEncapsulation,
        PolicyPosture::ClassicalOnly,
        Some(SecurityCategory::Category1),
        SupportedCapabilities::all(),
    );

    let error = orchestrator.plan(&request).unwrap_err();
    assert_eq!(
        error.reasons(),
        &[RejectionReason::InsufficientSecurityCategory {
            provider_id: "provider-a".to_owned(),
            algorithm: pqc_core::AlgorithmId::new("classical-kem").unwrap(),
            required: SecurityCategory::Category1,
            declared: None,
        }]
    );
}

#[test]
fn security_requirements_changing_between_requests_changes_the_plan() {
    let orchestrator = mixed_orchestrator();

    let classical = orchestrator
        .plan(&kem_request(PolicyPosture::ClassicalOnly))
        .unwrap();
    let post_quantum = orchestrator
        .plan(&kem_request(PolicyPosture::PostQuantumRequired))
        .unwrap();
    let hybrid = orchestrator
        .plan(&kem_request(PolicyPosture::HybridPreferred))
        .unwrap();
    let classical_preferred_for_classical_only = orchestrator
        .plan(&request(
            AlgorithmFamily::KeyEncapsulation,
            PolicyPosture::HybridPreferred,
            None,
            SupportedCapabilities::only([AlgorithmClass::Classical]),
        ))
        .unwrap();

    assert_eq!(classical.configuration().id().as_str(), "classical-kem");
    assert_eq!(post_quantum.configuration().id().as_str(), "ml-kem-768");
    assert_eq!(
        hybrid.configuration().id().as_str(),
        "hybrid-x25519-ml-kem-768"
    );
    assert_eq!(
        classical_preferred_for_classical_only
            .configuration()
            .id()
            .as_str(),
        "classical-kem"
    );
}

#[test]
fn planning_is_deterministic_and_independent_of_catalog_and_provider_order() {
    let descriptors = [
        kem(
            "pq-b",
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
        ),
        kem(
            "pq-a",
            AlgorithmClass::PostQuantum,
            Some(SecurityCategory::Category3),
        ),
        kem(
            "hybrid-kem",
            AlgorithmClass::Hybrid,
            Some(SecurityCategory::Category5),
        ),
    ];
    let reversed: Vec<_> = descriptors.iter().rev().cloned().collect();

    let forward =
        Orchestrator::new().with_provider(&TestProvider::with_id("provider-a", descriptors));
    let reversed =
        Orchestrator::new().with_provider(&TestProvider::with_id("provider-a", reversed));

    let request = kem_request(PolicyPosture::PostQuantumPreferred);
    let first = forward.plan(&request).unwrap();
    let second = reversed.plan(&request).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.configuration().id().as_str(), "pq-a");

    for _ in 0..3 {
        assert_eq!(forward.plan(&request).unwrap(), first);
    }

    let shared_a = kem(
        "z-kem",
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
    );
    let shared_b = kem(
        "a-kem",
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
    );
    let providers = [
        ProviderDescriptor::new(
            "provider-a",
            pqc_pqc::ProviderAvailability::Available,
            [shared_a.clone()],
        ),
        ProviderDescriptor::new(
            "provider-b",
            pqc_pqc::ProviderAvailability::Available,
            [shared_b],
        ),
    ];
    let reversed_providers: Vec<_> = providers.iter().rev().cloned().collect();

    let first_provider_order = Orchestrator::new().with_providers(providers.clone());
    let reversed_provider_order = Orchestrator::new().with_providers(reversed_providers);
    let plan_a = first_provider_order.plan(&request).unwrap();
    let plan_b = reversed_provider_order.plan(&request).unwrap();
    assert_eq!(plan_a, plan_b);
    assert_eq!(plan_a.provider_id(), "provider-b");
    assert_eq!(plan_a.configuration().id().as_str(), "a-kem");
}

#[test]
fn capability_discovery_is_canonical_and_preserves_availability() {
    let provider_b = ProviderDescriptor::new(
        "provider-b",
        pqc_pqc::ProviderAvailability::Unavailable,
        [
            kem(
                "z-kem",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
            kem("a-kem", AlgorithmClass::Classical, None),
        ],
    );
    let provider_a = TestProvider::with_id(
        "provider-a",
        [
            kem(
                "m-kem",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
            kem(
                "b-kem",
                AlgorithmClass::PostQuantum,
                Some(SecurityCategory::Category3),
            ),
        ],
    );
    let orchestrator = Orchestrator::new()
        .with_provider_descriptor(provider_b)
        .with_provider(&provider_a);

    let discovered = orchestrator.discover_capabilities();
    assert_eq!(discovered.len(), 2);
    assert_eq!(discovered[0].provider_id(), "provider-a");
    assert_eq!(discovered[1].provider_id(), "provider-b");
    assert!(!discovered[1].availability().is_available());
    let ids: Vec<&str> = discovered[0]
        .descriptors()
        .iter()
        .map(|descriptor| descriptor.id().as_str())
        .collect();
    assert_eq!(ids, vec!["b-kem", "m-kem"]);
    let ids: Vec<&str> = discovered[1]
        .descriptors()
        .iter()
        .map(|descriptor| descriptor.id().as_str())
        .collect();
    assert_eq!(ids, vec!["a-kem", "z-kem"]);
}

#[test]
fn duplicate_provider_identifiers_are_rejected_explicitly() {
    let duplicate_a = ProviderDescriptor::new(
        "provider-a",
        pqc_pqc::ProviderAvailability::Available,
        [kem("classical-kem", AlgorithmClass::Classical, None)],
    );
    let duplicate_b = ProviderDescriptor::new(
        "provider-a",
        pqc_pqc::ProviderAvailability::Available,
        [kem("classical-kem-2", AlgorithmClass::Classical, None)],
    );
    let orchestrator = Orchestrator::new().with_providers([duplicate_a, duplicate_b]);

    let error = orchestrator
        .plan(&kem_request(PolicyPosture::ClassicalOnly))
        .unwrap_err();
    assert_eq!(
        error.reasons(),
        &[RejectionReason::DuplicateProviderId {
            provider_id: "provider-a".to_owned()
        }]
    );
}

#[test]
fn provider_descriptor_captures_provider_adapter_metadata() {
    let provider = TestProvider::with_id(
        "provider-a",
        [kem("classical-kem", AlgorithmClass::Classical, None)],
    );
    let descriptor = provider.provider_descriptor();
    assert_eq!(descriptor.provider_id(), provider.provider_id());
    assert_eq!(descriptor.availability(), provider.availability());
    assert_eq!(descriptor.descriptors(), provider.descriptors());
    assert!(descriptor.operation_capabilities().is_empty());
    assert_eq!(
        descriptor.operations_for(&pqc_core::AlgorithmId::new("classical-kem").unwrap()),
        ProviderOperations::none()
    );
    assert!(
        descriptor
            .descriptor(&pqc_core::AlgorithmId::new("classical-kem").unwrap())
            .is_some()
    );
}

#[test]
fn real_x25519_provider_plan_exposes_key_agreement_operations() {
    let provider = pqc_pqc::x25519::X25519Provider::new();
    let request = request(
        AlgorithmFamily::KeyAgreement,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&request)
        .unwrap();

    assert_eq!(plan.provider_id(), "dalek-x25519");
    assert_eq!(plan.configuration().id().as_str(), "x25519");
    assert_eq!(plan.configuration().family(), AlgorithmFamily::KeyAgreement);
    assert_eq!(plan.configuration().class(), AlgorithmClass::Classical);
    assert_eq!(
        plan.executable_operations(),
        ProviderOperations::none()
            .with(ProviderOperation::KeyGeneration)
            .with(ProviderOperation::KeyAgreementPublicKeyImport)
            .with(ProviderOperation::KeyAgreementPublicKeyExport)
            .with(ProviderOperation::SharedSecretDerivation)
    );
    let explanation = plan.explanation();
    assert!(explanation.contains("key-agreement-public-key-import"));
    assert!(explanation.contains("shared-secret-derivation"));
    assert!(!explanation.contains("encapsulation"));
}

#[test]
fn real_ed25519_provider_plan_exposes_classical_signature_operations() {
    let provider = pqc_pqc::ed25519::Ed25519Provider::new();
    let request = request(
        AlgorithmFamily::Signature,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let plan = Orchestrator::new()
        .with_provider(&provider)
        .plan(&request)
        .unwrap();

    assert_eq!(plan.provider_id(), "dalek-ed25519");
    assert_eq!(plan.configuration().id().as_str(), "ed25519");
    assert_eq!(plan.configuration().family(), AlgorithmFamily::Signature);
    assert_eq!(plan.configuration().class(), AlgorithmClass::Classical);
    assert_eq!(
        plan.executable_operations(),
        ProviderOperations::none()
            .with(ProviderOperation::KeyGeneration)
            .with(ProviderOperation::VerifyingKeyImport)
            .with(ProviderOperation::VerifyingKeyExport)
            .with(ProviderOperation::Signing)
            .with(ProviderOperation::Verification)
    );
    let explanation = plan.explanation();
    assert!(explanation.contains("signing"));
    assert!(explanation.contains("verification"));
    assert!(!explanation.contains("key-agreement"));
}

#[test]
fn real_classical_and_post_quantum_providers_coexist_in_discovery_and_planning() {
    use pqc_pqc::ed25519::Ed25519Provider;
    use pqc_pqc::x25519::X25519Provider;

    let x25519 = X25519Provider::new();
    let ed25519 = Ed25519Provider::new();
    let ml_kem = MlKem768Provider::new();
    let ml_dsa = MlDsa65Provider::new();
    let orchestrator = Orchestrator::new()
        .with_provider(&x25519)
        .with_provider(&ed25519)
        .with_provider(&ml_kem)
        .with_provider(&ml_dsa);

    let discovered = orchestrator.discover_capabilities();
    assert_eq!(discovered.len(), 4);
    let provider_ids: Vec<&str> = discovered
        .iter()
        .map(ProviderDescriptor::provider_id)
        .collect();
    assert_eq!(
        provider_ids,
        vec![
            "dalek-ed25519",
            "dalek-x25519",
            "rustcrypto-ml-dsa-65",
            "rustcrypto-ml-kem-768"
        ]
    );

    let classical_key_agreement = request(
        AlgorithmFamily::KeyAgreement,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    assert_eq!(
        orchestrator
            .plan(&classical_key_agreement)
            .unwrap()
            .configuration()
            .id()
            .as_str(),
        "x25519"
    );

    let classical_signature = request(
        AlgorithmFamily::Signature,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    assert_eq!(
        orchestrator
            .plan(&classical_signature)
            .unwrap()
            .configuration()
            .id()
            .as_str(),
        "ed25519"
    );

    let post_quantum_signature = request(
        AlgorithmFamily::Signature,
        PolicyPosture::PostQuantumRequired,
        Some(SecurityCategory::Category3),
        SupportedCapabilities::all(),
    );
    assert_eq!(
        orchestrator
            .plan(&post_quantum_signature)
            .unwrap()
            .configuration()
            .id()
            .as_str(),
        "ml-dsa-65"
    );

    let post_quantum_kem = kem_request(PolicyPosture::PostQuantumRequired);
    assert_eq!(
        orchestrator
            .plan(&post_quantum_kem)
            .unwrap()
            .configuration()
            .id()
            .as_str(),
        "ml-kem-768"
    );
}

#[test]
fn unavailable_real_classical_providers_are_rejected() {
    let key_agreement_request = request(
        AlgorithmFamily::KeyAgreement,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let unavailable_x25519 = pqc_pqc::x25519::X25519Provider::unavailable();
    assert_eq!(
        Orchestrator::new()
            .with_provider(&unavailable_x25519)
            .plan(&key_agreement_request)
            .unwrap_err()
            .reasons(),
        &[RejectionReason::ProviderUnavailable {
            provider_id: "dalek-x25519".to_owned(),
        }]
    );

    let signature_request = request(
        AlgorithmFamily::Signature,
        PolicyPosture::ClassicalOnly,
        None,
        SupportedCapabilities::only([AlgorithmClass::Classical]),
    );
    let unavailable_ed25519 = pqc_pqc::ed25519::Ed25519Provider::unavailable();
    assert_eq!(
        Orchestrator::new()
            .with_provider(&unavailable_ed25519)
            .plan(&signature_request)
            .unwrap_err()
            .reasons(),
        &[RejectionReason::ProviderUnavailable {
            provider_id: "dalek-ed25519".to_owned(),
        }]
    );
}
