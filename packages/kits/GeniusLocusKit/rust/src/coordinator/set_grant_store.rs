//! `EstateCoordinator::set_grant_store`: Replace the grant store for an already-registered estate.

use super::*;

impl EstateCoordinator {
    /// Replace the grant store for an already-registered estate.
    ///
    /// Hydration uses this to bind authorization checks to the hydrated
    /// backing storage that now contains replicated grant rows.
    pub(crate) fn set_grant_store(&mut self, handle: EstateHandle, grant_store: GrantStore) {
        self.grant_stores.insert(handle, grant_store);
    }
}
