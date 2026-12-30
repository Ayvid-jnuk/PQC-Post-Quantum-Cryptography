//! Integration tests for caller-facing cryptographic request vocabulary.

use pqc_core::{
    AlgorithmClass, AlgorithmFamily, CryptographicRequest, DataClassification, PolicyPosture,
    RetentionHorizon, SecurityCategory, SecurityContext, SecurityRequirements,
    SupportedCapabilities,
};

#[test]
fn request_exposes_caller_inputs() {
    let context = SecurityContext::new(DataClassification::Restricted, RetentionHorizon::Archive);
    let requirements = SecurityRequirements::new(
        PolicyPosture::HybridPreferred,
        Some(SecurityCategory::Category3),
    );
    let capabilities =
        SupportedCapabilities::only([AlgorithmClass::Hybrid, AlgorithmClass::Classical]);

    let request = CryptographicRequest::new(
        AlgorithmFamily::KeyEncapsulation,
        context,
        requirements,
        capabilities.clone(),
    );

    assert_eq!(request.family(), AlgorithmFamily::KeyEncapsulation);
    assert_eq!(request.context(), &context);
    assert_eq!(request.classification(), DataClassification::Restricted);
    assert_eq!(request.retention(), RetentionHorizon::Archive);
    assert_eq!(request.security_requirements(), requirements);
    assert_eq!(
        request.security_requirements().posture(),
        PolicyPosture::HybridPreferred
    );
    assert_eq!(
        request.security_requirements().minimum_category(),
        Some(SecurityCategory::Category3)
    );
    assert_eq!(request.supported_capabilities(), &capabilities);
}

#[test]
fn supported_capabilities_are_canonical_and_queryable() {
    let capabilities = SupportedCapabilities::only([
        AlgorithmClass::PostQuantum,
        AlgorithmClass::Classical,
        AlgorithmClass::PostQuantum,
    ]);
    assert_eq!(
        capabilities.classes(),
        &[AlgorithmClass::Classical, AlgorithmClass::PostQuantum]
    );
    assert!(capabilities.supports(AlgorithmClass::Classical));
    assert!(capabilities.supports(AlgorithmClass::PostQuantum));
    assert!(!capabilities.supports(AlgorithmClass::Hybrid));
    assert!(!capabilities.is_empty());

    let all = SupportedCapabilities::all();
    assert!(all.supports(AlgorithmClass::Classical));
    assert!(all.supports(AlgorithmClass::PostQuantum));
    assert!(all.supports(AlgorithmClass::Hybrid));

    let empty = SupportedCapabilities::only([]);
    assert!(empty.is_empty());
    assert!(!empty.supports(AlgorithmClass::Classical));
}

#[test]
fn hybrid_preferred_posture_reports_hybrid_ranking() {
    assert_eq!(
        PolicyPosture::HybridPreferred.to_string(),
        "hybrid-preferred"
    );
    for class in [
        AlgorithmClass::Classical,
        AlgorithmClass::PostQuantum,
        AlgorithmClass::Hybrid,
    ] {
        assert!(PolicyPosture::HybridPreferred.allows(class));
    }
}
