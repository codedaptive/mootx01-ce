//! Setup for the rollback cases: the timestamp estate, the schemas and the survival assertion.

use crate::common::sqlite_at::sqlite_at;
use crate::common::ScratchDir;
use std::sync::Arc;
use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::types::{ColumnType, TypedValue};
use persistence_kit::{IsolationLevel, Storage};
use super::support::*;

/// A raw TEXT timestamp whose declared decoding is observably different from
/// an undeclared read's text value.
pub(super) fn write_timestamp_estate(storage: &impl crate::common::fixture_sql::FixtureSql) {
    storage.seed_sql("CREATE TABLE legacy (id TEXT PRIMARY KEY, happened TEXT); INSERT INTO legacy VALUES ('row-1', '2000-01-01T00:00:00.000Z')");
    storage.open(&stamp_legacy(3)).expect("stamp timestamp kit");
}

pub(super) fn timestamp_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 3, vec![TableDeclaration::new(
        "legacy",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::timestamp("happened")],
        vec!["id".into()],
    )])
}

pub(super) fn unrelated_schema() -> SchemaDeclaration {
    SchemaDeclaration::new("unrelated", 1, vec![TableDeclaration::new(
        "unrelated", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )])
}

pub(super) fn deliberate_rollback() -> StorageError {
    StorageError::InvalidQuery { detail: "deliberate rollback".into() }
}

/// Whole and projected reads must keep using the timestamp declaration after
/// a surrounding transaction rolls back its own registry changes.
pub(super) fn assert_timestamp_decoding(storage: &dyn Storage) {
    let whole = storage.row_store().query("legacy", None, &[], None, None).unwrap();
    assert_eq!(whole.len(), 1);
    assert_eq!(whole[0].values.get("happened"), Some(&TypedValue::Timestamp(946_684_800_000)),
        "rollback must preserve the later timestamp registration, not decode TEXT");
    let projected = storage.row_store()
        .query_projected("legacy", &["happened"], None, &[], None, None).unwrap();
    assert_eq!(projected[0].values.get("happened"), Some(&TypedValue::Timestamp(946_684_800_000)));
}

/// A read-only registration survives rollback whether the transaction left the
/// table unregistered or registered a different or identical layout. The worker
/// reports completion before rollback, proving registration is ungated; joining
/// after rollback also lets a gated implementation fail without hanging.
pub(super) fn assert_open_existing_registration_survives_rollback(
    apply: fn(&SqliteStorage, &SchemaDeclaration) -> Result<(), StorageError>,
    prior_type: Option<ColumnType>,
    other_thread: bool,
) {
    let dir = ScratchDir::new("oex_registration_rollback");
    let path = dir.file("estate.sqlite");
    write_timestamp_estate(&sqlite_at(&path));
    let reader = Arc::new(sqlite_at(&path));
    let before = reader.row_store().query("legacy", None, &[], None, None).unwrap();
    assert_eq!(before[0].values.get("happened"),
        Some(&TypedValue::Text("2000-01-01T00:00:00.000Z".into())));
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut worker = None;
    let mut completion = None;
    let result = reader.transaction(IsolationLevel::Serializable, &mut |_| {
        apply(reader.as_ref(), &unrelated_schema())?;
        if let Some(column_type) = prior_type {
            let mut prior = timestamp_schema();
            prior.tables[0].columns[1] = ColumnDeclaration::new("happened", column_type);
            apply(reader.as_ref(), &prior)?;
        }
        if other_thread {
            let foreign = reader.clone();
            let sender = sender.clone();
            worker = Some(std::thread::spawn(move || {
                sender.send(foreign.open_existing(&timestamp_schema())).unwrap();
            }));
            completion = Some(receiver.recv_timeout(std::time::Duration::from_secs(10)));
        } else {
            reader.open_existing(&timestamp_schema())?;
            assert_timestamp_decoding(reader.as_ref());
        }
        Err(deliberate_rollback())
    });
    if let Some(worker) = worker {
        worker.join().unwrap();
        assert_eq!(completion.unwrap().expect("open_existing waited for another thread's transaction"), Ok(()));
    }
    assert_eq!(result, Err(deliberate_rollback()));
    assert_eq!(reader.table_exists("unrelated"), Ok(false));
    assert_timestamp_decoding(reader.as_ref());
}
