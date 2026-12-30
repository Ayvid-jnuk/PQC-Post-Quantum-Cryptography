//! Integration tests for core value objects and metadata types.

use std::str::FromStr;

use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, AlgorithmId, AlgorithmStatus, CoreError,
    DataClassification, PolicyPosture, RetentionHorizon, SecurityCategory, SecurityContext,
};

#[test]
fn valid_algorithm_ids_are_accepted() {
    for id in ["a", "ml-kem-768", "x25519", "hybrid-x25519-ml-kem-768"] {
        let parsed = AlgorithmId::new(id);
        assert!(parsed.is_ok(), "expected {id:?} to be accepted");
        assert_eq!(parsed.unwrap().as_str(), id);
    }

    let longest = "a".repeat(AlgorithmId::MAX_LEN);
    assert_eq!(
        AlgorithmId::new(longest.clone()).unwrap().as_str(),
        longest.as_str()
    );
}

#[test]
fn invalid_algorithm_ids_are_rejected() {
    let too_long = "a".repeat(AlgorithmId::MAX_LEN + 1);
    for id in [
        "",
        "ML-KEM-768",
        "ml_kem_768",
        "ml kem 768",
        "ml-kem-768!",
        "ml-kem-é",
        too_long.as_str(),
    ] {
        let result = AlgorithmId::new(id);
        assert!(
            matches!(result, Err(CoreError::InvalidAlgorithmId { .. })),
            "expected {id:?} to be rejected, got {result:?}"
        );
    }
}

#[test]
fn algorithm_id_conversions_agree() {
    let from_str = AlgorithmId::from_str("ml-kem-768").unwrap();
    let try_from = AlgorithmId::try_from("ml-kem-768").unwrap();
    let new = AlgorithmId::new("ml-kem-768").unwrap();

    assert_eq!(from_str, try_from);
    assert_eq!(from_str, new);
    assert_eq!(new.as_ref(), "ml-kem-768");
    assert_eq!(new.to_string(), "ml-kem-768");
}

#[test]
fn security_categories_round_trip() {
    for (level, expected) in (1_u8..=5).zip(SecurityCategory::ALL) {
        assert_eq!(SecurityCategory::try_from(level).unwrap(), expected);
        assert_eq!(expected.level(), level);
        assert_eq!(expected.to_string(), format!("category-{level}"));
    }

    for invalid in [0_u8, 6, 255] {
        assert_eq!(
            SecurityCategory::try_from(invalid),
            Err(CoreError::InvalidSecurityCategory(invalid))
        );
    }
}

#[test]
fn postures_allow_only_their_declared_classes() {
    use AlgorithmClass::{Classical, Hybrid, PostQuantum};

    for class in [Classical, Hybrid, PostQuantum] {
        assert_eq!(
            PolicyPosture::ClassicalOnly.allows(class),
            class == Classical
        );
        assert!(PolicyPosture::PostQuantumPreferred.allows(class));
        assert!(PolicyPosture::HybridPreferred.allows(class));
        assert_eq!(
            PolicyPosture::PostQuantumRequired.allows(class),
            class == PostQuantum
        );
        assert_eq!(PolicyPosture::HybridRequired.allows(class), class == Hybrid);
    }
}

#[test]
fn descriptor_exposes_declared_metadata() {
    let id = AlgorithmId::new("ml-kem-768").unwrap();
    let descriptor = AlgorithmDescriptor::new(
        id.clone(),
        AlgorithmFamily::KeyEncapsulation,
        AlgorithmClass::PostQuantum,
        Some(SecurityCategory::Category3),
        AlgorithmStatus::Active,
    );

    assert_eq!(descriptor.id(), &id);
    assert_eq!(descriptor.family(), AlgorithmFamily::KeyEncapsulation);
    assert_eq!(descriptor.class(), AlgorithmClass::PostQuantum);
    assert_eq!(descriptor.category(), Some(SecurityCategory::Category3));
    assert_eq!(descriptor.status(), AlgorithmStatus::Active);
    assert!(descriptor.status().is_selectable());
    assert!(!AlgorithmStatus::Candidate.is_selectable());
    assert!(!AlgorithmStatus::Deprecated.is_selectable());
}

#[test]
fn context_exposes_caller_inputs() {
    let context =
        SecurityContext::new(DataClassification::Confidential, RetentionHorizon::LongTerm);

    assert_eq!(context.classification(), DataClassification::Confidential);
    assert_eq!(context.retention(), RetentionHorizon::LongTerm);
}
