//! `EstateCoordinator::grant_store`: Borrow the `GrantStore` for `handle`, or `None` for a stale
//! handle.

use super::*;

impl EstateCoordinator {
    /// Borrow the `GrantStore` for `handle`, or `None` for a stale handle.
    pub fn grant_store(&self, handle: &EstateHandle) -> Option<&GrantStore> {
        self.grant_stores.get(handle)
    }
}
