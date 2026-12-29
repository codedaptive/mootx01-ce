//! `ManifestDrift`: the reconcile diff of the notes on disk against the vault's export manifest.

use std::collections::{BTreeMap, HashSet};
use vault_kit::VaultExportManifest;

/// The diff of the notes on disk against the export manifest, as read by
/// `vault_reconcile_snapshot`.
pub(crate) struct ManifestDrift {
    /// On disk, not in the manifest. Sorted.
    pub(crate) added: Vec<String>,
    /// On disk with a hash that differs from the manifest's. Sorted.
    pub(crate) modified: Vec<String>,
    /// In the manifest, gone from disk. Sorted.
    pub(crate) deleted: Vec<String>,
    /// The notes classified changed / needs review.
    pub(crate) candidate_paths: HashSet<String>,
}

impl ManifestDrift {
    pub(crate) fn new(manifest: &VaultExportManifest, current: &BTreeMap<String, String>) -> Self {
        // A manifest entry is only trustworthy as a certification of
        // vault↔estate agreement on schema v2+ (stamped from the export's
        // written-paths receipt, or re-stamped by a reconcile apply). A legacy
        // manifest (no version key) was built by hashing every `.md` on disk,
        // so a hash match proves nothing about the estate's record.
        let certifies = manifest.version.unwrap_or(0) >= VaultExportManifest::SCHEMA_VERSION;
        let mut added = Vec::new();
        let mut modified = Vec::new();
        for (path, hash) in current {
            match manifest.files.get(path) {
                Some(stamped) if stamped.sha256 != *hash => modified.push(path.clone()),
                None => added.push(path.clone()),
                _ => {}
            }
        }
        // BTreeMap keys iterate sorted, so `added`, `modified` and `deleted`
        // come out sorted.
        let deleted: Vec<String> = manifest.files.keys()
            .filter(|path| !current.contains_key(*path))
            .cloned()
            .collect();
        // Certified (v2) manifest: the added and modified notes — what the
        // manifest diff can establish. Legacy manifest: EVERY note currently on
        // disk. With prior hashes unavailable the safe classification is
        // "changed / needs review", never "unchanged" — fail toward surfacing,
        // not toward silence. The import's content-idempotent check absorbs the
        // over-selection without a write.
        let candidate_paths = if certifies {
            added.iter().chain(modified.iter()).cloned().collect()
        } else {
            current.keys().cloned().collect()
        };
        Self { added, modified, deleted, candidate_paths }
    }
}
