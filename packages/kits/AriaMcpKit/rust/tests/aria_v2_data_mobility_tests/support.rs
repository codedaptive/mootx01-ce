//! Shared setup for the data-mobility pieces: the fixed ids, the argument
//! object builder, and the fake authority and lower.

use std::{collections::BTreeMap, sync::Mutex};

use serving_lib::JsonValue;
use aria_mcp::v2::data_mobility::*;
use genius_locus_kit::EstateHandle;
use uuid::Uuid;

pub(super) const ESTATE: &str = "11111111-1111-4111-8111-111111111111";
pub(super) const DATASET: &str = "22222222-2222-4222-8222-222222222222";
pub(super) const JOB: &str = "33333333-3333-4333-8333-333333333333";

pub(super) fn uuid(value: &str) -> Uuid { Uuid::parse_str(value).unwrap() }
pub(super) fn arguments(entries: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect::<BTreeMap<_, _>>())
}

#[derive(Default)]
pub(super) struct Authority { pub(super) calls: Mutex<Vec<V2DataMobilityOperation>>, pub(super) fail_revalidate: bool }
impl V2DataMobilityAuthority for Authority {
    fn admit(&self, operation: V2DataMobilityOperation, requested: Option<Uuid>) -> Result<V2DataMobilityAdmission, String> {
        assert!(requested.is_none() || requested == Some(uuid(ESTATE)));
        self.calls.lock().unwrap().push(operation);
        Ok(V2DataMobilityAdmission {
            estate_id: uuid(ESTATE), estate_handle: EstateHandle::new([7; 16], 0, 0).unwrap(),
            caller_binding: "selected-caller".to_owned(), authorization_generation: "generation-1".to_owned(), now_millis: 100,
        })
    }
    fn revalidate(&self, _: &V2DataMobilityAdmission) -> Result<(), ()> { if self.fail_revalidate { Err(()) } else { Ok(()) } }
}

pub(super) struct Lower {
    pub(super) deny_job: bool,
    pub(super) json_error: Option<V2JsonImportLowerError>,
    pub(super) palace_error: Option<V2ImportLowerError>,
    pub(super) vault_error: Option<V2ImportLowerError>,
    pub(super) reconcile_error: Option<V2VaultReconcileLowerError>,
}
impl Lower {
    pub(super) fn new() -> Self {
        Self { deny_job: false, json_error: None, palace_error: None, vault_error: None, reconcile_error: None }
    }
}
impl V2DataMobilityLower for Lower {
    fn reindex(&self, _: &V2DataMobilityAdmission, _: &V2ReindexRequest) -> Result<V2ReindexState, String> { Ok(V2ReindexState::Running) }
    fn reclassify_fdc(&self, _: &V2DataMobilityAdmission, _: &V2ReclassifyFdcRequest) -> Result<V2ReclassifyFdcReport, V2ReclassifyFdcLowerError> { Ok(V2ReclassifyFdcReport { applied: false, mode: "suspectOnly".to_owned(), estate_id: uuid(ESTATE), estate_name: "test-estate".to_owned(), fdc_data_version: "v1".to_owned(), fdc_recalculation_version: "r1".to_owned(), limit: None, scanned: 1, unchanged: 1, empty_content: 0, candidates: 0, updated: 0, would_update: 0, unclassified_after: 0, skipped_non_candidate_changes: 0, floor_stamp: "dry-run".to_owned(), estate_recalced_data_version_before: None, estate_recalced_data_version_after: None, changes: vec![], changes_omitted: 0 }) }
    fn palace_import(&self, _: &V2DataMobilityAdmission, _: &V2PalaceImportRequest) -> Result<V2PalaceImportReport, V2ImportLowerError> { if let Some(error) = &self.palace_error { return Err(error.clone()); } Ok(V2PalaceImportReport { drawers_written: 0, drawers_updated: 0, drawers_skipped_unchanged: 0, drawers_skipped_tombstoned: 0, drawers_skipped_partial_write: 0, tunnels_created: 0, items_skipped: 0, fdc_classified: 0, fdc_unclassified: 0, fields_dropped: BTreeMap::new(), enqueued_for_encode: 0, maintenance: None }) }
    fn json_import(&self, _: &V2DataMobilityAdmission, _: &V2JsonImportRequest) -> Result<V2JsonImportReport, V2JsonImportLowerError> { if let Some(error) = &self.json_error { return Err(error.clone()); } Ok(V2JsonImportReport { seed_name: "seed".to_owned(), drawers_written: 0, facts_written: 0, tunnels_created: 0, enqueued_for_encode: 0, subjects_provided: 0, subjects_debt: 0, seed_sha256: "0".repeat(64), id_map: None, maintenance: None }) }
    fn file_dataset(&self, _: &V2DataMobilityAdmission, _: &V2FileDatasetRequest) -> Result<V2DatasetFiled, String> { Ok(V2DatasetFiled { dataset_id: uuid(DATASET), handle_memory_id: uuid(DATASET), name: "dataset".to_owned(), location: "room".to_owned(), wing: None, columns: 0, rows: 0, source: "inline_rows".to_owned(), sensitivity: "normal".to_owned(), signatures: "unavailable".to_owned() }) }
    fn dataset_query(&self, _: &V2DataMobilityAdmission, _: &V2DatasetQueryRequest) -> Result<V2DatasetQueryResult, String> { Ok(V2DatasetQueryResult { dataset_id: uuid(DATASET), handle_memory_id: uuid(DATASET), state: "active".to_owned(), sensitivity: "normal".to_owned(), rows_returned: 0, limit: 1, rows: vec![], columns: None, handle_row_count: None }) }
    fn dataset_stats(&self, _: &V2DataMobilityAdmission, _: &V2DatasetStatsRequest) -> Result<V2DatasetStatsResult, String> { Ok(V2DatasetStatsResult { dataset_id: uuid(DATASET), handle_memory_id: uuid(DATASET), stats: BTreeMap::new() }) }
    fn vault_export(&self, _: &V2DataMobilityAdmission, _: &V2VaultExportRequest) -> Result<V2VaultExportResult, String> { Ok(V2VaultExportResult { job_id: uuid(JOB), vault: "vault".to_owned(), scope: "exportable".to_owned(), datasets_exported: None, warnings: None }) }
    fn vault_import(&self, _: &V2DataMobilityAdmission, _: &V2VaultImportRequest) -> Result<V2VaultImportResult, V2ImportLowerError> { if let Some(error) = &self.vault_error { return Err(error.clone()); } Ok(V2VaultImportResult { job_id: uuid(JOB), vault: "vault".to_owned(), note_count: 0, status: "complete".to_owned(), drawers_written: None, drawers_updated: None, items_skipped: None, tunnels_created: None, fdc_classified: None, fdc_unclassified: None, datasets_imported: None, warnings: None }) }
    fn vault_status(&self, _: &V2DataMobilityAdmission, _: &V2VaultStatusRequest) -> Result<V2VaultStatusResult, String> { Ok(V2VaultStatusResult { manifest_present: false, path: "vault".to_owned(), last_export: None, note_count: None }) }
    fn vault_reconcile(&self, _: &V2DataMobilityAdmission, _: &V2VaultReconcileRequest) -> Result<V2VaultReconcileResult, V2VaultReconcileLowerError> {
        match &self.reconcile_error {
            Some(error) => Err(error.clone()),
            None => Ok(V2VaultReconcileResult { added: vec![], modified: vec![], deleted: vec![], missing: vec![], import_set_count: 0, candidate_count: 0, missing_count: 0, applied: false, candidates: vec![], import_report: None }),
        }
    }
    fn vault_job(&self, _: &V2DataMobilityAdmission, _: &V2VaultJobRequest) -> Result<V2VaultJobResult, String> { if self.deny_job { Err("unknown vault job".to_owned()) } else { Ok(V2VaultJobResult { job_id: uuid(JOB), kind: "export".to_owned(), vault: "vault".to_owned(), status: "complete".to_owned(), elapsed_millis: 0, terminal: Some(V2VaultJobTerminal::Exported { note_count: 3, exported_at: "2026-09-08T00:00:00Z".to_owned() }) }) } }
}
