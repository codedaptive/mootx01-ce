// codechi:test zit

use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{IsolationLevel, Storage, StorageError};
use uuid::Uuid;
use crate::common;
use common::{uncached_sqlite_storage, TestDatabase};

use super::support::*;
use super::support_records::*;
use super::support_hop_targets::*;
use super::support_hop_asserts::*;


#[test]
fn inmemory_failed_first_hop_outside_transaction_drops_new_table() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    let failed = inmemory_run_admitted_ladder(&storage, &first_hop_target());
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
        "the first hop fails at version 2: {failed:?}"
    );
    assert_first_hop_left_no_new_table(&storage);
}

#[test]
fn inmemory_failed_first_hop_caught_then_committed_drops_new_table() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = inmemory_run_admitted_ladder(&storage, &first_hop_target());
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
                "the first hop fails at version 2: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the failed first hop");
    assert_first_hop_left_no_new_table(&storage);
}
