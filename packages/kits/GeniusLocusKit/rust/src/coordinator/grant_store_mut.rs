//! `EstateCoordinator::grant_store_mut`: Mutably borrow the `GrantStore` for `handle`, or `None`
//! for a stale handle.

use super::*;

impl EstateCoordinator {
    /// Mutably borrow the `GrantStore` for `handle`, or `None` for a stale handle.
    ///
    /// Used by tests and internal enforcement paths that need to write to the
    /// store (budget debit, direct insertion in federation tests). Not needed
    /// on the normal verb surface — verbs route through their dedicated methods.
    pub fn grant_store_mut(&mut self, handle: &EstateHandle) -> Option<&mut GrantStore> {
        self.grant_stores.get_mut(handle)
    }
}
