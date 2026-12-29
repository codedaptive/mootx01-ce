//! `missing_paths`: the vault paths the estate does not hold under either identity.

use super::drawer_state::DrawerState;
use crate::drawer_mapping::DrawerMapping;
use std::collections::HashSet;

/// The vault paths the estate does not hold under either identity a note could
/// have been imported under (the path's lineage for foreign notes; the export
/// path for round-tripped notes). Shared by `reconcile_selection` (dry-run) and
/// `import_vault_reconciling` (apply) so the surfaced set and the imported set
/// are computed by one body of code. The tests err toward selecting: an
/// over-selected note is read and then absorbed by the content-idempotent check
/// without a write; erring the other way would drop a note, which is the defect
/// this path prevents.
pub(super) fn missing_paths(
    all_paths: &HashSet<String>,
    candidate_paths: &HashSet<String>,
    drawer_state: &DrawerState,
) -> HashSet<String> {
    let (existing_lineage_ids, _, _, stable_source_key_by_lineage) = drawer_state;
    let export_paths: HashSet<&str> =
        stable_source_key_by_lineage.values().map(String::as_str).collect();
    let mut missing = HashSet::new();
    for path in all_paths {
        if candidate_paths.contains(path) {
            continue;
        }
        let stable_key = path.strip_suffix(".md").unwrap_or(path).to_owned();
        let path_lineage = DrawerMapping::lineage_id(&stable_key);
        if !existing_lineage_ids.contains(&path_lineage)
            && !export_paths.contains(stable_key.as_str())
        {
            missing.insert(path.clone());
        }
    }
    missing
}
