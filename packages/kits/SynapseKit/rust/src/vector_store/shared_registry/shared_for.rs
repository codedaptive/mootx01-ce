//! `VectorStore`: the shared store per storage: `shared_for`, `open_shared` and the entry count.

use super::*;


impl VectorStore {
    /// The one `VectorStore` for `storage`: the same instance for every
    /// caller holding the same storage object, and a new default-tuned one
    /// the first time, or after the previous store for that storage has been
    /// dropped. This and `open_shared` are the only production paths to a
    /// store; the direct constructors are compiled only for tests and the
    /// `test-support` feature.
    ///
    /// The storage must be one object for the life of the store: the
    /// registry keys on the address of the object behind the `Arc`, so a
    /// caller that wraps a fresh storage object per call gets a fresh store
    /// per call.
    ///
    /// The registry holds the store weakly: it stays alive only as long as a
    /// caller holds the returned `Arc`.
    ///
    /// A storage has one store and a store has one sidecar. A caller asking
    /// for a sidecar different from the one the live store was opened with
    /// (compared as lexically normalised absolute paths, so `/x/./y` and
    /// `/x/y` are one sidecar) is refused with `SynapseKitError::StoreConfigurationMismatch` rather
    /// than handed a store configured differently from what it asked for.
    pub fn shared_for(
        storage: Arc<dyn Storage>,
        sidecar_path: Option<PathBuf>,
    ) -> Result<Arc<VectorStore>, SynapseKitError> {
        let key = storage_key(&storage);
        // A poisoned lock means another opener panicked mid-insert; the map
        // itself holds only weak handles and is still consistent.
        let mut registry = shared_registry().lock().unwrap_or_else(|p| p.into_inner());
        registry.retain(|_, entry| entry.store.strong_count() > 0);
        if let Some(entry) = registry.get(&key) {
            if let Some(store) = entry.store.upgrade() {
                if sidecar_identity(entry.sidecar_path.as_deref()) != sidecar_identity(sidecar_path.as_deref()) {
                    return Err(SynapseKitError::StoreConfigurationMismatch(format!(
                        "the store for this storage was opened with sidecar {:?}; this opener asked for {:?}",
                        entry.sidecar_path, sidecar_path
                    )));
                }
                return Ok(store);
            }
        }
        let store = Arc::new(VectorStore::new_with_default_tuning(storage, sidecar_path.clone()));
        registry.insert(key, SharedEntry { store: Arc::downgrade(&store), sidecar_path });
        Ok(store)
    }

    pub fn open_shared(storage: Arc<dyn Storage>) -> Result<Arc<VectorStore>, SynapseKitError> {
        let schema = Self::schema_declaration();
        storage.open(&schema).map_err(SynapseKitError::SchemaStoreFailed)?;
        Self::shared_for(storage, None)
    }

    /// Number of entries in the registry after sweeping the dead ones. Lets
    /// the in-crate tests check the registry does not grow with released
    /// stores.
    #[cfg(test)]
    pub(crate) fn shared_registry_entry_count() -> usize {
        let mut registry = shared_registry().lock().unwrap_or_else(|p| p.into_inner());
        registry.retain(|_, entry| entry.store.strong_count() > 0);
        registry.len()
    }
}
