// codechi:test zit
// Rows: an estate without the table reads every row unset; set, read back,
// overwrite and remove; a later build's row is skipped; a provisioned estate
// is born with the table.

use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Storage, TypedValue};

use super::support::{memory_table, NOW};

#[test]
fn an_estate_without_the_table_reads_every_row_unset() {
    let (table, _) = memory_table();
    assert!(!table.exists().unwrap());
    assert!(table.values().unwrap().is_empty());
    assert_eq!(table.value(EstatePreferenceRow::RecallEffort).unwrap(), None);
    table.remove(EstatePreferenceRow::RecallEffort).unwrap();
    assert!(!table.exists().unwrap(), "a remove never creates the table");
}

#[test]
fn set_read_back_overwrite_and_remove_with_the_swift_keys() {
    let (table, _) = memory_table();
    table.set(EstatePreferenceRow::RecallEffort, "high", NOW).unwrap();
    table.set_all(&[(EstatePreferenceRow::FactJudge, "on".into()), (EstatePreferenceRow::FactThresholdMode, "curves".into())], NOW).unwrap();
    assert_eq!(table.values().unwrap(), BTreeMap::from([
        (EstatePreferenceRow::RecallEffort, "high".to_string()),
        (EstatePreferenceRow::FactJudge, "on".to_string()),
        (EstatePreferenceRow::FactThresholdMode, "curves".to_string()),
    ]));
    table.set(EstatePreferenceRow::RecallEffort, "low", NOW).unwrap();
    assert_eq!(table.value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("low"));
    table.remove(EstatePreferenceRow::FactJudge).unwrap();
    assert_eq!(table.value(EstatePreferenceRow::FactJudge).unwrap(), None);
    let keys: Vec<&str> = EstatePreferenceRow::ALL.iter().map(|row| row.as_str()).collect();
    assert_eq!(keys, ["recall.effort", "recall.candidate_pick", "fact_extraction.judge", "fact_extraction.threshold_mode",
        "fact_extraction.receipt_bypass", "fact_extraction.extractor_unit", "fact_judge_jev.key", "fact_judge_jev.switch"]);
    table.set(EstatePreferenceRow::FactReceiptBypass, "on", NOW).unwrap();
    assert_eq!(table.value(EstatePreferenceRow::FactReceiptBypass).unwrap().as_deref(), Some("on"));
    assert_eq!(EstatePreferenceRow::parse("fact_extraction.receipt_bypass"), Some(EstatePreferenceRow::FactReceiptBypass));
    assert!(!EstatePreferenceRow::MOVED_FROM_SETTINGS.iter().any(|(row, _, _)| *row == EstatePreferenceRow::FactReceiptBypass));
    table.set(EstatePreferenceRow::FactExtractorUnit, "neural_engine", NOW).unwrap();
    assert_eq!(table.value(EstatePreferenceRow::FactExtractorUnit).unwrap().as_deref(), Some("neural_engine"));
    assert_eq!(EstatePreferenceRow::parse("fact_extraction.extractor_unit"), Some(EstatePreferenceRow::FactExtractorUnit));
    assert!(!EstatePreferenceRow::MOVED_FROM_SETTINGS.iter().any(|(row, _, _)| *row == EstatePreferenceRow::FactExtractorUnit));
    for (row, section, key) in EstatePreferenceRow::MOVED_FROM_SETTINGS {
        assert_eq!(row.as_str(), format!("{section}.{key}"));
    }
}

#[test]
fn a_row_this_build_does_not_know_is_skipped() {
    let (table, storage) = memory_table();
    table.set(EstatePreferenceRow::RecallEffort, "medium", NOW).unwrap();
    storage.row_store().upsert(EstatePreferenceTable::TABLE_NAME, BTreeMap::from([
        ("key".to_string(), TypedValue::Text("future.row".into())),
        ("value".to_string(), TypedValue::Text("x".into())),
        ("updated_at".to_string(), TypedValue::Text("2026-10-06T00:00:00Z".into())),
    ]), &["key".to_string()]).unwrap();
    assert_eq!(table.values().unwrap(), BTreeMap::from([(EstatePreferenceRow::RecallEffort, "medium".to_string())]));
}

/// A provisioned estate is born with the table and the import marker, so no
/// later upgrade copies the shared settings file's stale values into it.
/// Swift twin: `EstatePreferenceTableTests.provisionCreatesTheTable`.
#[test]
fn a_provisioned_estate_is_born_with_the_table_and_the_import_marker() {
    use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
    use locus_kit::drawer_store::DrawerStore;
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(
        locus_kit::drawer_store_inmemory::InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let audit_storage = Arc::clone(&storage_dyn);
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Prefs".to_string(), kind: EstateKind::Glk, zoom_window_low: 1, zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(), sync_mode: SyncMode::None, lifetime: EstateLifetime::Durable,
    };
    let handle = coord.provision(new_database, store, storage_dyn, None, locus_kit::estate_types::OwnerCredentials::new("prefs"), params,
        vec![corpus_kit::corpus::EmbeddingModelConfig::Deterministic]).expect("provision");
    let table = coord.preference_table(&handle).unwrap();
    assert!(table.exists().unwrap());
    assert!(table.settings_imported().unwrap());
    assert!(table.values().unwrap().is_empty(), "the marker names no preference");
    // The kit's table names the handle's estate in its audit events (Swift twin:
    // `kitTableNamesTheHandlesEstate`).
    let estate = uuid::Uuid::from_bytes(handle.estate_uuid);
    assert_eq!(table.estate_id(), estate);
    table.set_jev_judge(Some("off"), None, false, false, NOW).unwrap();
    let event = audit_storage.audit_log().iterate(None, None, 1_000).unwrap().into_iter()
        .rfind(|event| event.verb == EstatePreferenceTable::JEV_AUDIT_VERB).expect("the Jev audit event");
    assert_eq!((event.estate_uuid, event.row_id), (estate, estate));
}
