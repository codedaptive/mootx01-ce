//! `vault_lifecycle_data`: the wire data of one data-mobility result.
//!
//! Past 150 lines: one match with one arm per result kind; splitting it would
//! need a logic edit.

use super::*;

pub(super) fn vault_lifecycle_data(
    result: crate::v2::data_mobility::V2DataMobilityResult,
) -> serde_json::Value {
    use crate::v2::data_mobility::{V2DataMobilityResult, V2VaultJobTerminal};
    match result {
        V2DataMobilityResult::Reindex(result) => match result {
            crate::v2::data_mobility::V2ReindexState::Running => json!({"state":"running"}),
            crate::v2::data_mobility::V2ReindexState::AlreadyRunning => json!({"state":"already_running"}),
            crate::v2::data_mobility::V2ReindexState::Rebuilt(report) => json!({
                "state": if report.completed { "completed" } else { "incomplete" }, "maintenance": report,
            }),
        },
        V2DataMobilityResult::ReclassifyFdc(result) => {
            // Build the data object, then insert the optional fields only
            // when they carry a value. The optional keys must be absent (not
            // null) when there is no stored floor — the catalog schema declares
            // them outside the required list and additionalProperties:false
            // means any unexpected key is a validation failure.
            let mut data = json!({
                "applied": result.applied,
                "mode": result.mode,
                "estate_id": result.estate_id.hyphenated().to_string(),
                "fdc_data_version": result.fdc_data_version,
                "fdc_recalculation_version": result.fdc_recalculation_version,
                "scanned": result.scanned,
                "unchanged": result.unchanged,
                "empty_content": result.empty_content,
                "candidates": result.candidates,
                "updated": result.updated,
                "would_update": result.would_update,
                "unclassified_after": result.unclassified_after,
                "skipped_non_candidate_changes": result.skipped_non_candidate_changes,
                "floor_stamp": result.floor_stamp,
                "changes": result.changes.iter().map(|c| {
                    let mut entry = json!({
                        "id": c.id,
                        "old_code": c.old_code,
                        "new_code": c.new_code,
                    });
                    if let Some(ref q) = c.old_qid {
                        entry.as_object_mut().unwrap().insert("old_qid".to_owned(), json!(q));
                    }
                    if let Some(ref q) = c.new_qid {
                        entry.as_object_mut().unwrap().insert("new_qid".to_owned(), json!(q));
                    }
                    if let Some(ref v) = c.result_id { entry.as_object_mut().unwrap().insert("result_id".into(), json!(v)); }
                    if let Some(ref v) = c.source_revision_digest { entry.as_object_mut().unwrap().insert("source_revision_digest".into(), json!(v)); }
                    if let Some(v) = c.raw_score { entry.as_object_mut().unwrap().insert("raw_score".into(), json!(v)); }
                    if let Some(ref v) = c.package_id { entry.as_object_mut().unwrap().insert("package_id".into(), json!(v)); }
                    if let Some(ref v) = c.policy_profile_id { entry.as_object_mut().unwrap().insert("policy_profile_id".into(), json!(v)); }
                    entry
                }).collect::<Vec<_>>(),
                "changes_omitted": result.changes_omitted,
            });
            if let Some(ref v) = result.estate_recalced_data_version_before {
                data.as_object_mut().unwrap().insert(
                    "estate_recalced_data_version_before".to_owned(),
                    json!(v),
                );
            }
            if let Some(ref v) = result.estate_recalced_data_version_after {
                data.as_object_mut().unwrap().insert(
                    "estate_recalced_data_version_after".to_owned(),
                    json!(v),
                );
            }
            data
        },
        V2DataMobilityResult::PalaceImport(result) => {
            let mut data = json!({
            "drawers_written": result.drawers_written,
            "drawers_updated": result.drawers_updated,
            "drawers_skipped_unchanged": result.drawers_skipped_unchanged,
            "drawers_skipped_tombstoned": result.drawers_skipped_tombstoned,
            "drawers_skipped_partial_write": result.drawers_skipped_partial_write,
            "tunnels_created": result.tunnels_created,
            "items_skipped": result.items_skipped,
            "fdc_classified": result.fdc_classified,
            "fdc_unclassified": result.fdc_unclassified,
            "fields_dropped": result.fields_dropped,
            "enqueued_for_encode": result.enqueued_for_encode,
            });
            if let Some(report) = result.maintenance { data.as_object_mut().unwrap().insert("maintenance".into(), json!(report)); }
            data
        },
        V2DataMobilityResult::JsonImport(result) => {
            let mut data = json!({
                "seed_name": result.seed_name,
                "drawers_written": result.drawers_written,
                "facts_written": result.facts_written,
                "tunnels_created": result.tunnels_created,
                "enqueued_for_encode": result.enqueued_for_encode,
                "subjects_provided": result.subjects_provided,
                "subjects_debt": result.subjects_debt,
                "seed_sha256": result.seed_sha256,
            });
            if let Some(id_map) = result.id_map {
                data.as_object_mut().expect("fixed JSON import object").insert("id_map".to_owned(), json!(
                    id_map.into_iter().map(|(record_id, drawer_id)| (
                        record_id, drawer_id.hyphenated().to_string(),
                    )).collect::<BTreeMap<_, _>>()
                ));
            }
            if let Some(report) = result.maintenance { data.as_object_mut().unwrap().insert("maintenance".into(), json!(report)); }
            data
        }
        V2DataMobilityResult::DatasetFiled(result) => {
            let mut data = json!({
                "dataset_id": result.dataset_id.hyphenated().to_string(),
                "handle_memory_id": result.handle_memory_id.hyphenated().to_string(),
                "name": result.name,
                "location": result.location,
                "columns": result.columns,
                "rows": result.rows,
                "source": result.source,
                "sensitivity": result.sensitivity,
                "signatures": result.signatures,
            });
            if let Some(wing) = result.wing {
                data.as_object_mut().expect("fixed dataset-filed object").insert("wing".to_owned(), json!(wing));
            }
            data
        }
        V2DataMobilityResult::DatasetQuery(result) => {
            let mut data = json!({
                "dataset_id": result.dataset_id.hyphenated().to_string(),
                "handle_memory_id": result.handle_memory_id.hyphenated().to_string(),
                "state": result.state,
                "sensitivity": result.sensitivity,
                "rows_returned": result.rows_returned,
                "limit": result.limit,
                "rows": result.rows.into_iter().map(|row| serving_lib::to_sj(serving_lib::JsonValue::Object(row))).collect::<Vec<_>>(),
            });
            let object = data.as_object_mut().expect("fixed dataset-query object");
            if let Some(columns) = result.columns { object.insert("columns".to_owned(), json!(columns)); }
            if let Some(row_count) = result.handle_row_count { object.insert("handle_row_count".to_owned(), json!(row_count)); }
            data
        }
        V2DataMobilityResult::DatasetStats(result) => json!({
            "dataset_id": result.dataset_id.hyphenated().to_string(),
            "handle_memory_id": result.handle_memory_id.hyphenated().to_string(),
            "stats": result.stats.into_iter().map(|(column, stat)| (column, json!({
                "count": stat.count,
                "distinct_count": stat.distinct_count,
                "null_count": stat.null_count,
                "min": serving_lib::to_sj(stat.min),
                "max": serving_lib::to_sj(stat.max),
            }))).collect::<BTreeMap<_, _>>(),
        }),
        V2DataMobilityResult::VaultExport(result) => {
            let mut data = json!({
                "job_id": result.job_id.hyphenated().to_string(),
                "vault": result.vault,
                "scope": result.scope,
                "status": "complete",
            });
            let object = data.as_object_mut().expect("fixed vault export object");
            if let Some(count) = result.datasets_exported { object.insert("datasets_exported".to_owned(), json!(count)); }
            if let Some(warnings) = result.warnings { object.insert("warnings".to_owned(), json!(warnings)); }
            data
        }
        V2DataMobilityResult::VaultImport(result) => {
            let mut data = json!({
                "job_id": result.job_id.hyphenated().to_string(),
                "vault": result.vault,
                "note_count": result.note_count,
                "status": result.status,
            });
            let object = data.as_object_mut().expect("fixed vault import object");
            for (name, value) in [
                ("drawers_written", result.drawers_written), ("drawers_updated", result.drawers_updated),
                ("items_skipped", result.items_skipped), ("tunnels_created", result.tunnels_created),
                ("fdc_classified", result.fdc_classified), ("fdc_unclassified", result.fdc_unclassified),
                ("datasets_imported", result.datasets_imported),
            ] {
                if let Some(value) = value { object.insert(name.to_owned(), json!(value)); }
            }
            if let Some(warnings) = result.warnings { object.insert("warnings".to_owned(), json!(warnings)); }
            data
        }
        V2DataMobilityResult::VaultStatus(result) => {
            let mut data = json!({
                "manifest_present": result.manifest_present,
                "path": result.path,
            });
            let object = data.as_object_mut().expect("fixed vault status object");
            if let Some(last_export) = result.last_export { object.insert("last_export".to_owned(), json!(last_export)); }
            if let Some(note_count) = result.note_count { object.insert("note_count".to_owned(), json!(note_count)); }
            data
        }
        V2DataMobilityResult::VaultReconcile(result) => {
            let mut data = json!({
                "added": result.added,
                "modified": result.modified,
                "deleted": result.deleted,
                "missing": result.missing,
                "import_set_count": result.import_set_count,
                "candidate_count": result.candidate_count,
                "missing_count": result.missing_count,
                "applied": result.applied,
                "candidates": result.candidates.into_iter().map(|candidate| json!({
                    "stable_source_key": candidate.stable_source_key,
                    "vault_path": candidate.vault_path,
                    "sha256": candidate.sha256,
                })).collect::<Vec<_>>(),
            });
            if let Some(report) = result.import_report {
                data.as_object_mut().expect("fixed vault reconcile object").insert("import_report".to_owned(), json!({
                    "drawers_written": report.drawers_written,
                    "drawers_updated": report.drawers_updated,
                    "items_skipped": report.items_skipped,
                    "tunnels_created": report.tunnels_created,
                    "fdc_classified": report.fdc_classified,
                    "fdc_unclassified": report.fdc_unclassified,
                    "drawers_skipped_unchanged": report.drawers_skipped_unchanged,
                    "drawers_skipped_tombstoned": report.drawers_skipped_tombstoned,
                }));
            }
            data
        }
        V2DataMobilityResult::VaultJob(result) => {
            let mut data = json!({
                "job_id": result.job_id.hyphenated().to_string(),
                "kind": result.kind,
                "vault": result.vault,
                "status": result.status,
                "elapsed_ms": result.elapsed_millis,
            });
            if let Some(terminal) = result.terminal {
                let terminal = match terminal {
                    V2VaultJobTerminal::Imported {
                        drawers_written, drawers_updated, items_skipped, tunnels_created,
                        fdc_classified, fdc_unclassified, drawers_skipped_unchanged,
                        drawers_skipped_tombstoned,
                    } => json!({"import": {
                        "drawers_written": drawers_written, "drawers_updated": drawers_updated,
                        "items_skipped": items_skipped, "tunnels_created": tunnels_created,
                        "fdc_classified": fdc_classified, "fdc_unclassified": fdc_unclassified,
                        "drawers_skipped_unchanged": drawers_skipped_unchanged,
                        "drawers_skipped_tombstoned": drawers_skipped_tombstoned,
                    }}),
                    V2VaultJobTerminal::Exported { note_count, exported_at } =>
                        json!({"export": {"note_count": note_count, "exported_at": exported_at}}),
                };
                data.as_object_mut().expect("fixed vault job object").extend(
                    terminal.as_object().expect("fixed terminal object").clone(),
                );
            }
            data
        }
    }
}
