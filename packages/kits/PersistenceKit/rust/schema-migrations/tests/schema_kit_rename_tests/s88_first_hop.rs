// codechi:test zit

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
fn sqlite_failed_first_hop_outside_transaction_drops_new_table() {
    let storage = uncached_sqlite_storage!();
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&*storage);
    let failed = crate::admitted::sqlite(&storage, &first_hop_target());
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
        "the first hop fails at version 2: {failed:?}"
    );
    assert_first_hop_left_no_new_table(&*storage);
}

#[test]
fn sqlite_failed_first_hop_caught_then_committed_drops_new_table() {
    let storage = uncached_sqlite_storage!();
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&*storage);
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = crate::admitted::sqlite(&storage, &first_hop_target());
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
                "the first hop fails at version 2: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the failed first hop");
    assert_first_hop_left_no_new_table(&*storage);
}

#[test]
fn postgres_failed_first_hop_outside_transaction_drops_new_table() {
    let Some(db) = TestDatabase::from_env("postgres_failed_first_hop_outside_transaction_drops_new_table")
    else {
        return;
    };
    let storage = pg_uncached_storage(db.url());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    let failed = crate::admitted::pg(&storage, &first_hop_target());
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
        "the first hop fails at version 2: {failed:?}"
    );
    assert_first_hop_left_no_new_table(&storage);
}

#[test]
fn postgres_failed_first_hop_caught_then_committed_drops_new_table() {
    let Some(db) = TestDatabase::from_env("postgres_failed_first_hop_caught_then_committed_drops_new_table")
    else {
        return;
    };
    let storage = pg_uncached_storage_with_pool(db.url(), 2);
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = crate::admitted::pg(&storage, &first_hop_target());
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })),
                "the first hop fails at version 2: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the failed first hop");
    assert_first_hop_left_no_new_table(&storage);
}
