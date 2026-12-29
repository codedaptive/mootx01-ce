//! `VaultExportManifest`: the vault's export manifest. Its merge is in
//! `vault_export_manifest_merging`, its JSON codec in
//! `vault_export_manifest_codec`.

use crate::manifest_json_value::ManifestJsonValue;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;
use std::collections::BTreeMap;

/// The vault's export manifest at `.moot/export-manifest.json`: for each exported
/// vault-relative path, the stamp export wrote there. A manifest with no
/// `version` key is legacy (written before stamps named their drawer row).
#[derive(Debug, Clone, PartialEq)]
pub struct VaultExportManifest {
    /// The schema version; `None` for a legacy manifest.
    pub version: Option<i64>,
    /// ISO 8601 instant of the last merge.
    pub exported_at: String,
    /// As read when the manifest has the key, even if it differs from the entry
    /// count; otherwise, and after a merge, the number of entries in `files`.
    pub note_count: i64,
    /// Stamps keyed by vault-relative path (forward slashes, `.md` extension).
    pub files: BTreeMap<String, VaultExportManifestEntry>,
    /// Top-level keys this codec does not know, kept so a merge writes them back.
    pub(crate) unknown: BTreeMap<String, ManifestJsonValue>,
}
