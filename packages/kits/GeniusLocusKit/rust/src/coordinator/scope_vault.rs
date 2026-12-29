//! `EstateCoordinator::scope_vault`: Borrow the `ScopeKeyVault` for `handle`, or `None` for a stale
//! handle.

use super::*;

impl EstateCoordinator {
    /// Borrow the `ScopeKeyVault` for `handle`, or `None` for a stale handle.
    pub fn scope_vault(&self, handle: &EstateHandle) -> Option<&ScopeKeyVault> {
        self.scope_vaults.get(handle)
    }
}
