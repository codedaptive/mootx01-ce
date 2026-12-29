use std::sync::Arc;

use genius_locus_kit_migrations::{mark_vacuum_pending, vacuum_if_pending};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Storage, TypedValue};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

use crate::estate_format_write_log::CountingStorage;

const NOW: i64 = 1_790_000_000_000;
const REFUSAL: &str = "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade";

#[test]
fn mark_vacuum_pending_requires_admission() {
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let (storage, log) = CountingStorage::wrap(backing);
    let error = mark_vacuum_pending(&storage, None, "whole-record-vacuum", NOW).unwrap_err();
    assert_eq!(error.to_string(), REFUSAL);
    assert!(log.attempts().is_empty());
    assert!(log.tables_read().is_empty());
}

#[test]
fn vacuum_if_pending_requires_admission_and_consumes_marks_after_maintenance() {
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let (storage, log) = CountingStorage::wrap(backing);
    let admission = mint_schema_upgrade_admission();
    assert_eq!(vacuum_if_pending(&storage, None).unwrap_err().to_string(), REFUSAL);
    assert!(log.attempts().is_empty());
    assert!(log.tables_read().is_empty());
    assert!(!vacuum_if_pending(&storage, Some(&admission)).unwrap());
    assert!(log.attempts().is_empty());
    mark_vacuum_pending(&storage, Some(&admission), "whole-record-vacuum", NOW).unwrap();
    let rows = storage.row_store().query("glk_upgrade_pending", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("step"), Some(&TypedValue::Text("whole-record-vacuum".into())));
    log.clear();
    assert!(vacuum_if_pending(&storage, Some(&admission)).unwrap());
    assert_eq!(log.attempts().iter().filter(|entry| *entry == "perform_maintenance").count(), 1);
    assert_eq!(storage.row_store().count("glk_upgrade_pending", None).unwrap(), 0);
    log.clear();
    assert!(!vacuum_if_pending(&storage, Some(&admission)).unwrap());
    assert!(log.attempts().is_empty());
}
