//! `EstateCoordinator::migration_storage`: Narrow host seams for separately compiled historical
//! migrations.

use super::*;

impl EstateCoordinator {
    /// Narrow host seams for separately compiled historical migrations.
    #[doc(hidden)]
    pub fn migration_storage(&self, handle: &EstateHandle) -> Option<Arc<dyn Storage>> {
        self.storages.get(handle).map(Arc::clone)
    }
}
