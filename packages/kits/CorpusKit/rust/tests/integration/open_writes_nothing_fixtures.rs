// The reopen scenarios share file-backed storage and write-scope assertions.
use std::sync::Arc;
use corpus_kit::{CorpusContentEngine, CorpusIndexStateStore};
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};
use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};
use crate::row_recording_storage::{RowRecordingStorage, WriteRecord};
use crate::setup::{open_engine, MODEL, NOW, VERSION};

pub(crate) const REMOVED: &str = "removed-document";
const FOREIGN: &str = "other-consumer";

pub(crate) fn concrete(path: &str) -> Arc<SqliteStorage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.into(), busy_timeout_secs: 5.0 },
    )).unwrap())
}

pub(crate) fn recording(path: &str) -> (Arc<SqliteStorage>, Arc<RowRecordingStorage>) {
    let base = concrete(path);
    let storage: Arc<dyn Storage> = base.clone();
    (base, Arc::new(RowRecordingStorage::new(storage)))
}

pub(crate) fn root(storage: &dyn Storage, source: &str) -> TypedValue {
    let predicate = StoragePredicate::Eq(Column::new("corpus_metadata", "source_id"), TypedValue::Text(source.into()));
    let rows = storage.row_store().query("corpus_metadata", Some(&predicate), &[], None, None).unwrap();
    assert_eq!(rows.len(), 1, "expected one metadata row for {source}");
    rows[0].get("merkle_root").unwrap().clone()
}

pub(crate) fn tombstone(path: &str) -> i64 {
    let storage: Arc<dyn Storage> = concrete(path);
    let engine = open_engine(&storage);
    for (id, text) in [(REMOVED, "harbour ferry lantern tide"), ("live-document", "orchard garden meadow") ] {
        engine.ingest(text, id, NOW).unwrap();
    }
    engine.reconcile_configured_providers(NOW).unwrap();
    engine.reindex_with_budget(NOW, &corpus_kit::RetrainingBudget::unbounded()).unwrap();
    VectorRepresentationClaims::new(storage.clone())
        .register_claim(FOREIGN, &VectorRepresentationKey::new(MODEL, VERSION, 0), NOW).unwrap();
    engine.remove_content(REMOVED, NOW + 1).unwrap();
    let state = CorpusIndexStateStore::new(storage).state(REMOVED).unwrap().unwrap();
    assert_ne!(state.operational_bitmap & (1 << 16), 0, "fixture needs an owed retained family");
    state.operational_bitmap
}

pub(crate) fn release(storage: Arc<dyn Storage>) {
    VectorRepresentationClaims::new(storage).release_claim(
        FOREIGN, &VectorRepresentationKey::new(MODEL, VERSION, 0),
    ).unwrap();
}

pub(crate) fn open_recorded_engine(recording: &Arc<RowRecordingStorage>) -> CorpusContentEngine {
    let storage: Arc<dyn Storage> = recording.clone();
    let engine = open_engine(&storage);
    engine.reconcile_configured_providers(NOW).unwrap();
    engine
}

// A conjunction is scoped if at least one conjunct pins the item key. Every
// branch of a disjunction must be scoped, otherwise it could delete other rows.
pub(crate) fn scoped(predicate: &StoragePredicate, column: &str, ids: &[String]) -> bool {
    match predicate {
        StoragePredicate::Eq(c, TypedValue::Text(value)) if c.name == column => ids.contains(value),
        StoragePredicate::Eq(c, TypedValue::Uuid(value)) if c.name == column => ids.contains(&value.to_string()),
        StoragePredicate::In(c, values) if c.name == column => !values.is_empty() && values.iter().all(|v| match v {
            TypedValue::Text(value) => ids.contains(value),
            TypedValue::Uuid(value) => ids.contains(&value.to_string()),
            _ => false,
        }),
        StoragePredicate::And(parts) => parts.iter().any(|part| scoped(part, column, ids)),
        StoragePredicate::Or(parts) => !parts.is_empty() && parts.iter().all(|part| scoped(part, column, ids)),
        _ => false,
    }
}

pub(crate) fn deletion_of(record: &WriteRecord, tables: &[&str], ids: &[String]) -> bool {
    (record.surface == "row_store" || record.surface == "transaction.row_store")
        && record.op == "delete" && tables.contains(&record.table.as_str())
        && record.predicate.as_ref().is_some_and(|predicate| scoped(predicate, "item_id", ids))
}

pub(crate) fn tombstone_update(record: &WriteRecord) -> bool {
    record.surface == "transaction.row_store" && record.op == "update" && record.table == "corpus_index_state"
        && record.values.len() == 1
        && matches!(record.values.get("operational_bitmap"), Some(TypedValue::Bitmap(value) | TypedValue::Int(value)) if value & (1 << 16) == 0)
        && record.predicate.as_ref().is_some_and(|p| scoped(p, "content_id", &[REMOVED.into()]))
}

