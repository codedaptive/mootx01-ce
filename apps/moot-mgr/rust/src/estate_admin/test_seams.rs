// Test-only seams on `EstateAdmin` for the lib's unit tests (`cfg(test)`): the retained
// storage, and a hosted row recorded without opening an estate.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateKind;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};

use super::raw_values::uuid_string;
use super::{EstateAdmin, Provenance};
use crate::admin_payloads::EstateBackendKind;

impl EstateAdmin {
    /// Return the storage retained for a provisioned estate, or `None` for an unknown UUID.
    #[cfg(test)]
    pub(crate) fn backing_storage(&self, uuid: &str) -> Option<Arc<dyn Storage>> {
        self.hosted.get(uuid).map(|prov| Arc::clone(&prov.storage))
    }

    /// Record a hosted row without opening an estate, for payload and route tests.
    /// The coordinator has no mount state for this handle, so `payload()` reports
    /// "mounted" through its default; quiesce and drain return `EngineFailure`.
    /// Absent `storage`, use InMemoryStorage with this engine's cache config.
    /// Return the uppercase hyphenated key used by the payload and lifecycle verbs.
    #[cfg(test)]
    pub(crate) fn host_row_for_test(
        &mut self,
        estate_name: &str,
        kind: EstateKind,
        backend: EstateBackendKind,
        storage: Option<Arc<dyn Storage>>,
    ) -> String {
        let estate_id = uuid::Uuid::new_v4();
        let handle = EstateHandle::new(*estate_id.as_bytes(), 1, 10)
            .expect("the test zoom window is valid");
        let storage = storage.unwrap_or_else(|| {
            let mut config = EstateConfiguration::new(estate_id, BackendConfiguration::InMemory);
            config.cache_config = self.cache_config.clone();
            Arc::new(InMemoryStorage::new(config))
        });
        let key = uuid_string(&handle);
        self.hosted.insert(
            key.clone(),
            Provenance {
                handle,
                storage,
                kind,
                backend,
                estate_name: estate_name.to_string(),
            },
        );
        key
    }
}
