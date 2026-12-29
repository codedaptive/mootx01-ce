// codechi:test zit
//! The autocommit check (PERSISTENCEKIT_SPEC B-2c). After a full disk or an
//! I/O error SQLite can roll the whole open transaction back by itself while
//! the block is still running. The backend then fails the block with
//! `TransactionEnded`: no write after the error and no COMMIT reaches the
//! database, even when the block catches the error and carries on.
//!
//! The test-only fault seam (`SqliteStorage::inject_disk_full`) fails a chosen
//! write as SQLite does on a full disk: it rolls the transaction back and
//! returns SQLITE_FULL.

use crate::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel, SchemaDeclaration,
    SqliteStorage, Storage, StorageError, StorageResult, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;
use crate::test_scratch::ScratchDir;

/// A SQLite storage with an `items` table, in a temp directory removed on drop.
struct Fixture {
    // Dropped first, so the storage closes before its directory goes.
    storage: SqliteStorage,
    _dir: ScratchDir,
}

fn fixture() -> Fixture {
    let dir = ScratchDir::new("tx-ended");
    let path = dir.file("t.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    ))
    .unwrap();
    storage
        .open(&SchemaDeclaration::new(
            "transaction-ended",
            1,
            vec![TableDeclaration::new(
                "items",
                vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
                vec!["id".to_string()],
            )],
        ))
        .unwrap();
    Fixture { storage, _dir: dir }
}

/// Insert one row through the block's own row store.
fn insert(txn: &dyn crate::StorageTransaction) -> StorageResult<()> {
    txn.row_store()
        .insert(
            "items",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("val".to_string(), TypedValue::Text("v".into())),
            ]),
        )
        .map(|_| ())
}

fn count(storage: &SqliteStorage) -> usize {
    storage.row_store().count("items", None).unwrap()
}

fn is_ended(result: &StorageResult<()>) -> bool {
    matches!(result, Err(StorageError::TransactionEnded { .. }))
}

/// A disk-full error mid-block ends the transaction. The block catches it and
/// writes again: that write is refused, and the block fails. Nothing the block
/// wrote, before or after the error, is in the database.
#[test]
fn disk_full_mid_block_fails_the_block_and_commits_nothing_after_it() {
    let fx = fixture();
    let mut failing = None;
    let mut later = None;
    let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        insert(txn)?;
        fx.storage.inject_disk_full(1);
        failing = Some(insert(txn));
        // A block that carries on after the error: without the check this
        // insert would run outside any transaction and commit on its own.
        later = Some(insert(txn));
        Ok(())
    });
    assert!(is_ended(&result), "the block fails with TransactionEnded, got {result:?}");
    assert!(is_ended(failing.as_ref().unwrap()), "the failed write reports TransactionEnded");
    assert!(is_ended(later.as_ref().unwrap()), "a write after the error is refused");
    assert_eq!(count(&fx.storage), 0, "nothing before or after the error is committed");
    // The storage is usable afterwards: a plain write commits.
    fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| insert(txn)).unwrap();
    assert_eq!(count(&fx.storage), 1);
}

/// A block that swallows the error and returns normally still fails at the
/// COMMIT check; its earlier write is not committed.
#[test]
fn swallowed_disk_full_fails_at_commit() {
    let fx = fixture();
    let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        insert(txn)?;
        fx.storage.inject_disk_full(1);
        let _ = insert(txn);
        Ok(())
    });
    assert!(is_ended(&result), "got {result:?}");
    assert_eq!(count(&fx.storage), 0);
}

/// A nested block whose write hits the full disk: the error reaches the outer
/// block, which cannot commit either, whether it catches the error or not.
#[test]
fn disk_full_in_a_nested_block_fails_the_outer_block() {
    let fx = fixture();
    let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        insert(txn)?;
        let nested = fx.storage.transaction(IsolationLevel::Serializable, &mut |inner| {
            fx.storage.inject_disk_full(1);
            insert(inner)
        });
        assert!(nested.is_err());
        Ok(())
    });
    assert!(is_ended(&result), "got {result:?}");
    assert_eq!(count(&fx.storage), 0);
}

/// Outside a transaction the seam fails one autocommit write with the
/// full-disk error; nothing is marked ended and the next write commits.
#[test]
fn disk_full_outside_a_block_fails_only_that_write() {
    let fx = fixture();
    fx.storage.inject_disk_full(1);
    let rows = fx.storage.row_store();
    let values = || {
        BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
            ("val".to_string(), TypedValue::Text("v".into())),
        ])
    };
    match rows.insert("items", values()) {
        Err(StorageError::BackendError { underlying }) => assert!(underlying.contains("full"), "{underlying}"),
        other => panic!("expected the full-disk error, got {other:?}"),
    }
    rows.insert("items", values()).unwrap();
    assert_eq!(count(&fx.storage), 1);
}
