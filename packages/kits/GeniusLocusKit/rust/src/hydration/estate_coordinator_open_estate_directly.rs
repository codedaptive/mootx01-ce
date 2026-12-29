// hydration/estate_coordinator_open_estate_directly.rs — `EstateCoordinator::open_estate_directly`: registers an
// already-opened estate and its backing storage.

use std::sync::Arc;

use locus_kit::estate::Estate;
use persistence_kit::storage::Storage;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::grants::GrantStore;
use crate::handle::EstateHandle;
impl EstateCoordinator {
    /// Register an already-opened `Estate` (and its backing storage) with the
    /// coordinator.
    ///
    /// Used by `open_hydrating` to admit a hydrated estate without going
    /// through the DrawerStore + Estate::open path a second time.
    ///
    /// The caller passes the backing storage retained before `Estate::open`.
    /// Registering it in `storages[handle]` lets `request_matrix_refresh` create
    /// a `MatrixRefreshWorker` that loads the persisted generation from
    /// `matrix_cells` and folds forward (or fully rebuilds when none exists).
    /// Without that entry, `request_matrix_refresh` fails with
    /// "estate has no registered storage", while `rebuild_derived_accelerators`
    /// takes its bare in-memory `full_rebuild` branch. This helper also opens
    /// and registers a `GrantStore` on the same hydrated storage.
    pub fn open_estate_directly(
        &mut self,
        estate: Estate,
        storage: Arc<dyn Storage>,
        zoom_window_low: i64,
        zoom_window_high: i64,
    ) -> Result<EstateHandle, GeniusLocusKitError> {
        use crate::handle::EstateUuid;
        let estate_uuid: EstateUuid = estate.estate_uuid().into_bytes();
        let handle = EstateHandle::new(estate_uuid, zoom_window_low, zoom_window_high)
            .map_err(|_| GeniusLocusKitError::InvalidManifest {
                key: "estate_uuid".to_string(),
                detail: "could not construct EstateHandle from hydrated estate UUID".to_string(),
            })?;
        if self.registry().contains_key(&handle) {
            return Err(GeniusLocusKitError::DuplicateEstate { estate_uuid });
        }
        self.register_estate(handle, estate);
        let grant_store = GrantStore::existing(Arc::clone(&storage))
            .map_err(|e| GeniusLocusKitError::InvalidManifest {
                key: "grants".to_string(),
                detail: format!("could not open hydrated grant store: {e}"),
            })?;
        self.set_grant_store(handle, grant_store);
        self.storages.insert(handle, storage);
        Ok(handle)
    }
}
