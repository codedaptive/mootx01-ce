//! `ResidentExportedNote`: one note a resident export rendered.

use uuid::Uuid;

/// One note a resident export rendered: its lineage, its vault-relative path,
/// the exact text written there, and the estate body it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ResidentExportedNote {
    pub(super) lineage_id: Uuid,
    pub(super) vault_path: String,
    pub(super) text: String,
    pub(super) estate_content: String,
}
