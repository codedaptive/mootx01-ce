//! `EstateCoordinator::registry`: Crate-internal access to the registry for the hydration module.

use super::*;

impl EstateCoordinator {
    /// Crate-internal access to the registry for the hydration module.
    /// The hydration path needs to check for duplicates and insert a
    /// pre-opened `Estate` directly (bypassing the DrawerStore layer).
    pub(crate) fn registry(&self) -> &HashMap<EstateHandle, Estate> {
        &self.registry
    }
}
