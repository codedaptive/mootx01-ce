use crate::estate_registry::OpenEstate;
use crate::manifest_drift::ManifestDrift;
use crate::reconcile_import_set::reconcile_import_set;
use crate::restamp_imported::restamp_imported;
use crate::vault_manifest_version_gate::require_mergeable_manifest;
use std::path::Path;
use vault_kit::VaultExportManifest;
use super::{hash_all_notes, VaultReconcileCandidate, VaultReconcileSnapshot};

/// Reconcile a vault through the direct VaultKit path and return the typed
/// receipt used by the v2 mobility surface. This never enters a v1 dispatcher
/// or reconstructs fields from v1 text.
pub fn vault_reconcile_snapshot(
    open: &OpenEstate,
    vault_path: &Path,
    apply: bool,
    now_ms: i64,
) -> Result<Option<VaultReconcileSnapshot>, String> {
    let Some(manifest) = VaultExportManifest::read(vault_path)
        .map_err(|error| format!("vault_reconcile: error reading manifest: {error}"))?
    else {
        return Ok(None);
    };
    let current = hash_all_notes(vault_path)
        .map_err(|error| format!("vault_reconcile: hashing failed: {error}"))?;
    let ManifestDrift { added, modified, deleted, candidate_paths, .. } = ManifestDrift::new(&manifest, &current);

    if apply {
        require_mergeable_manifest(Some(&manifest)).map_err(|error| format!("vault_reconcile: {error}"))?;
    }
    let (selected, report) = reconcile_import_set(open, vault_path, &current, &candidate_paths, apply, now_ms)?;

    let mut missing: Vec<String> = selected.difference(&candidate_paths).cloned().collect();
    missing.sort();
    let import_set_count = u64::try_from(selected.len())
        .map_err(|_| "vault_reconcile: import set count overflow".to_owned())?;
    let candidate_count = u64::try_from(candidate_paths.len())
        .map_err(|_| "vault_reconcile: candidate count overflow".to_owned())?;
    let missing_count = u64::try_from(missing.len())
        .map_err(|_| "vault_reconcile: missing count overflow".to_owned())?;

    if report.is_some() && manifest.version.is_some() {
        restamp_imported(vault_path, &selected, &current, now_ms)
            .map_err(|error| format!("vault_reconcile: manifest re-stamp failed: {error}"))?;
    }

    // Candidates are listed in both modes: the dry run and the apply surface
    // the same review set, and the reply carries it either way, as the Swift
    // port does.
    let mut paths: Vec<String> = candidate_paths.into_iter().collect();
    paths.sort();
    let candidates = paths.into_iter().map(|vault_path| {
        let stable_source_key = vault_path.strip_suffix(".md")
            .unwrap_or(vault_path.as_str())
            .to_owned();
        let sha256 = current.get(&vault_path).cloned().unwrap_or_default();
        VaultReconcileCandidate { stable_source_key, vault_path, sha256 }
    }).collect();

    Ok(Some(VaultReconcileSnapshot {
        added,
        modified,
        deleted,
        missing,
        import_set_count,
        candidate_count,
        missing_count,
        applied: report.is_some(),
        candidates,
        import_report: report,
    }))
}
