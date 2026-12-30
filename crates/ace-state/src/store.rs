use std::collections::BTreeMap;

use crate::{KeyId, KeyRecord, StateError};

/// Persistence contract for key metadata records.
///
/// Implementations store only [`KeyRecord`] metadata. They must enforce the
/// lifecycle rules from [`crate::KeyStatus`] on updates and reject changes to
/// immutable fields (`id`, `algorithm`, and `created_at_epoch_secs`).
///
/// Methods return [`Result`] so durable backends can report storage failures
/// in the future. The trait does not yet define transactions, concurrency,
/// durability, or access control; those require a dedicated design.
pub trait StateStore {
    /// Inserts a new record. Fails if the identifier already exists.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::KeyAlreadyExists`] for a duplicate identifier, or
    /// a backend-specific error.
    fn insert_key(&mut self, record: KeyRecord) -> Result<(), StateError>;

    /// Returns the record for `id`, or `None` if it is absent.
    ///
    /// # Errors
    ///
    /// Returns a backend-specific error.
    fn get_key(&self, id: &KeyId) -> Result<Option<KeyRecord>, StateError>;

    /// Replaces an existing record after validating lifecycle and immutability.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::KeyNotFound`] if the record does not exist,
    /// [`StateError::InvalidTransition`] for a disallowed status change,
    /// [`StateError::ImmutableMetadata`] for a changed immutable field, or a
    /// backend-specific error.
    fn update_key(&mut self, record: KeyRecord) -> Result<(), StateError>;

    /// Deletes the metadata record for `id` and returns it if it existed.
    ///
    /// This removes metadata only. It is not key destruction and provides no
    /// cryptographic erasure guarantee.
    ///
    /// # Errors
    ///
    /// Returns a backend-specific error.
    fn delete_key_record(&mut self, id: &KeyId) -> Result<Option<KeyRecord>, StateError>;

    /// Returns all records ordered by identifier.
    ///
    /// # Errors
    ///
    /// Returns a backend-specific error.
    fn list_keys(&self) -> Result<Vec<KeyRecord>, StateError>;
}

/// Deterministic in-memory reference implementation of [`StateStore`].
///
/// The store is not durable, not shared between processes, and not protected
/// against a local attacker. It exists for tests, examples, and local
/// prototypes only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryStateStore {
    keys: BTreeMap<KeyId, KeyRecord>,
}

impl MemoryStateStore {
    /// Creates an empty store.
    pub const fn new() -> Self {
        Self {
            keys: BTreeMap::new(),
        }
    }

    /// Returns the number of metadata records in the store.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Returns `true` if the store contains no metadata records.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

impl StateStore for MemoryStateStore {
    fn insert_key(&mut self, record: KeyRecord) -> Result<(), StateError> {
        if self.keys.contains_key(record.id()) {
            return Err(StateError::KeyAlreadyExists(record.id().clone()));
        }
        self.keys.insert(record.id().clone(), record);
        Ok(())
    }

    fn get_key(&self, id: &KeyId) -> Result<Option<KeyRecord>, StateError> {
        Ok(self.keys.get(id).cloned())
    }

    fn update_key(&mut self, record: KeyRecord) -> Result<(), StateError> {
        let previous = self
            .keys
            .get(record.id())
            .ok_or_else(|| StateError::KeyNotFound(record.id().clone()))?;

        if previous.algorithm() != record.algorithm() {
            return Err(StateError::ImmutableMetadata { field: "algorithm" });
        }
        if previous.created_at_epoch_secs() != record.created_at_epoch_secs() {
            return Err(StateError::ImmutableMetadata {
                field: "created_at_epoch_secs",
            });
        }
        if previous.status() != record.status()
            && !previous.status().can_transition_to(record.status())
        {
            return Err(StateError::InvalidTransition {
                from: previous.status(),
                to: record.status(),
            });
        }

        self.keys.insert(record.id().clone(), record);
        Ok(())
    }

    fn delete_key_record(&mut self, id: &KeyId) -> Result<Option<KeyRecord>, StateError> {
        Ok(self.keys.remove(id))
    }

    fn list_keys(&self) -> Result<Vec<KeyRecord>, StateError> {
        Ok(self.keys.values().cloned().collect())
    }
}
