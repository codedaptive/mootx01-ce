//! `VaultExportManifestEntry`'s constructor and the hash a stamp carries.

use crate::vault_export_manifest_entry::VaultExportManifestEntry;
use std::collections::BTreeMap;

impl VaultExportManifestEntry {
    /// A stamp with no unknown keys.
    pub fn new(sha256: String, drawer_id: Option<String>) -> Self {
        Self { sha256, drawer_id, unknown: BTreeMap::new() }
    }

    /// Lowercase hex SHA-256 of `text`'s UTF-8 bytes.
    pub fn sha256_hex(text: &str) -> String {
        crate::sha256_hex::sha256_hex(text.as_bytes())
    }
}
