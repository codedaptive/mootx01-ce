//! The S-23 storages left after a rolled-back, no-row or conflicting rename.

use persistence_kit::{
    IsolationLevel, SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage, Storage, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;
use crate::common;
use common::{uncached_sqlite_storage, Scratched};

use super::support_layouts::*;

/// `OldKit` at version 1 owns `drawers` and `nodes`. The rename runs inside a
/// level that returns Err. The helper checks that the rename did move the ledger
/// row before the rollback, and that the rollback put it back.
pub(super) fn storage_after_rolled_back_rename() -> Scratched<SqliteStorage> {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let mut renamed = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        renamed = Some(storage.rename_schema_kit("OldKit", "NewKit")?);
        Err(deliberate_rollback())
    });
    assert!(outcome.is_err(), "the block returned Err, so the level must fail");
    assert_eq!(
        renamed,
        Some(SchemaKitRenameOutcome::Renamed { version: 1 }),
        "the rename ran inside the level before the rollback"
    );
    assert_ledger_rolled_back(&*storage);
    storage
}

/// As `storage_after_rolled_back_rename`, but the rename runs in an inner nested
/// level that returns Err. The outer level writes a `nodes` row and commits, so
/// the helper also checks that the outer commit kept its own change.
pub(super) fn storage_after_rolled_back_inner_level_rename() -> Scratched<SqliteStorage> {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let mut inner_renamed = None;
    let mut inner_outcome = None;
    let outer = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().insert(
            "nodes",
            BTreeMap::from([("id".to_string(), TypedValue::Uuid(Uuid::new_v4()))]),
        )?;
        let inner = storage.transaction(IsolationLevel::Serializable, &mut |_| {
            inner_renamed = Some(storage.rename_schema_kit("OldKit", "NewKit")?);
            Err(deliberate_rollback())
        });
        inner_outcome = Some(inner);
        Ok(())
    });
    outer.expect("the outer level commits");
    assert!(
        inner_outcome.expect("the inner level ran").is_err(),
        "the inner level returned Err, so it must fail"
    );
    assert_eq!(
        inner_renamed,
        Some(SchemaKitRenameOutcome::Renamed { version: 1 }),
        "the rename ran inside the inner level before its rollback"
    );
    assert_eq!(
        storage
            .row_store()
            .query("nodes", None, &[], None, None)
            .expect("query nodes")
            .len(),
        1,
        "the outer level's nodes row survives the outer commit"
    );
    assert_ledger_rolled_back(&*storage);
    storage
}

pub(super) fn storage_after_no_row_rename() -> Scratched<SqliteStorage> {
    let storage = uncached_sqlite_storage!();
    storage
        .open(&SchemaDeclaration::new("OldKit", 0, base_tables()))
        .expect("open OldKit at version 0");
    use crate::common::fixture_sql::FixtureSql;
    storage.seed_sql("DELETE FROM _storagekit_migrations WHERE kit_id = 'OldKit'");
    let outcome = storage
        .rename_schema_kit("OldKit", "NewKit")
        .expect("rename OldKit to NewKit");
    assert_eq!(outcome, SchemaKitRenameOutcome::NoRow);
    storage
}

/// `OldKit` (version 1, owns the tables) and `NewKit` (version 1, no tables) both
/// hold ledger rows. The rename is Conflict and moves nothing.
pub(super) fn storage_after_conflict_rename() -> Scratched<SqliteStorage> {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    storage
        .open(&SchemaDeclaration::new("NewKit", 1, vec![]))
        .expect("open NewKit v1 with no tables");
    let outcome = storage
        .rename_schema_kit("OldKit", "NewKit")
        .expect("rename OldKit to NewKit");
    assert_eq!(
        outcome,
        SchemaKitRenameOutcome::Conflict {
            old_version: 1,
            new_version: 1
        }
    );
    storage
}
