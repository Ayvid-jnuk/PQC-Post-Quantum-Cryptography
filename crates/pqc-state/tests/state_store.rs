//! Integration tests for key lifecycle state and the in-memory state store.

use std::str::FromStr;

use pqc_core::AlgorithmId;
use pqc_state::{KeyId, KeyRecord, KeyStatus, MemoryStateStore, StateError, StateStore};

fn algorithm() -> AlgorithmId {
    AlgorithmId::new("ml-kem-768").unwrap()
}

fn key_id(value: &str) -> KeyId {
    KeyId::new(value).unwrap()
}

fn record(id: &str) -> KeyRecord {
    KeyRecord::new(key_id(id), algorithm(), 1_000)
}

#[test]
fn valid_key_ids_are_accepted() {
    for id in ["primary", "key-2026.01", "tenant:alpha_key"] {
        let parsed = KeyId::from_str(id);
        assert!(parsed.is_ok(), "expected {id:?} to be accepted");
        assert_eq!(parsed.unwrap().as_str(), id);
    }
}

#[test]
fn invalid_key_ids_are_rejected() {
    let too_long = "k".repeat(KeyId::MAX_LEN + 1);
    for id in ["", "has space", "slash/name", "emoji-🔑", too_long.as_str()] {
        assert!(
            matches!(KeyId::new(id), Err(StateError::InvalidKeyId { .. })),
            "expected {id:?} to be rejected"
        );
    }
}

#[test]
fn key_id_conversions_agree() {
    let from_str = KeyId::from_str("primary").unwrap();
    let try_from = KeyId::try_from("primary").unwrap();
    let new = KeyId::new("primary").unwrap();

    assert_eq!(from_str, try_from);
    assert_eq!(from_str, new);
    assert_eq!(new.as_ref(), "primary");
    assert_eq!(new.to_string(), "primary");
}

#[test]
fn lifecycle_transition_matrix_is_enforced() {
    use KeyStatus::{Active, Compromised, Destroyed, Pending, Retired};

    let allowed = [
        (Pending, Active),
        (Pending, Compromised),
        (Pending, Destroyed),
        (Active, Retired),
        (Active, Compromised),
        (Active, Destroyed),
        (Retired, Compromised),
        (Retired, Destroyed),
        (Compromised, Destroyed),
    ];
    let all = [Pending, Active, Retired, Compromised, Destroyed];

    for from in all {
        for to in all {
            assert_eq!(
                from.can_transition_to(to),
                allowed.contains(&(from, to)),
                "unexpected transition result for {from} -> {to}"
            );
        }
    }

    assert!(Destroyed.is_terminal());
    assert!(!Compromised.is_terminal());
    assert!(Active.is_usable());
    assert!(!Retired.is_usable());
}

#[test]
fn record_status_and_expiry_updates_are_validated() {
    let pending = record("primary");
    assert_eq!(pending.status(), KeyStatus::Pending);
    assert_eq!(pending.expires_at_epoch_secs(), None);

    let active = pending.clone().with_status(KeyStatus::Active).unwrap();
    assert_eq!(active.status(), KeyStatus::Active);
    assert!(matches!(
        active.clone().with_status(KeyStatus::Pending),
        Err(StateError::InvalidTransition { .. })
    ));

    let with_expiry = pending.clone().with_expiry(2_000).unwrap();
    assert_eq!(with_expiry.expires_at_epoch_secs(), Some(2_000));

    for invalid_expiry in [1_000, 999, 0] {
        assert!(matches!(
            pending.clone().with_expiry(invalid_expiry),
            Err(StateError::InvalidExpiry { .. })
        ));
    }
}

#[test]
fn memory_store_inserts_gets_and_lists_records_in_identifier_order() {
    let mut store = MemoryStateStore::new();
    assert!(store.is_empty());

    let second = record("secondary");
    let first = record("primary");
    store.insert_key(second.clone()).unwrap();
    store.insert_key(first.clone()).unwrap();

    assert_eq!(store.len(), 2);
    assert_eq!(store.get_key(first.id()).unwrap(), Some(first.clone()));
    assert_eq!(store.get_key(&key_id("missing")).unwrap(), None);
    assert_eq!(store.list_keys().unwrap(), vec![first, second]);
}

#[test]
fn memory_store_rejects_duplicate_inserts() {
    let mut store = MemoryStateStore::new();
    let original = record("primary");
    store.insert_key(original.clone()).unwrap();

    assert_eq!(
        store.insert_key(original.clone()),
        Err(StateError::KeyAlreadyExists(key_id("primary")))
    );
    assert_eq!(store.get_key(original.id()).unwrap(), Some(original));
}

#[test]
fn memory_store_updates_valid_lifecycle_transitions() {
    let mut store = MemoryStateStore::new();
    let pending = record("primary");
    store.insert_key(pending.clone()).unwrap();

    let active = pending.clone().with_status(KeyStatus::Active).unwrap();
    store.update_key(active.clone()).unwrap();
    assert_eq!(store.get_key(active.id()).unwrap(), Some(active.clone()));

    let retired = active.clone().with_status(KeyStatus::Retired).unwrap();
    store.update_key(retired.clone()).unwrap();
    assert_eq!(store.get_key(retired.id()).unwrap(), Some(retired));
}

#[test]
fn memory_store_rejects_invalid_transitions_and_immutable_changes() {
    let mut store = MemoryStateStore::new();
    let pending = record("primary");
    store.insert_key(pending.clone()).unwrap();

    let active = pending.clone().with_status(KeyStatus::Active).unwrap();
    store.update_key(active.clone()).unwrap();

    assert_eq!(
        store.update_key(pending.clone()),
        Err(StateError::InvalidTransition {
            from: KeyStatus::Active,
            to: KeyStatus::Pending,
        })
    );

    let changed_algorithm = KeyRecord::new(
        key_id("primary"),
        AlgorithmId::new("ml-dsa-65").unwrap(),
        1_000,
    );
    assert_eq!(
        store.update_key(changed_algorithm),
        Err(StateError::ImmutableMetadata { field: "algorithm" })
    );

    let changed_creation = KeyRecord::new(key_id("primary"), algorithm(), 2_000);
    assert_eq!(
        store.update_key(changed_creation),
        Err(StateError::ImmutableMetadata {
            field: "created_at_epoch_secs"
        })
    );

    let missing = record("missing");
    assert_eq!(
        store.update_key(missing),
        Err(StateError::KeyNotFound(key_id("missing")))
    );
}

#[test]
fn memory_store_deletes_metadata_records_only() {
    let mut store = MemoryStateStore::new();
    let original = record("primary");
    store.insert_key(original.clone()).unwrap();

    assert_eq!(
        store.delete_key_record(original.id()).unwrap(),
        Some(original.clone())
    );
    assert_eq!(store.delete_key_record(original.id()).unwrap(), None);
    assert!(store.is_empty());
    assert_eq!(store.get_key(original.id()).unwrap(), None);
}
