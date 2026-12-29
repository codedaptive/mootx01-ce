// codechi:test zit

use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, IsolationLevel, SqliteStorage,
    Storage, StorageError,
};
use uuid::Uuid;
use crate::common;
use common::{uncached_sqlite_storage, ScratchDir, TestDatabase};

use super::support::*;
use super::support_records::*;
use super::support_hop_targets::*;
use super::support_hop_asserts::*;

#[test]
fn inmemory_later_hop_failure_outside_transaction_keeps_committed_layout() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    let failed = inmemory_run_admitted_ladder(&storage, &later_hop_target());
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
        "the 2 -> 3 hop fails at version 3: {failed:?}"
    );
    assert_later_hop_kept_committed_layout(&storage);
}

#[test]
fn inmemory_later_hop_failure_caught_then_committed_keeps_committed_layout() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = inmemory_run_admitted_ladder(&storage, &later_hop_target());
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
                "the 2 -> 3 hop fails at version 3: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the later-hop failure");
    assert_later_hop_kept_committed_layout(&storage);
}
