//! `BlockedVaultDeletion`: a vault deletion reported, not applied.

/// A vault deletion that was detected but not applied to the estate.
/// The caller reports these rather than auto-erasing estate content
/// (vault deletions are never authoritative over the estate per policy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedVaultDeletion {
    /// Vault-relative path that was removed from the vault.
    pub vault_path: String,
    /// When the deletion was detected, in epoch milliseconds from the injected
    /// `ResidentClock`.
    pub detected_at: i64,
}

impl BlockedVaultDeletion {
    pub fn new(vault_path: String, detected_at: i64) -> Self {
        Self { vault_path, detected_at }
    }
}
