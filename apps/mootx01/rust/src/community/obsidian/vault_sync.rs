//! `VaultSync`: the vault sync service the Obsidian coordinator starts and
//! stops (Swift wraps VaultKit's `VaultResidentService`).
//!
//! No test file of its own: a plain trait with no behaviour; the coordinator's
//! tests drive it through `FakeVaultSync` in
//! test_support/community/obsidian/fake_vault_sync.rs.

use std::path::Path;

/// One vault's two-way sync between the vault folder and the estate.
pub trait VaultSync: Send + Sync {
    /// Runs the startup resync over `vault`, then keeps watching it. `Err`
    /// holds why the service cannot start, such as a vault that is gone.
    fn start(&self, vault: &Path) -> Result<(), String>;

    /// Stops the running service; nothing happens when none is running.
    fn stop(&self);
}
