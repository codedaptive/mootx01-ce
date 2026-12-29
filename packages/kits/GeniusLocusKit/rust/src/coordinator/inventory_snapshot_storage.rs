//! `EstateCoordinator::inventory_snapshot_storage`: Return the storage registered with a live
//! estate for a consistent inventory capture.

use super::*;

impl EstateCoordinator {
    /// Return the storage registered with a live estate for a consistent
    /// inventory capture. The storage is the same Arc supplied by the estate's
    /// `DrawerStore`; callers must not construct a parallel backend connection.
    pub fn inventory_snapshot_storage(
        &self,
        handle: &EstateHandle,
    ) -> Result<Arc<dyn Storage>, GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.storages
            .get(handle)
            .map(Arc::clone)
            .ok_or(GeniusLocusKitError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            })
    }
}
