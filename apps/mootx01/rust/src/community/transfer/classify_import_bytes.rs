//! `classify_import_bytes`: an import plan's read-only pass over a seed file's bytes.

use std::collections::HashSet;

use serde_json::{json, Value};
use uuid::Uuid;
use vault_kit::{DrawerMapping, JsonImportLimits, JsonSeedFile};

use super::classification_result::ClassificationResult;
use super::moot_json_root::moot_json_root;

/// Classifies each element of the seed file's `records` without touching the
/// estate (the body of Swift `classifyImportFile` after its read). Bytes that
/// are not a MOOT JSON seed object (`moot_json_root`) are one invalid record
/// with `format_valid` false. Absent or non-array `records` is no records.
///
/// Each element, in file order: not an object or no non-empty string `id` is
/// invalid; an id seen earlier is a conflict; a lineage already in `occupied`
/// is a duplicate; else it is recognized when `JsonSeedFile::parse` accepts a
/// one-record seed file holding it (stamped with `now_ms`), and invalid when
/// it does not.
pub(crate) fn classify_import_bytes(bytes: &[u8], occupied: &HashSet<Uuid>, now_ms: i64) -> ClassificationResult {
    let mut result = ClassificationResult {
        candidate_count: 0,
        recognized_count: 0,
        duplicate_count: 0,
        invalid_count: 0,
        conflict_count: 0,
        policy_exclusion_count: 0,
        format_valid: true,
    };
    let Some(root) = moot_json_root(bytes) else {
        return ClassificationResult { invalid_count: 1, format_valid: false, ..result };
    };
    let records = root.get("records").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    result.candidate_count = records.len();
    let mut seen_ids: HashSet<&str> = HashSet::new();
    for element in records {
        let Some(id) = element.get("id").and_then(Value::as_str).filter(|id| !id.is_empty()) else {
            result.invalid_count += 1;
            continue;
        };
        if !seen_ids.insert(id) {
            result.conflict_count += 1;
        } else if occupied.contains(&DrawerMapping::lineage_id(id)) {
            result.duplicate_count += 1;
        } else if parses_alone(element, now_ms) {
            result.recognized_count += 1;
        } else {
            result.invalid_count += 1;
        }
    }
    result
}

/// Whether VaultKit's seed parser, the authoritative schema check, accepts a
/// seed file holding only `record`.
fn parses_alone(record: &Value, now_ms: i64) -> bool {
    let probe = json!({
        "format_version": 1,
        "name": "classification-probe",
        "records": [record],
        "facts": [],
        "tunnels": [],
    });
    serde_json::to_vec(&probe)
        .is_ok_and(|data| JsonSeedFile::parse(&data, &JsonImportLimits::default(), now_ms).is_ok())
}

#[cfg(test)] #[path = "classify_import_bytes_tests.rs"] mod tests;
