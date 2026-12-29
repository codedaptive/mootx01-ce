//! `restamp_imported`: the export-manifest re-stamp after a reconcile apply.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use vault_kit::{VaultExportManifest, VaultExportManifestEntry};

/// Merge the imported paths' stamps into the export manifest after a reconcile
/// apply.
///
/// The import made the estate agree with the disk content hashed at reconcile
/// start (`current`), so each imported path's stamp becomes a true
/// certification. Without this, a surfaced note (foreign or scope-excluded)
/// would re-surface on every reconcile forever. If a file changed mid-apply,
/// the stale stamp fails toward surfacing on the next reconcile. The stamps
/// carry no drawer id (S-575 item 5). VaultKit's merge keeps the entries other
/// writers stamped, including paths gone from disk, so deletions keep
/// reporting. `exportedAt` becomes the call instant.
///
/// `vault_reconcile_snapshot` calls this only for a manifest that has a
/// `version`. A legacy manifest (no `version`) is left unchanged, since nothing
/// converts outside `mootx01 upgrade` (ADR 0203).
pub(crate) fn restamp_imported(
    vault_path: &Path,
    selected: &HashSet<String>,
    current: &BTreeMap<String, String>,
    now_ms: i64,
) -> Result<VaultExportManifest, vault_kit::VaultKitError> {
    let stamps: BTreeMap<String, VaultExportManifestEntry> = selected
        .iter()
        .filter_map(|path| {
            current.get(path).map(|hash| (path.clone(), VaultExportManifestEntry::new(hash.clone(), None)))
        })
        .collect();
    VaultExportManifest::merge(&stamps, now_ms / 1000, vault_path)
}
