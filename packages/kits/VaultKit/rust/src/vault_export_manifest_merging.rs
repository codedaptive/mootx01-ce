//! `VaultExportManifest`'s path and schema version, the empty manifest a merge
//! starts from, and the merge itself.

use crate::canonical_batch::canonical_batch;
use crate::iso8601_seconds::iso8601_seconds;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;
use std::collections::BTreeMap;

impl VaultExportManifest {
    /// The manifest's path under the vault root.
    pub const RELATIVE_PATH: &'static str = ".moot/export-manifest.json";
    /// The schema version this codec writes; `merge_base` refuses a newer one.
    pub const SCHEMA_VERSION: i64 = 2;

    /// A version-2 manifest with no entries and an empty `exported_at`: what a
    /// merge starts from when the vault has no manifest.
    pub fn empty() -> Self {
        Self {
            version: Some(Self::SCHEMA_VERSION),
            exported_at: String::new(),
            note_count: 0,
            files: BTreeMap::new(),
            unknown: BTreeMap::new(),
        }
    }

    /// This manifest with `stamps` applied, at `SCHEMA_VERSION`.
    ///
    /// The existing entries, then the stamps in path order (the map's key
    /// byte order), are one batch (`canonical_batch`): canonically equivalent keys are one entry, under
    /// the first key's bytes, holding the last value. So a stamped path's entry
    /// is replaced whole and keeps an existing equivalent key's bytes; nothing
    /// of the old entry (its `drawer_id` or unknown keys) carries over, because
    /// each stamp names the row it certifies. Two equivalent stamps write one
    /// entry, under the first in path order, holding the last. Unstamped entries and
    /// top-level unknown keys are kept.
    /// A legacy manifest keeps none of its old entries: its hashes certify no
    /// row, and under version 2 they would read as certifications.
    /// `exported_at` is `stamped_at_epoch_seconds` in UTC ISO 8601 whole
    /// seconds; `note_count` is the resulting entry count.
    pub fn merging(
        &self,
        stamps: &BTreeMap<String, VaultExportManifestEntry>,
        stamped_at_epoch_seconds: i64,
    ) -> Self {
        let base = self.files.iter().filter(|_| self.version.is_some());
        let files = canonical_batch(base.chain(stamps).map(|(path, entry)| (path.clone(), entry.clone())));
        Self {
            version: Some(Self::SCHEMA_VERSION),
            exported_at: iso8601_seconds(stamped_at_epoch_seconds),
            // A map's length always fits in i64 on the platforms this crate builds for.
            note_count: i64::try_from(files.len()).unwrap_or(i64::MAX),
            files,
            unknown: self.unknown.clone(),
        }
    }
}
