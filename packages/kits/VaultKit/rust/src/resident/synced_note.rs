//! `SyncedNote`: a lineage's last agreed state between estate and vault.

/// The state the estate and the vault last agreed on for one lineage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncedNote {
    /// The believed drawer's content at agreement.
    pub estate_content: String,
    /// The vault-relative path the lineage is synced at.
    pub vault_path: String,
    /// The vault file's text at agreement.
    pub vault_text: String,
}
