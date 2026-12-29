// codechi:test zit
//! Commits are delivered once and in order; rolled-back writes are not; multi-row writes emit per-row keys.

use crate::common::TestDatabase;
use persistence_kit::{EstateCacheConfig, IsolationLevel, Storage, StorageEvent, StorageResult, StorageTransaction};
use uuid::Uuid;
use super::support::*;

/// G1. A write inside a transaction whose block fails is rolled back, and its
/// change is never delivered.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_rolled_back_write_is_not_delivered() {
    let Some(db) = TestDatabase::from_env("postgres_rolled_back_write_is_not_delivered") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let rx = storage
        .observer()
        .observe("items", items_events())
        .expect("observe items");
    let id = Uuid::new_v4();

    let outcome = storage.transaction(
        IsolationLevel::ReadCommitted,
        &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
            tx.row_store()
                .insert("items", items_row(id, "rolled back"))
                .map(|_| ())?;
            Err(forced_rollback())
        },
    );
    assert!(outcome.is_err(), "the block error must roll the transaction back");
    assert_no_change(&rx);
}

/// G2. A committed transaction delivers each of its changes exactly once, in the
/// order the writes ran.
#[test]
fn postgres_commit_delivers_once_in_order() {
    let Some(db) = TestDatabase::from_env("postgres_commit_delivers_once_in_order") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let rx = storage
        .observer()
        .observe("items", items_events())
        .expect("observe items");
    let id = Uuid::new_v4();

    storage
        .transaction(
            IsolationLevel::ReadCommitted,
            &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                tx.row_store()
                    .insert("items", items_row(id, "first"))
                    .map(|_| ())?;
                tx.row_store()
                    .update("items", set_val("second"), &id_eq(id))
                    .map(|_| ())?;
                Ok(())
            },
        )
        .expect("commit the transaction");

    let inserted = next_change(&rx);
    let updated = next_change(&rx);
    assert_eq!(
        (inserted.event, inserted.row_key),
        (StorageEvent::Insert, Some(id)),
        "the insert arrives first"
    );
    assert_eq!(
        (updated.event, updated.row_key),
        (StorageEvent::Update, Some(id)),
        "the update arrives second"
    );
    assert_no_change(&rx);
}

/// G3 (SPEC B-20). A multi-row update emits one change per matched row, each
/// keyed by that row's primary key, with `values` carrying that row after the
/// update: its declared columns plus the key column.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_multi_row_update_emits_per_row_keys() {
    let Some(db) = TestDatabase::from_env("postgres_multi_row_update_emits_per_row_keys") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for id in ids {
        storage
            .row_store()
            .insert("items", items_row(id, "old"))
            .expect("seed a row");
    }
    let rx = storage
        .observer()
        .observe("items", items_events())
        .expect("observe items");

    let changed = storage
        .row_store()
        .update("items", set_val("new"), &val_eq("old"))
        .expect("update the three rows");
    assert_eq!(changed, 3, "the update matches all three rows");

    let mut keys: Vec<Uuid> = (0..3)
        .map(|_| {
            let change = next_change(&rx);
            assert_eq!(change.event, StorageEvent::Update, "each change is an update");
            let key = change.row_key.expect("an update names its row");
            assert_eq!(
                change.values,
                Some(items_row(key, "new")),
                "each update carries its post-update row"
            );
            key
        })
        .collect();
    keys.sort();
    let mut expected = ids.to_vec();
    expected.sort();
    assert_eq!(keys, expected, "one change per matched row, keyed by that row");
    assert_no_change(&rx);
}

/// G4. A multi-row delete emits one change per deleted row, each keyed by that
/// row's primary key.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_multi_row_delete_emits_per_row_keys() {
    let Some(db) = TestDatabase::from_env("postgres_multi_row_delete_emits_per_row_keys") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for id in ids {
        storage
            .row_store()
            .insert("items", items_row(id, "doomed"))
            .expect("seed a row");
    }
    let rx = storage
        .observer()
        .observe("items", items_events())
        .expect("observe items");

    let deleted = storage
        .row_store()
        .delete("items", &val_eq("doomed"))
        .expect("delete the three rows");
    assert_eq!(deleted, 3, "the delete matches all three rows");

    let mut keys: Vec<Uuid> = (0..3)
        .map(|_| {
            let change = next_change(&rx);
            assert_eq!(change.event, StorageEvent::Delete, "each change is a delete");
            change.row_key.expect("a delete names its row")
        })
        .collect();
    keys.sort();
    let mut expected = ids.to_vec();
    expected.sort();
    assert_eq!(keys, expected, "one change per deleted row, keyed by that row");
    assert_no_change(&rx);
}
