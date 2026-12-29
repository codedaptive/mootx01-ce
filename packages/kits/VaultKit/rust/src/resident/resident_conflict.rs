//! `ResidentConflict`: a conflict event the resident service reports.

use uuid::Uuid;

/// A conflict event whose estate version remains authoritative: a note changed on
/// both sides since its last sync, or an edit to a previously synced vault path
/// left behind when an export moved its lineage. A human rename or copy keeping
/// `moot_id` at a new path is a vault-side change, not a conflict unless the estate
/// body also changed, and it never moves the lineage's synced path, so a later
/// vault-only edit to either file imports. Conflicting vault text is not
/// imported. For a double change on an exportable drawer the caller writes the
/// estate version through the export privacy fence; a non-exportable version
/// stays out of the vault. The event is retained even if a write-back fails. The
/// caller surfaces it; it is never silently discarded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidentConflict {
    /// The estate drawer lineage whose content won the conflict.
    pub lineage_id: Uuid,
    /// Vault-relative path of the contested note (e.g. "Projects/Sprint.md").
    pub vault_path: String,
    /// The authoritative estate body at detection. It reaches the vault only through
    /// the export, so only when the drawer is exportable; otherwise it is kept in
    /// process.
    pub estate_content: String,
    /// When the conflict was detected, in epoch milliseconds from the injected
    /// `ResidentClock`.
    pub detected_at: i64,
}

impl ResidentConflict {
    pub fn new(lineage_id: Uuid, vault_path: String, estate_content: String, detected_at: i64) -> Self {
        Self { lineage_id, vault_path, estate_content, detected_at }
    }
}
