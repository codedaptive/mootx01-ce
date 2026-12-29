// codechi:test zit

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{IsolationLevel, Storage, StorageError};
use uuid::Uuid;
use crate::common;
use common::{uncached_sqlite_storage, TestDatabase};

use super::support::*;
use super::support_layouts::*;
use super::support_hops::*;
use super::support_records::*;



#[test]
fn sqlite_ladder_hole_outside_transaction_leaves_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let refused = crate::admitted::sqlite(&storage, &hole_layout("OldKit"));
    assert!(
        matches!(refused, Err(StorageError::MigrationFailed { version: 1, .. })),
        "a ladder hole at stored version 1 is refused: {refused:?}"
    );
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_base_declarations(&*storage);
    assert_table_absent(&*storage, "extra");
}

#[test]
fn sqlite_failed_hop_outside_transaction_leaves_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let failed = crate::admitted::sqlite(&storage, &layout_v2_failing_hop("OldKit"));
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
        "the failing hop reports its target version: {failed:?}"
    );
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_base_declarations(&*storage);
}

#[test]
fn sqlite_ladder_hole_caught_then_committed_leaves_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let refused = crate::admitted::sqlite(&storage, &hole_layout("OldKit"));
            assert!(
                matches!(refused, Err(StorageError::MigrationFailed { version: 1, .. })),
                "a ladder hole at stored version 1 is refused: {refused:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the refusal");
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_base_declarations(&*storage);
    assert_table_absent(&*storage, "extra");
}

#[test]
fn sqlite_failed_hop_caught_then_committed_leaves_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = crate::admitted::sqlite(&storage, &layout_v2_failing_hop("OldKit"));
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
                "the failing hop reports its target version: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the failed hop");
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_base_declarations(&*storage);
}


#[test]
fn postgres_ladder_hole_outside_transaction_leaves_declarations() {
    let Some(db) = TestDatabase::from_env("postgres_ladder_hole_outside_transaction_leaves_declarations")
    else {
        return;
    };
    let storage = pg_uncached_storage(db.url());
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let refused = crate::admitted::pg(&storage, &hole_layout("OldKit"));
    assert!(
        matches!(refused, Err(StorageError::MigrationFailed { version: 1, .. })),
        "a ladder hole at stored version 1 is refused: {refused:?}"
    );
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_base_declarations(&storage);
    assert_table_absent(&storage, "extra");
}

#[test]
fn postgres_failed_hop_outside_transaction_leaves_declarations() {
    let Some(db) = TestDatabase::from_env("postgres_failed_hop_outside_transaction_leaves_declarations")
    else {
        return;
    };
    let storage = pg_uncached_storage(db.url());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    let failed = crate::admitted::pg(&storage, &pinned_records_v2(vec![]));
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
        "the failing hop reports its target version: {failed:?}"
    );
    assert_eq!(storage.current_schema_version_for(OWNER_KIT).unwrap(), 1);
    assert_records_lack(&storage, &["score", "ref_id"], 1);
}
