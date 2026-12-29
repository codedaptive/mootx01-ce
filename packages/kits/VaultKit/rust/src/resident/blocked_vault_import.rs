//! `BlockedVaultImport`: one entry on the operator's list of vault imports to
//! look at.

use super::blocked_vault_import_reason::BlockedVaultImportReason;

/// One entry on the operator's list of vault imports to look at
/// (`VaultResidentService::blocked_imports`), with its `reason`. Only a screen
/// rejection holds export to its path; a note imported without a usable stamp
/// holds nothing. This is not a conflict record. Each event is recorded once,
/// with its path and detection time only, never the note text, and the list is
/// never cleared automatically.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedVaultImport {
    /// Vault-relative path of the note (e.g. "Projects/Sprint.md").
    pub vault_path: String,
    /// When the resident detected the event, in epoch milliseconds from the
    /// injected `ResidentClock`.
    pub detected_at: i64,
    /// Why the note is on the list.
    pub reason: BlockedVaultImportReason,
}

impl BlockedVaultImport {
    /// Record a screen-rejected note's path and detection time without
    /// retaining its text.
    pub fn new(vault_path: String, detected_at: i64) -> Self {
        Self::with_reason(vault_path, detected_at, BlockedVaultImportReason::ScreenRejected)
    }

    /// Record a note's path, detection time and reason without retaining its text.
    pub fn with_reason(vault_path: String, detected_at: i64, reason: BlockedVaultImportReason) -> Self {
        Self { vault_path, detected_at, reason }
    }
}
