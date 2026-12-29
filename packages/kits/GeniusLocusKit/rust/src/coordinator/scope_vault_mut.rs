//! `EstateCoordinator::scope_vault_mut`: Mutably borrow the `ScopeKeyVault` for `handle`, or `None`
//! for a stale handle.

use super::*;

impl EstateCoordinator {
    /// Mutably borrow the `ScopeKeyVault` for `handle`, or `None` for a stale handle.
    ///
    /// Used by tests that need to simulate vault-key loss (mode-1 custody gate).
    pub fn scope_vault_mut(&mut self, handle: &EstateHandle) -> Option<&mut ScopeKeyVault> {
        self.scope_vaults.get_mut(handle)
    }
}
