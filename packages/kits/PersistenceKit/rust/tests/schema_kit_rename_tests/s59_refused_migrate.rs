// codechi:test zit

use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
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
fn inmemory_ladder_hole_outside_transaction_leaves_declarations() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let refused = inmemory_run_admitted_ladder(&storage, &hole_layout("OldKit"));
    assert!(
        matches!(refused, Err(StorageError::MigrationFailed { version: 1, .. })),
        "a ladder hole at stored version 1 is refused: {refused:?}"
    );
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_table_absent(&storage, "extra");
}

#[test]
fn inmemory_failed_hop_outside_transaction_leaves_declarations() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    let failed = inmemory_run_admitted_ladder(&storage, &pinned_records_v2(vec![]));
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
        "the failing hop reports its target version: {failed:?}"
    );
    assert_eq!(storage.current_schema_version_for(OWNER_KIT).unwrap(), 1);
    assert_records_lack(&storage, &["score", "ref_id"], 1);
}

#[test]
fn inmemory_ladder_hole_caught_then_committed_leaves_declarations() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let refused = inmemory_run_admitted_ladder(&storage, &hole_layout("OldKit"));
            assert!(
                matches!(refused, Err(StorageError::MigrationFailed { version: 1, .. })),
                "a ladder hole at stored version 1 is refused: {refused:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the refusal");
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_table_absent(&storage, "extra");
}

#[test]
fn inmemory_failed_hop_caught_then_committed_leaves_declarations() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = inmemory_run_admitted_ladder(&storage, &pinned_records_v2(vec![]));
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
                "the failing hop reports its target version: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the failed hop");
    assert_eq!(storage.current_schema_version_for(OWNER_KIT).unwrap(), 1);
    assert_records_lack(&storage, &["score", "ref_id"], 1);
}
