//! `reconcile_import_set`: the reconcile import set, selected or imported through `VaultBridge`.

use crate::estate_registry::OpenEstate;
use genius_locus_kit::EncodeSpeed;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use vault_kit::{DrawerMapping, ImportReport, ObsidianAdapter, VaultBridge};

/// The import set (candidates ∪ missing) and, in apply mode, the import's
/// report. Both modes compute the selected set with the same `missing_paths`
/// body, so apply can never import a note the dry run would not list. Missing
/// notes are paths on disk the estate lacks under both identities (lineage and
/// export path); diffing against a manifest the export just wrote yields zero
/// candidates, so only the missing set detects un-imported notes.
pub(crate) fn reconcile_import_set(
    open: &OpenEstate,
    vault_path: &Path,
    current: &BTreeMap<String, String>,
    candidate_paths: &HashSet<String>,
    apply: bool,
    now_ms: i64,
) -> Result<(HashSet<String>, Option<ImportReport>), String> {
    let all_paths: HashSet<String> = current.keys().cloned().collect();
    let mut bridge = VaultBridge::new(
        Arc::clone(&open.coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::default(),
    );
    // VaultKitError has Display — use it so no internal type names leak.
    if apply {
        bridge.import_vault_reconciling(
            vault_path,
            &all_paths,
            candidate_paths,
            &open.handle,
            now_ms,
            None,
            EncodeSpeed::Foreground,
        )
        .map(|(report, selected)| (selected, Some(report)))
        .map_err(|error| format!("vault_reconcile: apply import failed: {error}"))
    } else {
        bridge.reconcile_selection(&all_paths, candidate_paths, &open.handle, now_ms)
            .map(|selected| (selected, None))
            .map_err(|error| format!("vault_reconcile: reconcile_selection failed: {error}"))
    }
}
