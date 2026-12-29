//! `VaultExportManifestEntry`: one file's stamp in the vault export manifest.
//! Its constructor and hash are in `vault_export_manifest_entry_stamp`.

use crate::manifest_json_value::ManifestJsonValue;
use std::collections::BTreeMap;

/// One file's stamp in the vault export manifest: the SHA-256 of the exact text
/// export wrote at that path and, when the note was rendered from a drawer row,
/// that row's `id` (JSON key `drawerID`).
#[derive(Debug, Clone, PartialEq)]
pub struct VaultExportManifestEntry {
    /// Lowercase hex SHA-256 of the file's UTF-8 bytes as exported.
    pub sha256: String,
    /// The `id` of the drawer row the file was rendered from; `None` when none.
    pub drawer_id: Option<String>,
    /// Keys this codec does not know, kept so a merge writes them back unchanged.
    pub(crate) unknown: BTreeMap<String, ManifestJsonValue>,
}
