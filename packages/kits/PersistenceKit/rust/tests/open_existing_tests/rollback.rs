// codechi:test zit
//! A registration open_existing made survives a rollback on the same or another thread.

use crate::common::sqlite_at::sqlite_at;
use crate::common::ScratchDir;
use std::sync::Arc;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::types::{ColumnType, TypedValue};
use persistence_kit::{IsolationLevel, Storage};
use super::support_rollback::*;

/// Undoing an unrelated schema must not discard a later read-only registration.
#[test]
fn sqlite_open_existing_survives_an_unrelated_registration_rollback() {
    let dir = ScratchDir::new("oex_rollback_unrelated");
    let path = dir.file("estate.sqlite");
    write_timestamp_estate(&sqlite_at(&path));
    let reader = sqlite_at(&path);
    let before = reader.row_store().query("legacy", None, &[], None, None).unwrap();
    assert!(matches!(before[0].values.get("happened"), Some(TypedValue::Text(_))));
    let result = reader.transaction(IsolationLevel::Serializable, &mut |_| {
        reader.open(&unrelated_schema())?;
        reader.open_existing(&timestamp_schema())?;
        assert_timestamp_decoding(&reader);
        Err(deliberate_rollback())
    });
    assert_eq!(result, Err(deliberate_rollback()));
    assert_eq!(reader.table_exists("unrelated"), Ok(false));
    assert_timestamp_decoding(&reader);
}

#[test]
fn sqlite_open_existing_after_open_without_prior_declaration_survives_rollback_same_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::open, None, false);
}

#[test]
fn sqlite_open_existing_after_open_with_different_declaration_survives_rollback_same_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::open, Some(ColumnType::Text), false);
}

#[test]
fn sqlite_open_existing_after_open_with_identical_declaration_survives_rollback_same_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::open, Some(ColumnType::Timestamp), false);
}

#[test]
fn sqlite_open_existing_after_migrate_without_prior_declaration_survives_rollback_same_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::migrate, None, false);
}

#[test]
fn sqlite_open_existing_after_migrate_with_different_declaration_survives_rollback_same_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::migrate, Some(ColumnType::Text), false);
}

#[test]
fn sqlite_open_existing_after_migrate_with_identical_declaration_survives_rollback_same_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::migrate, Some(ColumnType::Timestamp), false);
}

#[test]
fn sqlite_open_existing_after_open_without_prior_declaration_survives_rollback_other_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::open, None, true);
}

#[test]
fn sqlite_open_existing_after_open_with_different_declaration_survives_rollback_other_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::open, Some(ColumnType::Text), true);
}

#[test]
fn sqlite_open_existing_after_open_with_identical_declaration_survives_rollback_other_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::open, Some(ColumnType::Timestamp), true);
}

#[test]
fn sqlite_open_existing_after_migrate_without_prior_declaration_survives_rollback_other_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::migrate, None, true);
}

#[test]
fn sqlite_open_existing_after_migrate_with_different_declaration_survives_rollback_other_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::migrate, Some(ColumnType::Text), true);
}

#[test]
fn sqlite_open_existing_after_migrate_with_identical_declaration_survives_rollback_other_thread() {
    assert_open_existing_registration_survives_rollback(SqliteStorage::migrate, Some(ColumnType::Timestamp), true);
}

/// A later different layout of the same table must not be overwritten by the
/// declaration that an earlier transactional registration saved.
#[test]
fn sqlite_open_existing_survives_an_earlier_same_table_registration_rollback() {
    let dir = ScratchDir::new("oex_rollback_same_table");
    let path = dir.file("estate.sqlite");
    write_timestamp_estate(&sqlite_at(&path));
    let reader = sqlite_at(&path);
    let mut text_schema = timestamp_schema();
    text_schema.tables[0].columns[1] = ColumnDeclaration::text("happened");
    reader.open_existing(&text_schema).unwrap();
    let result = reader.transaction(IsolationLevel::Serializable, &mut |_| {
        reader.open(&text_schema)?;
        reader.open_existing(&timestamp_schema())?;
        assert_timestamp_decoding(&reader);
        Err(deliberate_rollback())
    });
    assert_eq!(result, Err(deliberate_rollback()));
    assert_timestamp_decoding(&reader);
}

/// Registration on a second thread completes while the transaction owner is
/// waiting on a channel, and that owner's later rollback keeps the declaration.
#[test]
fn sqlite_open_existing_does_not_wait_for_another_threads_transaction() {
    let dir = ScratchDir::new("oex_ungated_registration");
    let path = dir.file("estate.sqlite");
    write_timestamp_estate(&sqlite_at(&path));
    let reader = Arc::new(sqlite_at(&path));
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut worker = None;
    let mut completion = None;
    let result = reader.transaction(IsolationLevel::Serializable, &mut |_| {
        reader.open(&unrelated_schema())?;
        let foreign = reader.clone();
        let sender = sender.clone();
        worker = Some(std::thread::spawn(move || {
            sender.send(foreign.open_existing(&timestamp_schema())).unwrap();
        }));
        completion = Some(receiver.recv_timeout(std::time::Duration::from_secs(10)));
        // Always release the bracket before joining, including on a timeout, so
        // a gated implementation fails the assertion rather than hanging.
        Err(deliberate_rollback())
    });
    assert_eq!(result, Err(deliberate_rollback()));
    worker.unwrap().join().unwrap();
    assert_eq!(completion.unwrap().expect("open_existing waited for another thread's transaction"), Ok(()));
    assert_eq!(reader.table_exists("unrelated"), Ok(false));
    assert_timestamp_decoding(reader.as_ref());
}
